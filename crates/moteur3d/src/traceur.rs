//! Lancer de rayons (tracé de chemins) progressif, en calcul GPU.
//!
//! Indépendant du rendu par trame (`gpu::Renderer`) : même géométrie (sommets, rangs et
//! apparences des matériaux), image accumulée échantillon par échantillon tant que la
//! vue ne change pas. Principe des traceurs temps réel (Bevy Solari, Cycles) ramené à ce
//! qui tourne sur toute carte : arbre englobant (BVH, découpe SAH) construit sur le
//! processeur et parcouru par un shader de calcul ; soleil échantillonné directement
//! (ombres douces), ciel par rebonds ; matériaux : couleur, rugosité, métal,
//! transparence, émission, carte de couleur (même projection et même calage par face que
//! le rendu par trame, niveau de mipmap selon l'empreinte du rayon). Les autres cartes
//! (relief, rugosité, découpe) ne sont pas lues.

use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use glam::{Mat4, Vec3};
use modele::{Apparence, CarteTexture};
use scene::Vertex;
use crate::apparences::{self, MAX_COUCHES};
use std::collections::HashMap;
use std::sync::Arc;

const SHADER: &str = include_str!("traceur.wgsl");
/// Triangles par feuille de l'arbre au plus.
const FEUILLE: usize = 4;
/// Paniers de la découpe SAH.
const PANIERS: usize = 12;
/// Pixels tracés au plus (au-delà, image tracée plus petite et agrandie à l'affichage) :
/// tampons par pixel liables sous la limite courante de 128 Mo, coût par image borné.
pub const PIXELS_MAX: u64 = 2_100_000;

/// Taille de l'image tracée pour une vue de `largeur` × `hauteur` pixels.
pub fn taille_tracee(largeur: u32, hauteur: u32) -> (u32, u32) {
    let (l, h) = (largeur.max(1) as u64, hauteur.max(1) as u64);
    if l * h <= PIXELS_MAX {
        return (l as u32, h as u32);
    }
    let k = (PIXELS_MAX as f64 / (l * h) as f64).sqrt();
    (((l as f64 * k) as u32).max(1), ((h as f64 * k) as u32).max(1))
}

/// Réglages d'une image tracée : toute différence recommence l'accumulation.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ParametresTrace {
    /// Inverse de la matrice vue-projection de la caméra (rayons par les coins de l'écran).
    pub inverse_vue_proj: Mat4,
    /// Direction vers le soleil ; sous l'horizon : pas de soleil.
    pub soleil: Vec3,
    pub intensite_soleil: f32,
    pub intensite_ciel: f32,
    /// Couleur du sol au-delà de la scène (linéaire).
    pub sol: [f32; 3],
    /// Multiplicateur avant le mappage des tons.
    pub exposition: f32,
    /// Exposition relevée selon la luminance de l'image (intérieurs), `exposition` au
    /// moins, 4 IL de plus au plus.
    pub exposition_auto: bool,
    /// Rebonds de lumière au plus.
    pub rebonds: u32,
}

/// Arbre englobant aplati : deux `vec4` par nœud (min + premier enfant ou premier
/// triangle, max + nombre de triangles, 0 : nœud interne dont les enfants se suivent).
pub(crate) struct Arbre {
    pub noeuds: Vec<[f32; 8]>,
    /// Triangles dans l'ordre des feuilles (index dans la liste d'entrée).
    pub ordre: Vec<u32>,
}

#[derive(Clone, Copy)]
struct Boite {
    min: Vec3,
    max: Vec3,
}

impl Boite {
    const VIDE: Boite = Boite { min: Vec3::splat(f32::MAX), max: Vec3::splat(f32::MIN) };
    fn etendre(&mut self, p: Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }
    fn union(&mut self, b: &Boite) {
        self.min = self.min.min(b.min);
        self.max = self.max.max(b.max);
    }
    fn aire(&self) -> f32 {
        let d = (self.max - self.min).max(Vec3::ZERO);
        2.0 * (d.x * d.y + d.y * d.z + d.z * d.x)
    }
}

