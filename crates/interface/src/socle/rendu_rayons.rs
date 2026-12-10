//! Aperçu progressif du projet dans la vue 3D, avec le traceur utilisé par BIMluce.
use crate::*;
use moteur3d::traceur::{ParametresTrace, Traceur};
use std::time::Duration;
use web_time::Instant;

const PAUSE_NAVIGATION: Duration = Duration::from_millis(150);
const ECHANTILLONS_MAX: u32 = 1024;

pub(crate) struct RenduRayons {
    gpu: Option<eframe::egui_wgpu::RenderState>,
    actif: bool,
    traceur: Option<Traceur>,
    indices: (Vec<u32>, Vec<u32>),
    charge: bool,
    derniere_matrice: Option<glam::Mat4>,
    dernier_mouvement: Option<Instant>,
    echantillons_affiches: Option<u32>,
}

impl RenduRayons {
    pub(crate) fn new(gpu: Option<&eframe::egui_wgpu::RenderState>) -> Self {
        Self {
            gpu: gpu
                .filter(|rs| rs.device.limits().max_storage_buffers_per_shader_stage >= 8)
                .cloned(),
            actif: false,
            traceur: None,
            indices: Default::default(),
            charge: false,
            derniere_matrice: None,
            dernier_mouvement: None,
            echantillons_affiches: None,
        }
    }

    pub(crate) fn indices_visibles(&mut self, opaques: Vec<u32>, transparents: Vec<u32>) {
        self.indices = (opaques, transparents);
        self.charge = false;
    }

    fn vue_immobile(
        &mut self,
        ctx: &egui::Context,
        matrice: glam::Mat4,
        interaction: bool,
    ) -> bool {
        let maintenant = Instant::now();
        let mouvement = self
            .derniere_matrice
            .replace(matrice)
            .is_some_and(|m| m != matrice);
        if mouvement || interaction {
            self.dernier_mouvement = Some(maintenant);
        }
        if interaction {
            return false;
        }
        if let Some(t) = self.dernier_mouvement
            && let Some(delai) = PAUSE_NAVIGATION.checked_sub(maintenant.duration_since(t))
            && !delai.is_zero()
        {
            ctx.request_repaint_after(delai);
            return false;
        }
        true
    }

    fn tracer(
        &mut self,
        scene: &Scene,
        params: &ParametresTrace,
        [largeur, hauteur]: [u32; 2],
    ) -> Result<Option<egui::TextureId>, String> {
        let Some(gpu) = &self.gpu else {
            return Ok(None);
        };
        let traceur = self.traceur.get_or_insert_with(|| Traceur::new(gpu));
        if !self.charge {
            // Le volume simplifié des familles végétales est réservé au style graphique.
            for indices in [&mut self.indices.0, &mut self.indices.1] {
                let mut visibles = 0;
                for debut in (0..indices.len()).step_by(3) {
                    if scene.motifs_surface.get(indices[debut] as usize).is_some_and(|m| m[3] == 1) {
                        continue;
                    }
                    indices.copy_within(debut..debut + 3, visibles);
                    visibles += 3;
                }
                indices.truncate(visibles);
            }
            traceur.charger(
                &scene.vertices,
                &scene.couleurs_rendu,
                &scene.rangs_apparence,
                &scene.placements_surface,
                &scene.apparences,
                &self.indices.0,
                &self.indices.1,
            )?;
            self.charge = true;
        }
        let image = traceur.rendre(params, largeur, hauteur, 1, ECHANTILLONS_MAX);
        self.echantillons_affiches = image.map(|_| traceur.echantillons());
        Ok(image)
    }
}

impl Application {
    pub(crate) fn bouton_lancer_rayons(&mut self, ui: &mut egui::Ui) {
        let rendu = &mut self.rendu_rayons;
        let aide = if rendu.gpu.is_none() {
            "Le périphérique graphique ne prend pas en charge ce rendu."
        } else {
            "Éclairage progressif de la vue 3D à l’arrêt. Le rendu courant reprend pendant la navigation, la sélection et les découpes."
        };
        let info = rendu.echantillons_affiches.map_or_else(
            || aide.to_owned(),
            |n| format!("{aide}\n{n} échantillons par pixel"),
        );
        if ui
            .add_enabled(
                rendu.gpu.is_some(),
                egui::Button::selectable(rendu.actif, "Lancer de rayons"),
            )
            .on_hover_text(info)
            .on_disabled_hover_text(aide)
            .clicked()
        {
            rendu.actif = !rendu.actif;
            rendu.echantillons_affiches = None;
        }
    }

    pub(crate) fn image_vue(
        &mut self,
        ui: &egui::Ui,
        params: &FrameParams,
        taille: [u32; 2],
        navigation: bool,
        interaction: bool,
    ) -> Option<egui::TextureId> {
        let precedents = self.rendu_rayons.echantillons_affiches.take();
        let [largeur, hauteur] = taille;
        if largeur == 0 || hauteur == 0 {
            return None;
        }
        if self.rendu_rayons.actif
            && self.vue_3d()
            && !self.vue_en_plan()
            && self.jeu_actif().is_none()
            && !self.afficher_masques
            && params.boite.is_none()
            && params.coupe.is_none()
            && params.cadrage.is_empty()
            && params.contour_vue.is_empty()
            && !params.selected.iter().any(|&s| s != 0)
            && self
                .rendu_rayons
                .vue_immobile(ui.ctx(), params.mvp, interaction)
            && let Some(scene) = &self.scene
        {
            let trace = parametres_trace(params, &self.ciel);
            match self.rendu_rayons.tracer(scene, &trace, taille) {
                Ok(Some(id)) => {
                    if precedents != Some(ECHANTILLONS_MAX) {
                        ui.ctx().request_repaint();
                    }
                    return Some(id);
                }
                Ok(None) => {}
                Err(e) => {
                    self.rendu_rayons.actif = false;
                    self.error = Some(e);
                }
            }
        }
        self.renderer
            .as_mut()?
            .paint(params, largeur, hauteur, navigation)
    }
}

fn parametres_trace(params: &FrameParams, ciel: &modele::soleil::ReglagesCiel) -> ParametresTrace {
    // Même exposition de base que dans la visionneuse BIMluce.
    let soleil = params.direction_soleil;
    let intensite_soleil = ciel.intensite_soleil * (1.0 - 0.75 * ciel.nuages.clamp(0.0, 1.0));
    let intensite_ciel = ciel.intensite_ciel;
    let eclairement = 3.0 * soleil.z.max(0.15) * intensite_soleil + 0.8 * intensite_ciel;
    let exposition = 0.9 / eclairement.max(0.05)
        * if ciel.exposition_auto {
            1.0
        } else {
            2f32.powf(ciel.exposition)
        };
    ParametresTrace {
        inverse_vue_proj: params.mvp.inverse(),
        soleil,
        intensite_soleil,
        intensite_ciel,
        sol: ciel.sol.map(|x| (x as f32 / 255.0).powf(2.2)),
        exposition,
        exposition_auto: ciel.exposition_auto,
        rebonds: 4,
    }
}