/// Construit l'arbre englobant des triangles (découpe SAH par paniers, sur l'axe le plus
/// long des centres).
pub(crate) fn construire_arbre(triangles: &[[Vec3; 3]]) -> Arbre {
    let boites: Vec<Boite> = triangles
        .iter()
        .map(|t| {
            let mut b = Boite::VIDE;
            t.iter().for_each(|p| b.etendre(*p));
            b
        })
        .collect();
    let centres: Vec<Vec3> = boites.iter().map(|b| (b.min + b.max) * 0.5).collect();
    let mut ordre: Vec<u32> = (0..triangles.len() as u32).collect();
    let mut noeuds: Vec<[f32; 8]> = Vec::with_capacity(2 * triangles.len().max(1));
    noeuds.push([0.0; 8]);
    // (nœud, début, fin) à traiter
    let mut pile = vec![(0usize, 0usize, ordre.len())];
    while let Some((n, debut, fin)) = pile.pop() {
        let mut b = Boite::VIDE;
        let mut c = Boite::VIDE;
        for &i in &ordre[debut..fin] {
            b.union(&boites[i as usize]);
            c.etendre(centres[i as usize]);
        }
        let feuille = |noeuds: &mut Vec<[f32; 8]>| {
            noeuds[n] = [b.min.x, b.min.y, b.min.z, f32::from_bits(debut as u32), b.max.x, b.max.y, b.max.z, f32::from_bits((fin - debut) as u32)];
        };
        let compte = fin - debut;
        let etendue = c.max - c.min;
        let axe = if etendue.x >= etendue.y && etendue.x >= etendue.z { 0 } else if etendue.y >= etendue.z { 1 } else { 2 };
        if compte <= FEUILLE || etendue[axe] <= 1e-9 {
            feuille(&mut noeuds);
            continue;
        }
        // paniers : boîtes et nombres de triangles par tranche de l'axe
        let panier = |i: u32| (((centres[i as usize][axe] - c.min[axe]) / etendue[axe] * PANIERS as f32) as usize).min(PANIERS - 1);
        let mut bp = [Boite::VIDE; PANIERS];
        let mut np = [0usize; PANIERS];
        for &i in &ordre[debut..fin] {
            let k = panier(i);
            bp[k].union(&boites[i as usize]);
            np[k] += 1;
        }
        let (mut meilleur, mut cout_min) = (0, f32::MAX);
        for coupe in 1..PANIERS {
            // boîte et nombre de triangles des paniers d'un côté de la coupe
            let cote = |paniers: std::ops::Range<usize>| {
                let mut b = Boite::VIDE;
                let mut n = 0;
                for (bk, &nk) in bp[paniers.clone()].iter().zip(&np[paniers]) {
                    if nk > 0 {
                        b.union(bk);
                        n += nk;
                    }
                }
                (b, n)
            };
            let ((g, ng), (d, nd)) = (cote(0..coupe), cote(coupe..PANIERS));
            if ng == 0 || nd == 0 {
                continue;
            }
            let cout = g.aire() * ng as f32 + d.aire() * nd as f32;
            if cout < cout_min {
                (meilleur, cout_min) = (coupe, cout);
            }
        }
        // pas de découpe utile (tous dans un panier) : moitiés par la médiane
        let milieu = if cout_min == f32::MAX {
            ordre[debut..fin].sort_unstable_by(|a, b| centres[*a as usize][axe].total_cmp(&centres[*b as usize][axe]));
            debut + compte / 2
        } else {
            let tranche = &mut ordre[debut..fin];
            let mut g = 0;
            for k in 0..tranche.len() {
                if panier(tranche[k]) < meilleur {
                    tranche.swap(k, g);
                    g += 1;
                }
            }
            debut + g
        };
        let gauche = noeuds.len();
        noeuds.push([0.0; 8]);
        noeuds.push([0.0; 8]);
        noeuds[n] = [b.min.x, b.min.y, b.min.z, f32::from_bits(gauche as u32), b.max.x, b.max.y, b.max.z, f32::from_bits(0)];
        pile.push((gauche, debut, milieu));
        pile.push((gauche + 1, milieu, fin));
    }
    Arbre { noeuds, ordre }
}

fn lineaire(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

pub struct Traceur {
    sources: Vec<crate::sources::Source>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    egui: std::sync::Arc<egui::mutex::RwLock<egui_wgpu::Renderer>>,
    pipeline: wgpu::ComputePipeline,
    /// Passes du filtre à trous (pas 1, 2, 4) puis image affichée.
    filtres: [wgpu::ComputePipeline; 3],
    affichage: wgpu::ComputePipeline,
    mesure: wgpu::ComputePipeline,
    disposition: wgpu::BindGroupLayout,
    uniformes: wgpu::Buffer,
    noeuds: wgpu::Buffer,
    positions: wgpu::Buffer,
    normales: wgpu::Buffer,
    materiaux: wgpu::Buffer,
    /// Placement de la texture par triangle (origine, cosinus, sinus ; 0 : aucun).
    places: wgpu::Buffer,
    images: wgpu::TextureView,
    echantillonneur: wgpu::Sampler,
    /// Fichiers des couches de `images`.
    couches: Vec<String>,
    triangles: usize,
    cible: Option<Cible>,
    dernier: Option<ParametresTrace>,
    echantillons: u32,
    /// Images des textures déjà lues (None : illisible).
    lues: HashMap<String, Option<Arc<Vec<Vec<u8>>>>>,
}

struct Cible {
    largeur: u32,
    hauteur: u32,
    /// Tampons par pixel (cumul, filtre, guide : voir le shader), tenus par le groupe
    /// de liaison.
    _tampons: [wgpu::Buffer; 3],
    image: wgpu::Texture,
    texture: egui::TextureId,
    groupe: wgpu::BindGroup,
}

impl Traceur {
    pub fn upload_sources(&mut self, sources: &[crate::sources::Source]) {
        self.sources = sources.to_vec();
        self.dernier = None;
    }

    pub fn new(rs: &egui_wgpu::RenderState) -> Self {
        let device = rs.device.clone();
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("traceur"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let stockage = |binding, lecture_seule| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: lecture_seule }, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let disposition = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("traceur"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                stockage(1, true),
                stockage(2, true),
                stockage(3, true),
                stockage(4, true),
                stockage(5, false),
                stockage(7, true),
                stockage(10, false),
                stockage(11, false),
                wgpu::BindGroupLayoutEntry {
                    binding: 8,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 9, visibility: wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format: wgpu::TextureFormat::Rgba8Unorm, view_dimension: wgpu::TextureViewDimension::D2 },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("traceur"), bind_group_layouts: &[Some(&disposition)], immediate_size: 0 });
        let calcul = |entree| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entree),
                layout: Some(&layout),
                module: &module,
                entry_point: Some(entree),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let (pipeline, affichage, mesure) = (calcul("main"), calcul("afficher"), calcul("mesurer"));
        let filtres = ["a_trous_1", "a_trous_2", "a_trous_3"].map(calcul);
        let vide = |label| Self::tampon_de(&device, label, &[0u8; 32], wgpu::BufferUsages::STORAGE);
        Traceur {
            sources: Vec::new(),
            uniformes: device.create_buffer(&wgpu::BufferDescriptor { label: Some("traceur : réglages"), size: 384, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
            noeuds: vide("traceur : arbre"),
            positions: vide("traceur : positions"),
            normales: vide("traceur : normales"),
            materiaux: vide("traceur : matériaux"),
            places: vide("traceur : placements"),
            images: apparences::couches_images(&device, &rs.queue, &[]),
            echantillonneur: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("traceur : textures"),
                address_mode_u: wgpu::AddressMode::Repeat,
                address_mode_v: wgpu::AddressMode::Repeat,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            }),
            couches: Vec::new(),
            triangles: 0,
            cible: None,
            dernier: None,
            echantillons: 0,
            lues: HashMap::new(),
            egui: rs.renderer.clone(),
            queue: rs.queue.clone(),
            pipeline,
            filtres,
            affichage,
            mesure,
            disposition,
            device,
        }
    }

    fn tampon_de(device: &wgpu::Device, label: &str, contenu: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
        use wgpu::util::DeviceExt;
        let contenu = if contenu.is_empty() { &[0u8; 32][..] } else { contenu };
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents: contenu, usage })
    }

    /// Échantillons accumulés dans l'image actuelle.
    pub fn echantillons(&self) -> u32 {
        self.echantillons
    }

    pub fn triangles(&self) -> usize {
        self.triangles
    }

    /// Géométrie à tracer : mêmes entrées que `Renderer::upload_sommets` et
    /// `upload_indices` (triangles opaques et transparents). Erreur (rien de chargé) si
    /// un tampon dépasse la taille liable du GPU.
    #[allow(clippy::too_many_arguments)]
    pub fn charger(&mut self, sommets: &[Vertex], rendu: &[[u8; 4]], rangs: &[u32], placements: &[[f32; 4]], apparences: &[Apparence], opaques: &[u32], transparents: &[u32]) -> Result<(), String> {
        let triangles = (opaques.len() + transparents.len()) / 3;
        // positions (3 vec4) par triangle : le plus gros tampon
        let octets = triangles as u64 * 48;
        let limite = self.device.limits().max_storage_buffer_binding_size;
        if octets > limite {
            return Err(format!("lancer de rayons impossible : {triangles} triangles, {} Mo pour une limite de {} Mo de la carte graphique", octets >> 20, limite >> 20));
        }
        // matériaux, un par apparence, 12 vec4 : couleur (linéaire ; négative : celle du
        // sommet ; avec une texture : teinte sRGB qui la multiplie), rugosité ; métal,
        // transparence, émission, indice ; puis cinq cartes (couleur, relief ou normales,
        // découpe, rugosité, émission), deux vec4 chacune : couche (négative : aucune), intensité (relief :
        // profondeur en mm × intensité), drapeaux (1 inversion, 4 normales), rotation ;
        // taille (mm) et décalage
        let mut materiaux: Vec<[[f32; 4]; 12]> = Vec::new();
        let mut couches: Vec<String> = Vec::new();
        let mut images: Vec<Arc<Vec<Vec<u8>>>> = Vec::new();
        let mut couche_de = |t: &modele::Texture, lues: &mut HashMap<String, Option<Arc<Vec<Vec<u8>>>>>| {
            let image = lues.entry(t.chemin.clone()).or_insert_with(|| apparences::image_et_mipmaps(&t.chemin)).clone()?;
            match couches.iter().position(|c| *c == t.chemin) {
                Some(k) => Some(k),
                None if couches.len() < MAX_COUCHES => {
                    couches.push(t.chemin.clone());
                    images.push(image);
                    Some(couches.len() - 1)
                }
                None => None,
            }
        };
        let carte = |k: usize, t: &modele::Texture, intensite: f32, drapeaux: f32| {
            [[k as f32, intensite, drapeaux + f32::from(u8::from(t.inverser)), (t.rotation as f32).to_radians()], [t.largeur as f32, t.hauteur as f32, t.decalage[0] as f32, t.decalage[1] as f32]]
        };
        let aucune = [[-1.0, 0.0, 0.0, 0.0], [0.0; 4]];
        for a in apparences {
            let mut c = a.teinte.map_or([-1.0; 3], |t| t.map(lineaire));
            let mut couleur = aucune;
            if let Some(t) = a.textures.get(&CarteTexture::Couleur)
                && let Some(k) = couche_de(t, &mut self.lues)
            {
                c = a.teinte.map_or([1.0; 3], |t| t.map(|x| x as f32 / 255.0));
                couleur = carte(k, t, t.intensite, 0.0);
            }
            // normales prioritaires sur la carte de hauteur (une seule perturbation)
            let mut relief = aucune;
            if let Some(t) = a.textures.get(&CarteTexture::Normale)
                && let Some(k) = couche_de(t, &mut self.lues)
            {
                relief = carte(k, t, t.intensite, 4.0);
            } else if let Some(t) = a.textures.get(&CarteTexture::Relief)
                && let Some(k) = couche_de(t, &mut self.lues)
            {
                relief = carte(k, t, t.profondeur.max(2.0) as f32 * t.intensite, 0.0);
            }
            let mut simple = |carte_: CarteTexture| match a.textures.get(&carte_) {
                Some(t) => couche_de(t, &mut self.lues).map_or(aucune, |k| carte(k, t, t.intensite, 0.0)),
                None => aucune,
            };
            let [decoupe, rugosite, emission] = [CarteTexture::Decoupe, CarteTexture::Rugosite, CarteTexture::Emission].map(&mut simple);
            materiaux.push([
                [c[0], c[1], c[2], a.rugosite],
                [a.metallique, a.transparence, a.emission, a.refraction],
                couleur[0],
                couleur[1],
                relief[0],
                relief[1],
                decoupe[0],
                decoupe[1],
                rugosite[0],
                rugosite[1],
                emission[0],
                emission[1],
            ]);
        }
        if couches != self.couches {
            self.images = apparences::couches_images(&self.device, &self.queue, &images);
            self.couches = couches;
        }
        let mut places: Vec<[f32; 4]> = Vec::new();
        let mut positions: Vec<[f32; 4]> = Vec::new();
        let mut normales: Vec<[u32; 4]> = Vec::new();
        let mut triangles: Vec<[Vec3; 3]> = Vec::new();
        let paquet = |n: [i8; 4]| u32::from_le_bytes([n[0] as u8, n[1] as u8, n[2] as u8, 0]);
        let mut sources: Vec<[u32; 3]> = Vec::new();
        for t in opaques.as_chunks::<3>().0.iter().chain(transparents.as_chunks::<3>().0) {
            if t.iter().any(|&i| i as usize >= sommets.len()) {
                continue;
            }
            triangles.push(t.map(|i| Vec3::from(sommets[i as usize].pos)));
            sources.push(*t);
        }
        let arbre = construire_arbre(&triangles);
        for &k in &arbre.ordre {
            let t = sources[k as usize];
            let s = sommets[t[0] as usize];
            let rang = rangs.get(t[0] as usize).copied().unwrap_or(u32::MAX);
            let c = rendu.get(t[0] as usize).filter(|c| c[3] > 0).copied().unwrap_or(s.color);
            // couleur du triangle (sRGB) et opacité du sommet, matériau (rang + 1, 0 : aucun)
            let couleur = u32::from_le_bytes([c[0], c[1], c[2], s.color[3]]);
            let materiau = if (rang as usize) < apparences.len() { rang + 1 } else { 0 };
            for (j, &i) in t.iter().enumerate() {
                let p = sommets[i as usize].pos;
                let w = match j {
                    0 => f32::from_bits(couleur),
                    1 => f32::from_bits(materiau),
                    _ => 0.0,
                };
                positions.push([p[0], p[1], p[2], w]);
            }
            normales.push([paquet(sommets[t[0] as usize].normal), paquet(sommets[t[1] as usize].normal), paquet(sommets[t[2] as usize].normal), 0]);
            let mut pl = placements.get(t[0] as usize).copied().unwrap_or([0.0; 4]);
            if pl[3] > 1.5 {
                // Trois couples UV normalisés, sans agrandir le tampon par triangle.
                for (j, i) in t.iter().enumerate() {
                    let uv = placements.get(*i as usize).copied().unwrap_or_default();
                    let entier = |x: f32| (x.clamp(0., 1.) * 65535.).round() as u32;
                    pl[j] = f32::from_bits(entier(uv[0]) | (entier(uv[1]) << 16));
                }
            }
            places.push(pl);
        }
        let usage = wgpu::BufferUsages::STORAGE;
        self.noeuds = Self::tampon_de(&self.device, "traceur : arbre", crate::gpu::as_bytes(&arbre.noeuds), usage);
        self.positions = Self::tampon_de(&self.device, "traceur : positions", crate::gpu::as_bytes(&positions), usage);
        self.normales = Self::tampon_de(&self.device, "traceur : normales", crate::gpu::as_bytes(&normales), usage);
        self.materiaux = Self::tampon_de(&self.device, "traceur : matériaux", crate::gpu::as_bytes(&materiaux), usage);
        self.places = Self::tampon_de(&self.device, "traceur : placements", crate::gpu::as_bytes(&places), usage);
        self.triangles = triangles.len();
        // nouveaux tampons : groupe à refaire, accumulation recommencée
        if let Some(c) = self.cible.take() {
            self.egui.write().free_texture(&c.texture);
        }
        self.dernier = None;
        Ok(())
    }

    fn cible(&mut self, largeur: u32, hauteur: u32) {
        if self.cible.as_ref().is_some_and(|c| c.largeur == largeur && c.hauteur == hauteur) {
            return;
        }
        // deux vec4 par pixel dans chacun, un de plus pour la luminance moyenne (8
        // tampons de stockage liés en tout : le minimum garanti par WebGPU par étage)
        let pixels = largeur as u64 * hauteur as u64;
        let tampon = |label, vec4: u64| self.device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: vec4 * 16, usage: wgpu::BufferUsages::STORAGE, mapped_at_creation: false });
        let tampons = [tampon("traceur : cumul", 2 * pixels), tampon("traceur : filtre", 2 * pixels), tampon("traceur : guide", 2 * pixels + 1)];
        let image = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("traceur : image"),
            size: wgpu::Extent3d { width: largeur, height: hauteur, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let vue = image.create_view(&Default::default());
        let texture = {
            let mut egui = self.egui.write();
            match self.cible.take() {
                Some(c) => {
                    egui.update_egui_texture_from_wgpu_texture(&self.device, &vue, wgpu::FilterMode::Linear, c.texture);
                    c.texture
                }
                None => egui.register_native_texture(&self.device, &vue, wgpu::FilterMode::Linear),
            }
        };

        fn entree(binding: u32, b: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
            wgpu::BindGroupEntry { binding, resource: b.as_entire_binding() }
        }
        let groupe = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("traceur"),
            layout: &self.disposition,
            entries: &[
                entree(0, &self.uniformes),
                entree(1, &self.noeuds),
                entree(2, &self.positions),
                entree(3, &self.normales),
                entree(4, &self.materiaux),
                entree(5, &tampons[0]),
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&vue) },
                entree(7, &self.places),
                entree(10, &tampons[1]),
                entree(11, &tampons[2]),
                wgpu::BindGroupEntry { binding: 8, resource: wgpu::BindingResource::TextureView(&self.images) },
                wgpu::BindGroupEntry { binding: 9, resource: wgpu::BindingResource::Sampler(&self.echantillonneur) },
            ],
        });
        self.cible = Some(Cible { largeur, hauteur, _tampons: tampons, image, texture, groupe });
        self.dernier = None;
    }

    /// Ajoute jusqu'à `passes` échantillons par pixel à l'image (recommencée si les
    /// réglages ou la taille ont changé), sans dépasser `plafond`, et la renvoie pour egui.
    /// L'image est à la taille `taille_tracee(largeur, hauteur)`.
    pub fn rendre(&mut self, p: &ParametresTrace, largeur: u32, hauteur: u32, passes: u32, plafond: u32) -> Option<egui::TextureId> {
        let (largeur, hauteur) = taille_tracee(largeur, hauteur);
        self.cible(largeur, hauteur);
        if self.dernier.as_ref() != Some(p) {
            self.dernier = Some(*p);
            self.echantillons = 0;
        }
        let c = self.cible.as_ref()?;
        let passes = passes.min(plafond.max(1).saturating_sub(self.echantillons));
        if passes == 0 {
            return Some(c.texture);
        }
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("traceur") });
        // passes du filtre selon les échantillons à la fin de cet appel : moins de
        // filtrage à mesure que l'image converge
        let fin = self.echantillons + passes;
        let passes_filtre: u32 = if fin < 128 { 3 } else if fin < 512 { 2 } else { 1 };
        let sources = crate::sources::proches(&self.sources, p.inverse_vue_proj.project_point3(Vec3::Z));
        for _ in 0..passes {
            let mut u = [0u32; 96];
            for (dst, x) in u[32..].iter_mut().zip(sources.iter().flatten()) { *dst = x.to_bits(); }
            let m = p.inverse_vue_proj.to_cols_array();
            for (k, x) in m.iter().enumerate() {
                u[k] = x.to_bits();
            }
            let s = p.soleil.normalize_or(Vec3::Z);
            [s.x, s.y, s.z, p.intensite_soleil].iter().enumerate().for_each(|(k, x)| u[16 + k] = x.to_bits());
            [p.sol[0], p.sol[1], p.sol[2], p.intensite_ciel].iter().enumerate().for_each(|(k, x)| u[20 + k] = x.to_bits());
            u[24] = largeur;
            u[25] = hauteur;
            u[26] = self.echantillons;
            u[27] = p.rebonds;
            u[28] = p.exposition.to_bits();
            u[29] = u32::from(self.triangles > 0);
            u[30] = u32::from(p.exposition_auto);
            u[31] = passes_filtre;
            // une écriture par passe : copiée dans l'ordre des commandes
            let tampon = Self::tampon_de(&self.device, "traceur : réglages de la passe", crate::gpu::as_bytes(&u), wgpu::BufferUsages::COPY_SRC);
            enc.copy_buffer_to_buffer(&tampon, 0, &self.uniformes, 0, 384);
            let mut passe = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("traceur"), timestamp_writes: None });
            passe.set_pipeline(&self.pipeline);
            passe.set_bind_group(0, &c.groupe, &[]);
            passe.dispatch_workgroups(largeur.div_ceil(8), hauteur.div_ceil(8), 1);
            drop(passe);
            self.echantillons += 1;
        }
        // luminance moyenne puis image affichée, débruitée (réglages de la dernière passe)
        let mut passe = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("traceur : débruitage"), timestamp_writes: None });
        passe.set_bind_group(0, &c.groupe, &[]);
        if p.exposition_auto {
            passe.set_pipeline(&self.mesure);
            passe.dispatch_workgroups(1, 1, 1);
        }
        for f in &self.filtres[..passes_filtre as usize] {
            passe.set_pipeline(f);
            passe.dispatch_workgroups(largeur.div_ceil(8), hauteur.div_ceil(8), 1);
        }
        passe.set_pipeline(&self.affichage);
        passe.dispatch_workgroups(largeur.div_ceil(8), hauteur.div_ceil(8), 1);
        drop(passe);
        self.queue.submit([enc.finish()]);
        Some(c.texture)
    }

    /// Attend la fin des passes envoyées au GPU.
    pub fn attendre(&self) {
        let _ = self.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
    }

    /// Image actuelle en pixels RGBA, ligne du haut en premier, et sa taille.
    pub fn lire(&self) -> Result<(u32, u32, Vec<u8>), String> {
        let c = self.cible.as_ref().ok_or("aucune image tracée")?;
        let ligne = 4 * c.largeur;
        let ligne_alignee = ligne.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let tampon = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("traceur : lecture"),
            size: (ligne_alignee * c.hauteur) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            c.image.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &tampon, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(ligne_alignee), rows_per_image: None } },
            c.image.size(),
        );
        self.queue.submit([enc.finish()]);
        let tranche = tampon.slice(..);
        let (envoi, reception) = std::sync::mpsc::channel();
        tranche.map_async(wgpu::MapMode::Read, move |r| {
            let _ = envoi.send(r);
        });
        self.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).map_err(|e| e.to_string())?;
        reception.recv().map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
        let mut out = Vec::with_capacity((ligne * c.hauteur) as usize);
        for l in tranche.get_mapped_range().map_err(|e| e.to_string())?.chunks_exact(ligne_alignee as usize) {
            out.extend_from_slice(&l[..ligne as usize]);
        }
        Ok((c.largeur, c.hauteur, out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parcours de l'arbre sur le processeur : premier triangle touché.
    fn toucher(a: &Arbre, tris: &[[Vec3; 3]], o: Vec3, d: Vec3) -> Option<(f32, u32)> {
        let mut pile = vec![0usize];
        let mut meilleur: Option<(f32, u32)> = None;
        while let Some(n) = pile.pop() {
            let x = a.noeuds[n];
            let (mn, mx) = (Vec3::new(x[0], x[1], x[2]), Vec3::new(x[4], x[5], x[6]));
            let inv = d.recip();
            let (t1, t2) = ((mn - o) * inv, (mx - o) * inv);
            let (tn, tf) = (t1.min(t2).max_element(), t1.max(t2).min_element());
            if tf < tn.max(0.0) || meilleur.is_some_and(|(m, _)| tn > m) {
                continue;
            }
            let (premier, compte) = (x[3].to_bits() as usize, x[7].to_bits() as usize);
            if compte == 0 {
                pile.extend([premier, premier + 1]);
                continue;
            }
            for &i in &a.ordre[premier..premier + compte] {
                let [p0, p1, p2] = tris[i as usize];
                let (e1, e2) = (p1 - p0, p2 - p0);
                let q = d.cross(e2);
                let det = e1.dot(q);
                if det.abs() < 1e-12 {
                    continue;
                }
                let s = o - p0;
                let u = s.dot(q) / det;
                let r = s.cross(e1);
                let v = d.dot(r) / det;
                let t = e2.dot(r) / det;
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 1e-4 && meilleur.is_none_or(|(m, _)| t < m) {
                    meilleur = Some((t, i));
                }
            }
        }
        meilleur
    }

    /// L'arbre retrouve le même premier triangle que le parcours de tous les triangles,
    /// et chaque triangle est dans une seule feuille.
    #[test]
    fn arbre_equivalent_a_la_force_brute() {
        // grille de triangles sur plusieurs plans
        let mut tris = Vec::new();
        for i in 0..30 {
            for j in 0..30 {
                let (x, y, z) = (i as f32, j as f32, ((i * 7 + j * 3) % 5) as f32);
                tris.push([Vec3::new(x, y, z), Vec3::new(x + 1.0, y, z), Vec3::new(x, y + 1.0, z + 0.3)]);
            }
        }
        let a = construire_arbre(&tris);
        let mut vus = a.ordre.clone();
        vus.sort_unstable();
        assert_eq!(vus, (0..tris.len() as u32).collect::<Vec<_>>());
        for k in 0..200 {
            let o = Vec3::new((k % 17) as f32 * 1.7 + 0.13, (k % 13) as f32 * 2.1 + 0.27, 20.0);
            let d = Vec3::new(0.05 * ((k % 5) as f32 - 2.0), 0.03 * ((k % 7) as f32 - 3.0), -1.0).normalize();
            let tout = Arbre { noeuds: vec![[-1e9, -1e9, -1e9, f32::from_bits(0), 1e9, 1e9, 1e9, f32::from_bits(tris.len() as u32)]], ordre: (0..tris.len() as u32).collect() };
            let brute = toucher(&tout, &tris, o, d);
            let arbre = toucher(&a, &tris, o, d);
            assert_eq!(arbre.map(|x| x.1), brute.map(|x| x.1), "rayon {k}");
        }
    }

    #[test]
    fn taille_tracee_bornee() {
        assert_eq!(taille_tracee(1600, 1000), (1600, 1000));
        let (l, h) = taille_tracee(3840, 2160);
        assert!(l as u64 * h as u64 <= PIXELS_MAX);
        assert!((l as f32 / h as f32 - 3840.0 / 2160.0).abs() < 0.01);
    }

    #[test]
    fn shader_traceur_valide() {
        use eframe::wgpu::naga;
        let module = naga::front::wgsl::parse_str(SHADER).unwrap_or_else(|e| panic!("{}", e.emit_to_string(SHADER)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
    }
}
