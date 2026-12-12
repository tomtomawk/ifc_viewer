
@group(1) @binding(0) var t_selection: texture_2d<f32>;
@group(1) @binding(1) var t_ombres: texture_depth_2d_array;
@group(1) @binding(2) var s_ombres: sampler_comparison;
@group(1) @binding(3) var t_ao: texture_2d<f32>;
// apparences des matériaux (style Réaliste) : images en couches, réglages par rang
// (22 vec4 : teinte et rugosité ; métallique, transparence, émission, teinte réglée ;
// profondeur du relief (mm), hauteur de l'herbe (mm) ; puis par carte (couche,
// intensité, drapeaux : 1 inverser + 2 anti-répétition, rotation) et (largeur, hauteur,
// décalage) en mm, couche < 0 : aucune)
@group(1) @binding(4) var t_apparences: texture_2d_array<f32>;
@group(1) @binding(5) var s_apparences: sampler;
@group(1) @binding(6) var<storage, read> apparences: array<vec4f>;

// rang valide dans la table des apparences (22 vec4 par apparence, sans limite de nombre)
fn rang_valide(rang: i32) -> bool {
    return rang >= 0 && rang < i32(arrayLength(&apparences) / 22u);
}
// ciel physique : vue du ciel depuis le sol (voir `rendu::ciel`)
@group(1) @binding(7) var t_ciel: texture_2d<f32>;
@group(1) @binding(8) var s_ciel: sampler;
// nuages en volume précalculés (`fs_nuages`, voir `rendu::ciel`) : hémisphère haut en
// projection azimutale équivalente de Lambert ; rgb : lumière diffusée, a : opacité
@group(1) @binding(12) var t_nuages: texture_2d<f32>;
// reflets calculés à l'écran (verre) : image des surfaces opaques et leur profondeur
@group(1) @binding(9) var t_copie: texture_2d<f32>;
@group(1) @binding(10) var t_profondeur_lue: texture_2d<f32>;
@group(1) @binding(11) var t_tuiles_motifs: texture_2d_array<f32>;

struct Sommet {
    @location(0) pos: vec3f,
    @location(1) normale: vec4f,
    @location(2) couleur: vec4f,
    @location(3) obj: u32,
    @location(4) rendu: vec4f,
    @location(5) motif: vec4f,
    @location(10) placement: vec4f,
    // rang d'apparence + 1 (0 : aucune)
    @location(11) rang: u32,
}

struct Varie {
    // invariante : même profondeur dans la pré-passe et pour les faces
    @builtin(position) @invariant clip: vec4f,
    @location(0) pos: vec3f,
    @location(1) n: vec3f,
    @location(2) c: vec4f,
    @location(3) rendu: vec4f,
    @location(4) @interpolate(flat) motif: vec4f,
    @location(5) @interpolate(flat) selection: u32,
    @location(6) @interpolate(flat) annot: u32,
    // trait : point du segment (centre de la bande) au même endroit, repère de découpe
    @location(7) centre: vec4f,
    @location(8) placement: vec4f,
    @location(9) @interpolate(flat) rang: i32,
}

fn uv_place(uv: vec2f, p: vec4f) -> vec2f {
    if p.w > 1.5 { return p.xy; }
    if p.z == 0.0 && p.w == 0.0 {
        return uv;
    }
    let d = uv - p.xy;
    return vec2f(dot(d, p.zw), dot(d, vec2f(-p.w, p.z)));
}

fn normale_projection(e: Varie) -> vec3f {
    let normale = normalize(e.n);
    let face = cross(dpdx(e.pos), dpdy(e.pos));
    if e.placement.w < 1.5 && any(e.placement.zw != vec2f(0.0)) && dot(face, face) > 1e-24 {
        return normalize(select(-face, face, dot(face, normale) >= 0.0));
    }
    return normale;
}

struct Segment {
    @location(0) pos_a: vec3f,
    @location(1) normale_a: vec4f,
    @location(2) couleur_a: vec4f,
    @location(3) obj_a: u32,
    @location(6) pos_b: vec3f,
    @location(7) normale_b: vec4f,
    @location(8) couleur_b: vec4f,
    @location(9) obj_b: u32,
}

// Épaisseur des traits (pixels de l'image).
const LARGEUR_TRAIT: f32 = 1.0;
// avance vers l'œil des traits et des annotations, en fraction de leur distance (voir
// `avancer`) : 1 cm à 50 m pour un trait. C'est la tolérance du test des traits cachés
// (`trait_cache`) : un trait derrière une face plus proche que cela la traverse.
const AVANCE_TRAIT: f32 = 2e-4;
const AVANCE_ANNOTATION: f32 = 1e-3;

// chaque objet est repéré par un octet dans la texture de sélection
// 1 : sélectionné (octet 255) ; 2 : masqué montré par « Afficher les éléments masqués » (128) ;
// 3 : démoli (48), teinté rouge et estompé ; 4 : présélectionné au survol (192), bleu
fn selectionne(obj: u32) -> u32 {
    if obj < g.selection.x {
        let r = textureLoad(t_selection, vec2i(i32(obj % 1024u), i32(obj / 1024u)), 0).r;
        if r > 0.9 {
            return 1u;
        }
        if r > 0.6 {
            return 4u;
        }
        if r > 0.25 {
            return 2u;
        }
        if r > 0.1 {
            return 3u;
        }
    }
    return 0u;
}
const MAGENTA = vec3f(0.92, 0.2, 0.75);
const SURVOL = vec3f(0.15, 0.45, 0.95);
const DEMOLI = vec3f(0.85, 0.25, 0.2);

@vertex
fn vs_main(s: Sommet) -> Varie {
    var o: Varie;
    o.pos = s.pos;
    o.rendu = s.rendu;
    o.motif = s.motif;
    o.placement = s.placement;
    o.rang = i32(s.rang) - 1;
    o.n = s.normale.xyz;
    // annotations (4ᵉ composante de la normale) : ni découpées ni blanchies en mode dessin
    o.annot = select(0u, 1u, s.normale.w > 0.5);
    o.c = s.couleur;
    o.selection = selectionne(s.obj);
    var p = passe.mvp * vec4f(s.pos, 1.0);
    // annotations (cotes, textes, tracé de la coupe) un peu avancées : elles ne se battent
    // pas avec les faces coplanaires
    if o.annot == 1u {
        p = avancer(p, AVANCE_ANNOTATION);
    }
    // arête douce (4ᵉ composante de la normale négative) : normales des deux facettes
    // dans la normale et la couleur ; tracée en noir sur la silhouette seulement, sinon
    // envoyée hors du volume de vue
    if s.normale.w < -0.5 {
        let vers_oeil = select(g.eye.xyz - s.pos, -passe.view_dir.xyz, g.eye.w > 0.5);
        if dot(s.normale.xyz, vers_oeil) * dot(s.couleur.rgb * 2.0 - 1.0, vers_oeil) > 0.0 {
            p = vec4f(2.0, 2.0, 2.0, 1.0);
        }
        o.c = vec4f(0.08, 0.08, 0.08, 1.0);
    }
    // géométrie propre à un style (arbres : proxy en Graphique, remplacement en Réaliste) :
    // motif sans code, 4ᵉ octet 1 (Graphique seulement) ou 2 (Réaliste seulement)
    if u32(s.motif.x * 255.0 + 0.5) == 0u {
        let style = u32(s.motif.w * 255.0 + 0.5);
        if (style == 1u && passe.drapeaux.z == 1u) || (style == 2u && passe.drapeaux.z == 0u) {
            p = vec4f(2.0, 2.0, 2.0, 1.0);
        }
    }
    o.clip = p;
    return o;
}

// Trait en bande de LARGEUR_TRAIT pixels (deux triangles par segment, une instance par
// segment) : net et d'épaisseur égale avec l'anticrénelage, contrairement aux lignes du
// matériel qui n'y couvrent qu'une partie des échantillons.
@vertex
fn vs_trait(s: Segment, @builtin(vertex_index) i: u32) -> Varie {
    var o: Varie;
    o.rang = -1;
    let annot = s.normale_a.w > 0.5;
    o.annot = select(0u, 1u, annot);
    o.n = s.normale_a.xyz;
    // sommet hors du volume de vue : segment écarté
    let ecarte = vec4f(2.0, 2.0, 2.0, 1.0);
    // arête douce (4ᵉ composante de la normale négative) : normales des deux facettes
    // dans la normale et la couleur ; tracée en noir sur la silhouette seulement (test au
    // milieu du segment)
    if s.normale_a.w < -0.5 {
        let m = 0.5 * (s.pos_a + s.pos_b);
        let vers_oeil = select(g.eye.xyz - m, -passe.view_dir.xyz, g.eye.w > 0.5);
        if dot(s.normale_a.xyz, vers_oeil) * dot(s.couleur_a.rgb * 2.0 - 1.0, vers_oeil) > 0.0 {
            o.clip = ecarte;
            return o;
        }
    }
    var a = passe.mvp * vec4f(s.pos_a, 1.0);
    var b = passe.mvp * vec4f(s.pos_b, 1.0);
    // segment coupé par le plan proche (profondeur inversée : z ≤ w) avant la projection
    var pa = s.pos_a;
    var pb = s.pos_b;
    let da = a.w - a.z;
    let db = b.w - b.z;
    if da < 0.0 && db < 0.0 {
        o.clip = ecarte;
        return o;
    }
    if da < 0.0 {
        let t = da / (da - db);
        a = mix(a, b, t);
        pa = mix(pa, pb, t);
    } else if db < 0.0 {
        let t = db / (db - da);
        b = mix(b, a, t);
        pb = mix(pb, pa, t);
    }
    // traits avancés vers l'œil (devant leurs faces), annotations plus encore (vs_main)
    let avance = select(AVANCE_TRAIT, AVANCE_ANNOTATION, annot);
    a = avancer(a, avance);
    b = avancer(b, avance);
    // direction et normale du segment à l'écran (pixels)
    let demi_taille = 0.5 * g.divers.zw;
    let ea = a.xy / a.w * demi_taille;
    let eb = b.xy / b.w * demi_taille;
    let l = length(eb - ea);
    let d = select(vec2f(1.0, 0.0), (eb - ea) / l, l > 1e-6);
    let nrm = vec2f(-d.y, d.x);
    // sommet i : extrémité (a ou b) et côté de la bande ; bouts prolongés d'une
    // demi-largeur (angles des contours fermés)
    var bouts = array<u32, 6>(0u, 1u, 1u, 0u, 1u, 0u);
    var cotes = array<f32, 6>(-1.0, -1.0, 1.0, -1.0, 1.0, 1.0);
    let en_b = bouts[i] == 1u;
    let decalage = (nrm * cotes[i] + d * select(-1.0, 1.0, en_b)) * (0.5 * LARGEUR_TRAIT);
    let p = select(a, b, en_b);
    o.clip = vec4f(p.xy + decalage / demi_taille * p.w, p.zw);
    o.centre = p;
    o.pos = select(pa, pb, en_b);
    o.c = select(s.couleur_a, s.couleur_b, en_b);
    if s.normale_a.w < -0.5 {
        o.c = vec4f(0.08, 0.08, 0.08, 1.0);
    }
    o.selection = selectionne(select(s.obj_a, s.obj_b, en_b));
    return o;
}

// Herbe en volume : la surface redessinée en couches (une instance par couche) jusqu'à
// la hauteur des brins ; chaque couche ne garde que la tranche des brins à sa hauteur.


struct VarieHerbe {
    @builtin(position) clip: vec4f,
    @location(0) pos: vec3f,
    @location(1) n: vec3f,
    @location(2) @interpolate(flat) rang: i32,
    @location(3) fraction: f32,
    @location(4) couleur: vec3f,
}

@vertex
fn vs_herbe(s: Sommet, @builtin(instance_index) i: u32) -> VarieHerbe {
    var o: VarieHerbe;
    let rang = i32(s.rang) - 1;
    o.rang = rang;
    var h = 0.0;
    if rang_valide(rang) {
        h = apparences[rang * 22 + 2].y * 0.001;
    }
    let f = (f32(i) + 1.0) / g.echantillon.z;
    let n = normalize(s.normale.xyz);
    let p = s.pos + n * h * f;
    o.pos = p;
    o.n = n;
    o.fraction = f;
    o.couleur = s.rendu.rgb;
    o.clip = passe.mvp * vec4f(p, 1.0);
    if h <= 0.0 {
        o.clip = vec4f(2.0, 2.0, 2.0, 1.0);
    }
    return o;
}

// Tranche d'un brin d'herbe à la hauteur relative `f` : section aplatie, orientée au
// hasard, effilée en pointe et courbée vers son plat. Trois réseaux de cellules (j = 0,
// 1, 2), un brin par cellule : réseaux tournés les uns par rapport aux autres et aux axes,
// décalés, pied tiré loin dans la cellule (un seul réseau carré alignait les brins en
// rangs). `uv` : point du sol (mm) ; `taille` : côté des cellules (mm) ; `touffe` (0..1) :
// bruit lent qui module la hauteur (touffes, zones plus rases). `haut` : hauteur relative
// au-delà de laquelle le brin est effacé (fondu au loin). Traînée : la tranche est
// prolongée vers l'arrière le long du regard (`axe`, sur `lg` cellules), pour couvrir à
// l'écran l'intervalle jusqu'à la couche du dessus en vue rasante (sinon les brins fins
// apparaissent en pointillés) ; `par_couche` : longueur de traînée qui correspond à
// l'écart d'une couche. Un point de la traînée figure le brin entre deux couches : sa
// hauteur, continue, règle largeur et teinte (pas de marches d'une couche à l'autre).
struct Brin {
    touche: bool,
    t: f32,
    // direction du plat du brin dans le plan du sol
    plat: vec2f,
    // pied du brin (mm, plan du sol)
    pied: vec2f,
    teinte: f32,
}

fn brin_herbe(uv: vec2f, taille: f32, j: f32, voisin: bool, touffe: f32, f: f32, haut: f32, axe: vec2f, lg: f32, par_couche: f32) -> Brin {
    var b: Brin;
    b.touche = false;
    // réseau j : tourné de 0,41 + 2,09·j rad (aucun axe commun avec les autres ni avec
    // X, Y), décalé d'une fraction de cellule
    let ar = 0.41 + 2.09 * j;
    let c = cos(ar);
    let sn = sin(ar);
    let rot = mat2x2f(c, sn, -sn, c);
    let q0 = rot * uv / taille + vec2f(0.37, 0.71) * j;
    let axe_r = rot * axe;
    // `voisin` : la cellule voisine côté œil, dont le brin peut prolonger sa traînée
    // jusqu'ici
    let cellule = floor(q0) - select(vec2f(0.0), round(axe_r), voisin);
    let local = q0 - cellule - 0.5;
    let graine = cellule + vec2f(17.3, 5.9) * j;
    let hb = (0.35 + 0.65 * hachage(graine + vec2f(2.7, 9.1))) * (0.6 + 0.55 * touffe);
    b.t = f / hb;
    if b.t > haut {
        return b;
    }
    let a = hachage(graine + vec2f(3.9, 4.4)) * 6.2832;
    let large = vec2f(cos(a), sin(a));
    let plat = vec2f(-large.y, large.x);
    let pied = (vec2f(hachage(graine + vec2f(1.3, 6.1)), hachage(graine + vec2f(8.4, 2.2))) - 0.5) * 0.5;
    let courbe = (hachage(graine + vec2f(7.1, 3.3)) - 0.5) * 0.6 * b.t * b.t;
    var d = local - pied - plat * courbe;
    if lg > 1e-4 {
        let s = clamp(dot(d, axe_r), 0.0, lg);
        d -= axe_r * s;
        b.t = (f + s / max(par_couche, 1e-4) / g.echantillon.z) / hb;
    }
    if b.t >= 1.0 || b.t > haut {
        return b;
    }
    let demi_largeur = 0.11 * pow(1.0 - b.t, 0.6) + 0.02;
    let q = vec2f(dot(d, large) / demi_largeur, dot(d, plat) / 0.05);
    b.touche = dot(q, q) < 1.0;
    // retour au plan du sol (rotation inverse)
    let inv = transpose(rot);
    b.plat = inv * plat;
    b.pied = inv * (cellule + 0.5 + pied - vec2f(0.37, 0.71) * j) * taille;
    b.teinte = hachage(graine + vec2f(5.3, 1.7));
    return b;
}

@fragment
fn fs_herbe(e: VarieHerbe) -> @location(0) vec4f {
    let sol = abs(e.n.z) > 0.7;
    let uvm = select(vec2f(dot(e.pos, normalize(vec3f(-e.n.y, e.n.x, 0.0) + vec3f(1e-6, 0.0, 0.0))), e.pos.z), e.pos.xy, sol);
    let uv = uvm * 1000.0;
    let dx = dpdx(uv);
    let dy = dpdy(uv);
    let k = e.rang * 22;
    let regard = select(e.pos - g.eye.xyz, passe.view_dir.xyz, g.eye.w > 0.5);
    let dist = length(e.pos - g.eye.xyz);
    let portee = select(32.0, 14.0, g.echantillon.w > 0.5);
    if dist >= portee { discard; }
    // cellules de 20 mm près de la caméra (trois réseaux : environ 7 500 brins par m²) ; au
    // loin la cellule double par niveau (jusqu'à 160 mm) pour couvrir au moins 6 pixels,
    // passage d'un niveau au suivant tramé cellule par cellule (pas de couture nette)
    // empreinte du pixel en travers du regard (la plus petite) : en vue rasante, l'autre
    // s'allonge sans que les brins, vus de côté, rapetissent à l'écran
    let empreinte = min(length(dx), length(dy));
    let niveau_f = clamp(log2(max(empreinte * 6.0 / 20.0, 1.0)), 0.0, 3.0);
    let niveau0 = floor(niveau_f);
    let niveau = niveau0 + select(0.0, 1.0, hachage(floor(uv / (20.0 * exp2(niveau0))) + vec2f(4.2, 8.6)) < niveau_f - niveau0);
    let taille = 20.0 * exp2(niveau);
    // brins effacés quand la cellule couvre moins de 3 pixels (pas de moiré), et au loin
    let fondu = (1.0 - smoothstep(0.17, 0.35, empreinte / taille)) * (1.0 - smoothstep(portee * 0.5, portee, dist));
    if e.fraction > fondu {
        discard;
    }
    // traînée : intervalle entre couches (mm) vu sous l'angle du regard, en cellules
    var axe = vec2f(0.0);
    var par_couche = 0.0;
    let horiz = length(regard.xy);
    if sol && horiz > 1e-6 {
        let ecart = apparences[k + 2].y / g.echantillon.z;
        axe = regard.xy / horiz;
        par_couche = ecart / taille / max(abs(regard.z) / horiz, 0.05);
    }
    let lg = min(par_couche, 1.2);
    // touffes : hauteur modulée par un bruit lent (35 cm et 1,2 m)
    let touffe = bruit_valeur(uv / 350.0) * 0.6 + bruit_valeur(uv / 1200.0 + vec2f(3.1, 7.7)) * 0.4;
    // trois réseaux ; en vue rasante (traînée de plus de 0,35 cellule), aussi la cellule
    // voisine côté œil de chacun
    let voisins = select(1, 2, lg > 0.35);
    var b: Brin;
    b.touche = false;
    for (var v = 0; v < voisins && !b.touche; v++) {
        for (var j = 0; j < 3 && !b.touche; j++) {
            b = brin_herbe(uv, taille, f32(j), v == 1, touffe, e.fraction, fondu, axe, lg, par_couche);
        }
    }
    if !b.touche {
        discard;
    }
    let t = b.t;
    var base = e.couleur;
    if a_carte(k, 0) {
        // teinte du brin : la texture lue à son pied, moyennée sur la cellule (une couleur
        // par brin : lue à la position de chaque tranche, le détail de la photo dessinait
        // des stries d'une couche à l'autre), mêlée à la teinte moyenne de la texture
        // (celle de la surface au loin) : pas de démarcation où les brins s'effacent
        let g_cellule = vec2f(taille, 0.0);
        let moyenne = carte(k, 0, uv, dx * 48.0, dy * 48.0).rgb;
        base = mix(moyenne, carte(k, 0, b.pied, g_cellule, g_cellule.yx).rgb, 0.45);
    }
    // racine sombre, pointe claire, quelques brins plus jaunes ; vers la teinte moyenne du
    // sol quand les brins s'effacent
    let jauni = mix(vec3f(1.0), vec3f(1.1, 1.04, 0.72), smoothstep(0.75, 1.0, b.teinte) * 0.4);
    base *= mix(vec3f(1.0), mix(0.5, 1.05, t) * (0.8 + 0.3 * b.teinte) * jauni, fondu);
    // éclairage du brin selon son plat (tourné vers l'œil) face au soleil : 0,55 à 1,45
    // fois celui du sol, 1 en moyenne
    var face = 0.5;
    let sh = length(g.soleil.xy);
    if sol && sh > 1e-4 {
        let plat = select(b.plat, -b.plat, dot(b.plat, regard.xy) > 0.0);
        face = 0.5 + 0.5 * dot(plat, g.soleil.xy / sh);
    }
    let relief = mix(1.0, 0.55 + 0.9 * face, fondu);
    let ndl = max(dot(e.n, g.soleil.xyz), 0.0);
    var ombre = 1.0;
    if passe.drapeaux.w == 1u && ndl > 0.0 {
        ombre = ensoleillement(e.pos, e.n, ndl, e.clip.xy);
    }
    var c: vec3f;
    if g.ciel[1].w > 0.5 {
        let li = lumiere();
        // même éclairage que la surface (soleil, ciel au-dessus), un peu moins de ciel au pied
        let soleil = li.soleil * ndl * relief * mix(ombre, 1.0, 0.85 * part_couvert());
        c = vers_srgb(compresser(vers_lineaire(base) * (soleil + li.e_ciel * mix(0.7, 1.0, t)) * li.k));
    } else {
        c = base * (0.45 + 0.55 * ndl * relief * ombre);
    }
    return vec4f(c, 1.0);
}

// Profondeur seule (carte d'ombres, occultation ambiante).
@vertex
fn vs_profondeur(@location(0) pos: vec3f) -> @builtin(position) vec4f {
    return passe.mvp * vec4f(pos, 1.0);
}

// Carte d'ombres des surfaces découpées (feuillage) : pixels retirés par la carte de
// découpe de leur apparence.
@vertex
fn vs_ombre_decoupe(s: Sommet) -> Varie {
    var o: Varie;
    o.pos = s.pos;
    o.n = s.normale.xyz;
    o.rendu = s.rendu;
    o.placement = s.placement;
    o.rang = i32(s.rang) - 1;
    o.clip = passe.mvp * vec4f(s.pos, 1.0);
    return o;
}

@fragment
fn fs_ombre_decoupe(e: Varie) {
    let n = normale_projection(e);
    let an = abs(n);
    let uvm = select(vec2f(dot(e.pos, normalize(vec3f(-n.y, n.x, 0.0) + vec3f(1e-6, 0.0, 0.0))), e.pos.z), e.pos.xy, an.z > 0.7);
    let uv = uv_place(uvm, e.placement) * 1000.0;
    let dx = dpdx(uv);
    let dy = dpdy(uv);
    let rang = e.rang;
    if rang_valide(rang) {
        let k = rang * 22;
        if a_carte(k, 7) && mix(1.0, carte(k, 7, uv, dx, dy).r, intensite(k, 7)) < seuil_decoupe(k, 7, dx, dy) {
            discard;
        }
    }
}

// Profondeur écrite en couleur (occultation ambiante) : une texture de profondeur ne se
// lit pas texel par texel en GLSL (backend OpenGL de wgpu).
@fragment
fn fs_profondeur(@builtin(position) p: vec4f) -> @location(0) vec4f {
    return vec4f(p.z, 0.0, 0.0, 1.0);
}

// Vrai si le fragment est retiré : plans des fenêtres de vue, coupe du mode dessin (sauf
// annotations), contour de la vue, zone de coupe 3D, cadrage.
fn retire(e: Varie) -> bool {
    let p4 = vec4f(e.pos, 1.0);
    if dot(passe.plans[0], p4) < 0.0 || dot(passe.plans[1], p4) < 0.0 {
        return true;
    }
    if e.annot == 0u && dot(passe.coupe, p4) < 0.0 {
        return true;
    }
    let nb = i32(passe.drapeaux2.w);
    if nb >= 3 {
        var dedans = false;
        let p = e.pos.xy;
        for (var i = 0; i < 128; i++) {
            if i >= nb {
                break;
            }
            let j = select(i + 1, 0, i + 1 == nb);
            let a = select(g.contour[i / 2].xy, g.contour[i / 2].zw, (i & 1) == 1);
            let b = select(g.contour[j / 2].xy, g.contour[j / 2].zw, (j & 1) == 1);
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                dedans = !dedans;
            }
        }
        if !dedans {
            return true;
        }
    }
    if e.annot == 0u {
        if passe.drapeaux2.y == 1u && (any(e.pos < g.boite_min.xyz) || any(e.pos > g.boite_max.xyz)) {
            return true;
        }
        for (var i = 0u; i < 4u; i++) {
            if i < passe.drapeaux2.z && dot(g.cadrage[i], p4) < 0.0 {
                return true;
            }
        }
    }
    return false;
}

// motifs de surface des matériaux : part d'un trait de la famille n° k au point uv du plan
// de la face (anticrénelé avec les dérivées dx, dy calculées hors des branches). Famille :
// angle, pas (nul : aucune), glissement d'un trait au suivant, origine, tirets (deux paires
// trait / blanc au plus ; période nulle : trait continu), comme en plan (mm du papier).
// famille de traits k ; mm : unités de la scène par mm du motif (papier ou réel)
fn famille(uv: vec2f, dx: vec2f, dy: vec2f, k: i32, mm: f32) -> f32 {
    let a = g.familles_motifs[3 * k];
    let b = g.familles_motifs[3 * k + 1];
    let t = g.familles_motifs[3 * k + 2];
    if a.y <= 0.0 {
        return 0.0;
    }
    let pas = a.y * mm;
    let dir = vec2f(cos(a.x), sin(a.x));
    let nrm = vec2f(-dir.y, dir.x);
    let q = uv - b.xy * mm;
    let f = dot(q, nrm) / pas;
    let w = (abs(dot(dx, nrm)) + abs(dot(dy, nrm))) / pas;
    let ligne = 1.0 - min(abs(fract(f + 0.5) - 0.5) / max(w, 1e-6), 1.0);
    let periode = b.z * mm;
    if periode <= 0.0 || ligne <= 0.0 {
        return ligne;
    }
    // position le long du trait de la ligne n° round(f), dont le départ glisse d'un
    // glissement par ligne
    let s = dot(q, dir) - round(f) * a.z * mm;
    let m = s - floor(s / periode) * periode;
    let l = abs(dot(dx, dir)) + abs(dot(dy, dir));
    // part couverte par un tiret [x0, x1] autour de m (anticrénelée sur un pixel)
    let t1 = t.x * mm;
    let b1 = t.y * mm;
    let t2 = t.z * mm;
    let c1 = clamp((min(m + l * 0.5, t1) - max(m - l * 0.5, 0.0)) / max(l, 1e-9), 0.0, 1.0);
    let x2 = t1 + b1;
    let c2 = clamp((min(m + l * 0.5, x2 + t2) - max(m - l * 0.5, x2)) / max(l, 1e-9), 0.0, 1.0);
    // tiret à cheval sur la fin de période (repris au début)
    let c3 = clamp((min(m + l * 0.5 - periode, t1) - max(m - l * 0.5 - periode, 0.0)) / max(l, 1e-9), 0.0, 1.0);
    return ligne * min(c1 + c2 + c3, 1.0);
}

fn traits_motif(code: i32, uv: vec2f, dx: vec2f, dy: vec2f) -> f32 {
    if code < 1 || code > 14 {
        return 0.0;
    }
    let t = g.table_motifs[code - 1];
    let debut = i32(t.x + 0.5);
    let n = i32(t.y + 0.5);
    // motif de modèle : mm réels (scène en mètres) ; de dessin : mm du papier
    let mm = select(g.divers.x, 0.001, t.z > 0.5);
    if t.w > 0.0 {
        let cote = t.w * mm;
        return textureSampleGrad(t_tuiles_motifs, s_apparences, uv / cote, code - 1, dx / cote, dy / cote).r;
    }
    var c = 0.0;
    for (var k = 0; k < n; k++) {
        c = max(c, famille(uv, dx, dy, debut + k, mm));
    }
    return c;
}

// part du soleil reçue en p (0 : à l'ombre) dans la cascade k : 16 échantillons d'un
// disque de Poisson tourné à chaque pixel, chacun filtré par le matériel
fn ombre_cascade(k: i32, p: vec3f, n: vec3f, ndl: f32, pixel: vec2f) -> f32 {
    var poisson = array<vec2f, 16>(
        vec2f(-0.326, -0.406), vec2f(-0.840, -0.074), vec2f(-0.696, 0.457), vec2f(-0.203, 0.621),
        vec2f(0.962, -0.195), vec2f(0.473, -0.480), vec2f(0.519, 0.767), vec2f(0.185, -0.893),
        vec2f(0.507, 0.064), vec2f(0.896, 0.412), vec2f(-0.322, -0.933), vec2f(-0.792, -0.598),
        vec2f(0.035, 0.213), vec2f(-0.420, 0.120), vec2f(0.240, -0.170), vec2f(0.110, 0.470));
    // décalage le long de la normale, plus fort en lumière rasante (acné d'ombre)
    let l = g.lumiere[k] * vec4f(p + n * g.biais[k] * (1.0 + 2.0 * (1.0 - ndl)), 1.0);
    let q0 = l.xyz / l.w * 0.5 + 0.5;
    if q0.x < 0.0 || q0.x > 1.0 || q0.y < 0.0 || q0.y > 1.0 || q0.z > 1.0 {
        return 1.0;
    }
    // ligne 0 de la texture en haut
    let q = vec3f(q0.x, 1.0 - q0.y, q0.z);
    let pas = 1.8 * select(1.0, g.ciel[1].z, g.ciel[1].w > 0.5) / vec2f(textureDimensions(t_ombres));
    let a = 6.2831853 * fract(52.9829189 * fract(dot(pixel, vec2f(0.06711056, 0.00583715))));
    let r = mat2x2f(cos(a), sin(a), -sin(a), cos(a));
    var s = 0.0;
    for (var i = 0; i < 16; i++) {
        s += textureSampleCompareLevel(t_ombres, s_ombres, q.xy + r * poisson[i] * pas, k, q.z - 0.00005);
    }
    return s / 16.0;
}

// part du soleil reçue en p : cascade de la profondeur du point, fondu vers la suivante
// sur les derniers 10 % de la tranche, et vers le plein soleil au bout de la dernière
fn ensoleillement(p: vec3f, n: vec3f, ndl: f32, pixel: vec2f) -> f32 {
    let d = dot(p - g.eye.xyz, passe.view_dir.xyz);
    var k = 0;
    for (var i = 0; i < 4; i++) {
        if d > g.cascades[i] {
            k = i + 1;
        }
    }
    if k >= 4 {
        return 1.0;
    }
    var s = ombre_cascade(k, p, n, ndl, pixel);
    let debut = select(0.0, g.cascades[max(k - 1, 0)], k > 0);
    let fondu = smoothstep(0.9, 1.0, (d - debut) / max(g.cascades[k] - debut, 1e-4));
    if fondu > 0.0 {
        let suivante = select(1.0, ombre_cascade(min(k + 1, 3), p, n, ndl, pixel), k < 3);
        s = mix(s, suivante, fondu);
    }
    return s;
}

// occultation ambiante lissée (passes à part), à la taille de la vue
fn occultation(pixel: vec2f) -> f32 {
    let t = vec2i(textureDimensions(t_ao));
    return textureLoad(t_ao, clamp(vec2i(pixel), vec2i(0), t - 1), 0).r;
}

// Ciel physique : luminance de la vue du ciel dans la direction d (même paramétrage
// que la table, voir `rendu::ciel`).
fn lut_ciel(d0: vec3f) -> vec3f {
    let d = normalize(d0);
    let r = 6360200.0;
    let rs = 6360000.0;
    let n = vec2f(192.0, 108.0);
    let u = atan2(d.y, d.x) / 6.2831853 + 0.5;
    let horizon = 3.14159265 - acos(sqrt(r * r - rs * rs) / r);
    let l = acos(clamp(d.z, -1.0, 1.0)) - horizon;
    let v = 0.5 + 0.5 * sign(l) * sqrt(abs(l) / 1.5707963);
    let uv = (vec2f(u, v) + 0.5 / n) * (n / (n + 1.0));
    // lignes du haut de la table : zénith
    return textureSampleLevel(t_ciel, s_ciel, uv, 0.0).rgb;
}

fn luminance(c: vec3f) -> f32 {
    return dot(c, vec3f(0.2126, 0.7152, 0.0722));
}

struct Lumiere {
    soleil: vec3f,
    // éclairement du ciel sur une face horizontale tournée vers le haut
    e_ciel: vec3f,
    // luminance au zénith d'un ciel couvert (ciel couvert CIE)
    gris: vec3f,
    // exposition
    k: f32,
}

// Soleil (transmis par l'atmosphère, voilé par les nuages), éclairement du ciel et
// exposition (automatique : face horizontale au soleil ramenée à 1).
fn lumiere() -> Lumiere {
    var li: Lumiere;
    let zenith = lut_ciel(vec3f(0.0, 0.0, 1.0));
    var horizon = vec3f(0.0);
    for (var i = 0; i < 6; i++) {
        let a = f32(i) * 1.0471976;
        horizon += lut_ciel(vec3f(cos(a), sin(a), 0.25)) / 6.0;
    }
    let e_clair = 3.14159265 * (0.45 * zenith + 0.55 * horizon) * g.ciel[1].x;
    let hauteur = max(g.soleil.z, 0.0);
    let nuages = g.ciel[1].y;
    // couvert : les nuages laissent passer le quart de la lumière du jour clair ; ciel
    // couvert CIE, L(h) = Lz (1 + 2 sin h) / 3, éclairement 7π/9 Lz
    let e_couvert = luminance(g.ciel[0].rgb * hauteur + e_clair) * 0.25;
    li.gris = vec3f(e_couvert * 9.0 / (7.0 * 3.14159265)) * vec3f(0.97, 0.99, 1.0);
    // nuages épars : un peu plus de lumière diffuse ; couvert : ciel CIE
    li.e_ciel = mix(e_clair * (1.0 + 0.6 * nuages * (1.0 - part_couvert())), li.gris * (7.0 * 3.14159265 / 9.0), part_couvert());
    // soleil voilé seulement s'il passe derrière un nuage, éteint par le ciel couvert
    li.soleil = g.ciel[0].rgb * (1.0 - 0.85 * densite_nuages(g.soleil.xyz, 0.0)) * (1.0 - 0.92 * part_couvert());
    let e = luminance(li.soleil) * hauteur + luminance(li.e_ciel);
    // automatique : face horizontale ramenée à 0,9 ; plafonnée au crépuscule (le ciel
    // ne devient pas blanc quand la lumière baisse)
    let e_jour = luminance(g.ciel[0].rgb) * 0.25 + 0.04;
    li.k = select(0.9 / max(e, max(e_jour, 0.02)), g.ciel[0].w, g.ciel[0].w > 0.0);
    return li;
}

// Nuages : une couche selon le genre (`g.ciel[1].w` - 1 : cumulus, stratocumulus,
// altocumulus, cirrus) ; couverture du réglage « Nuages ». Bruit fractal à hachage
// entier (pas de sin() à grand argument : grain près de l'horizon), octaves tournées
// (pas d'alignement sur une grille) et effacées sous la taille du pixel (`empreinte` :
// angle d'un pixel en radians ; 0 : détail complet).
fn hachage_nuage(i: vec2i) -> f32 {
    var h = (bitcast<u32>(i.x) * 1597334677u) ^ (bitcast<u32>(i.y) * 3812015801u);
    h = (h ^ (h >> 16u)) * 2246822519u;
    h = (h ^ (h >> 13u)) * 3266489917u;
    return f32(h ^ (h >> 16u)) / 4294967295.0;
}

fn bruit_nuage(p: vec2f) -> f32 {
    let i = vec2i(floor(p));
    let f = fract(p);
    let w = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let a = mix(hachage_nuage(i), hachage_nuage(i + vec2i(1, 0)), w.x);
    let b = mix(hachage_nuage(i + vec2i(0, 1)), hachage_nuage(i + vec2i(1, 1)), w.x);
    return mix(a, b, w.y);
}

struct Couche {
    // altitude et taille des cellules (m), étirement, largeur du bord, opacité, flocons
    altitude: f32,
    cellule: f32,
    etirement: vec2f,
    bord: f32,
    opacite: f32,
    flocons: bool,
}

fn couche_nuages() -> Couche {
    switch u32(g.ciel[1].w - 0.5) {
        case 1u: { return Couche(1200.0, 1500.0, vec2f(0.6, 1.0), 0.22, 1.0, false); }
        case 2u: { return Couche(4000.0, 450.0, vec2f(1.0, 0.75), 0.16, 0.9, true); }
        case 3u: { return Couche(9000.0, 4000.0, vec2f(0.12, 1.0), 0.35, 0.6, false); }
        default: { return Couche(1500.0, 900.0, vec2f(1.0), 0.14, 1.0, false); }
    }
}

fn densite_nuages(d: vec3f, empreinte: f32) -> f32 {
    let n = g.ciel[1].y;
    if n < 0.01 || d.z < 0.01 {
        return 0.0;
    }
    let c = couche_nuages();
    // taille d'un pixel dans le plan du bruit (projection sur la couche)
    let f = champ_nuages(d.xy * (c.altitude / d.z), c, empreinte * c.altitude / (c.cellule * d.z * d.z), 6);
    return c.opacite * smoothstep(seuil_nuages(c), seuil_nuages(c) + c.bord, f) * smoothstep(0.01, 0.1, d.z);
}

// champ fractal de la couche au point horizontal x (m), ramené à 0..1 ; `e` : taille
// d'un pixel en cellules (octaves plus fines effacées)
fn champ_nuages(x: vec2f, c: Couche, e0: f32, octaves: i32) -> f32 {
    var q = x / c.cellule * c.etirement;
    // déformation lente : contours bourgeonnants plutôt que taches de bruit
    q += (vec2f(bruit_nuage(q * 0.35 + vec2f(3.1, 7.7)), bruit_nuage(q * 0.35 + vec2f(11.4, 1.9))) - 0.5) * 1.2;
    var e = e0;
    var f = 0.0;
    var a = 0.5;
    var somme = 0.0;
    for (var k = 0; k < octaves; k++) {
        var b = bruit_nuage(q);
        if c.flocons {
            b = 1.0 - abs(2.0 * b - 1.0);
        }
        f += a * mix(0.5, b, 1.0 - smoothstep(0.2, 0.6, e));
        somme += a;
        q = mat2x2f(1.6, 1.2, -1.2, 1.6) * q + vec2f(17.3, 9.1);
        e *= 2.0;
        a *= 0.5;
    }
    return f / somme;
}

// flocons (1 - |2b - 1|) : moyenne plus haute, seuil relevé
fn seuil_nuages(c: Couche) -> f32 {
    return mix(0.72, 0.3, g.ciel[1].y) + select(0.0, 0.2, c.flocons);
}

// Nuages en volume (panorama `fs_nuages` ; voile du soleil : couche plate) : la couche a une épaisseur, parcourue par pas depuis
// l'observateur (au sol, à l'origine) ; densité = champ de la couche, profil vertical
// (base plate, sommet en dôme) et érosion par un bruit 3D ; lumière du soleil
// atténuée vers le soleil (quelques pas), diffusion avant/arrière, ciel ambiant plus
// sombre à la base ; perspective aérienne : les nuages lointains se fondent dans le
// ciel. Rend la lumière diffusée (rgb) et l'opacité (a).
fn hachage3(i: vec3i) -> f32 {
    var h = (bitcast<u32>(i.x) * 1597334677u) ^ (bitcast<u32>(i.y) * 3812015801u) ^ (bitcast<u32>(i.z) * 2798796415u);
    h = (h ^ (h >> 16u)) * 2246822519u;
    h = (h ^ (h >> 13u)) * 3266489917u;
    return f32(h ^ (h >> 16u)) / 4294967295.0;
}

fn bruit3(p: vec3f) -> f32 {
    let i = vec3i(floor(p));
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hachage3(i), hachage3(i + vec3i(1, 0, 0)), w.x), mix(hachage3(i + vec3i(0, 1, 0)), hachage3(i + vec3i(1, 1, 0)), w.x), w.y);
    let b = mix(mix(hachage3(i + vec3i(0, 0, 1)), hachage3(i + vec3i(1, 0, 1)), w.x), mix(hachage3(i + vec3i(0, 1, 1)), hachage3(i + vec3i(1, 1, 1)), w.x), w.y);
    return mix(a, b, w.z);
}

// cumulus et stratocumulus ; altocumulus et cirrus (minces, hauts) restent plats
fn volumetrique() -> bool {
    return g.ciel[1].y > 0.01 && g.ciel[1].w > 0.5 && g.ciel[1].w < 2.5;
}

// épaisseur de la couche (m) selon le genre
fn epaisseur_nuages() -> f32 {
    switch u32(g.ciel[1].w - 0.5) {
        case 1u: { return 700.0; }
        default: { return 1800.0; }
    }
}

// densité (0..1) au point p ; `detail` : taille d'un pixel (m) à cette distance,
// négative : forme seule (pas d'érosion)
fn densite_volume(p: vec3f, c: Couche, epaisseur: f32, detail: f32) -> f32 {
    let h = (p.z - c.altitude) / epaisseur;
    if h <= 0.0 || h >= 1.0 {
        return 0.0;
    }
    // champ de la couche déformé en hauteur et modulé en 3D : pas de colonnes
    // (contour extrudé verticalement)
    let grand = c.cellule * 0.45;
    let w = vec2f(bruit3(p / grand + vec3f(0.0, 0.0, 3.7)), bruit3(p / grand + vec3f(8.1, 2.3, 0.0))) - 0.5;
    var f = champ_nuages(p.xy + w * grand * 0.8, c, max(detail, 0.0) / c.cellule, 4);
    f += (bruit3(p / (c.cellule * 0.3) + vec3f(1.7, 4.2, 9.3)) - 0.5) * 0.18;
    let coeur = clamp((f - seuil_nuages(c)) / (c.bord + 0.12), 0.0, 1.0);
    // Base ondulée, sommet en dôme (seuls les cœurs montent haut)
    // Le même bruit que celui du contour décale la condensation à la base.
    let base = 0.035 + 0.065 * w.x;
    let profil = smoothstep(base, base + 0.085, h) * (1.0 - smoothstep(0.25, 1.0, h));
    var dens = clamp(coeur - (1.0 - profil), 0.0, 1.0);
    if dens <= 0.0 || detail < 0.0 {
        return dens;
    }
    // érosion des bords : bourgeons au sommet, effilochage à la base
    let echelle = c.cellule * 0.12;
    let fin = 1.0 - smoothstep(0.25, 0.7, detail / echelle);
    let q = p / echelle;
    let b = 0.42 * bruit3(q) + 0.31 * bruit3(q * 2.6 + vec3f(5.2, 1.3, 7.1))
        + 0.19 * bruit3(q * 6.1 + vec3f(2.9, 8.4, 3.3)) + 0.08 * bruit3(q * 12.7);
    let erosion = clamp(0.5 + (b - 0.5) * 1.65 * fin, 0.0, 1.0) * mix(0.62, 0.44, h);
    return smoothstep(0.0, 0.57, (dens - erosion) / (1.0 - erosion));
}

fn phase_hg(cos_t: f32, k: f32) -> f32 {
    // Henyey-Greenstein, 1 pour une diffusion isotrope
    return (1.0 - k * k) / pow(1.0 + k * k - 2.0 * k * cos_t, 1.5);
}

fn nuages_volume(d: vec3f, li: Lumiere, empreinte: f32, decalage: f32) -> vec4f {
    let c = couche_nuages();
    let epaisseur = epaisseur_nuages();
    if d.z < 0.005 {
        return vec4f(0.0);
    }
    let t0 = c.altitude / d.z;
    let t1 = min((c.altitude + epaisseur) / d.z, t0 + 6000.0);
    if t0 > 60000.0 {
        return vec4f(0.0);
    }
    let s = g.soleil.xyz;
    let cos_t = dot(d, s);
    let phase = mix(phase_hg(cos_t, 0.55), phase_hg(cos_t, -0.15), 0.35);
    let e_soleil = g.ciel[0].rgb * max(s.z, 0.0) / max(s.z, 0.05);
    // extinction (1/m) d'un nuage plein
    let sigma = 0.006 * c.opacite;
    // pas d'environ 50 m (48 à 120 pas) ; détail effacé sous la taille d'un pas
    let n = i32(clamp((t1 - t0) / 50.0, 48.0, 120.0));
    let dt = (t1 - t0) / f32(n);
    var trans = 1.0;
    var lumiere_diffusee = vec3f(0.0);
    var opacite = 0.0;
    for (var i = 0; i < n; i++) {
        let t = t0 + (f32(i) + decalage) * dt;
        let p = d * t;
        let dens = densite_volume(p, c, epaisseur, empreinte * t * 0.6);
        if dens <= 0.0 {
            continue;
        }
        // vers le soleil : 5 pas croissants, forme seule
        var od = 0.0;
        var pas = 40.0;
        var q = p;
        for (var k = 0; k < 5; k++) {
            q += s * pas;
            od += densite_volume(q, c, epaisseur, -1.0) * pas;
            pas *= 2.0;
        }
        let tau = od * sigma;
        // diffusion multiple approchée : une part de la lumière traverse plus loin
        let soleil = e_soleil * phase * (exp(-tau) + 0.35 * exp(-tau * 0.2));
        let h = clamp((p.z - c.altitude) / epaisseur, 0.0, 1.0);
        // Le bas du volume reçoit moins de ciel. Les bords éclairés à
        // contre-jour diffusent davantage que le cœur dense.
        let ouverture = mix(0.23, 1.0, smoothstep(0.0, 0.85, h)) * mix(0.72, 1.0, exp(-tau));
        let ciel = li.e_ciel * vec3f(0.91, 0.96, 1.0) * ouverture;
        let lisere = 0.42 * smoothstep(0.55, 1.0, cos_t) * exp(-tau) * (1.0 - dens);
        let l = 0.85 * (soleil * (1.0 + lisere) + ciel) / 3.14159265;
        let a = 1.0 - exp(-dens * sigma * dt);
        // perspective aérienne
        let voile = exp(-t / 28000.0);
        lumiere_diffusee += trans * a * voile * l;
        opacite += trans * a * voile;
        trans *= 1.0 - a;
        if trans < 0.01 {
            break;
        }
    }
    return vec4f(lumiere_diffusee, opacite);
}

// direction (hémisphère haut) → coordonnées du panorama des nuages, et retour
fn uv_nuages(d: vec3f) -> vec2f {
    let h = length(d.xy);
    let xy = select(vec2f(0.0), d.xy / h * sqrt(max(1.0 - d.z, 0.0)), h > 1e-6);
    return xy * 0.5 + 0.5;
}

fn direction_nuages(uv: vec2f) -> vec3f {
    var xy = uv * 2.0 - 1.0;
    let r2 = dot(xy, xy);
    if r2 > 1.0 {
        xy /= sqrt(r2);
    }
    let z = 1.0 - min(r2, 1.0);
    let h = length(xy);
    return vec3f(select(vec2f(0.0), xy / h * sqrt(max(1.0 - z * z, 0.0)), h > 1e-6), z);
}

// Panorama des nuages : recalculé seulement quand le soleil ou les réglages du ciel
// changent (le parcours en volume est trop coûteux pour chaque image)
@fragment
fn fs_nuages(e: VarieCiel) -> @location(0) vec4f {
    let d = direction_nuages(vec2f(0.5 + 0.5 * e.ndc.x, 0.5 - 0.5 * e.ndc.y));
    let empreinte = length(fwidth(d));
    // décalage des pas d'un texel à l'autre (hachage, sans motif) : pas de tranches
    return nuages_volume(d, lumiere(), empreinte, hachage_nuage(vec2i(e.clip.xy) + vec2i(3571, 7919)));
}

// part du ciel couvert (couverture au-delà de 75 %)
fn part_couvert() -> f32 {
    return smoothstep(0.75, 1.0, g.ciel[1].y);
}

// luminance du ciel vu dans la direction d (nuages : vers le gris du ciel couvert) ;
// `empreinte` : angle d'un pixel (radians, 0 : détail complet)
fn radiance_ciel(d: vec3f, li: Lumiere, empreinte: f32) -> vec3f {
    let horizon = normalize(vec3f(d.xy, 0.0) + vec3f(1e-6, 0.0, 0.0));
    let couvert = li.gris * (1.0 + 2.0 * max(d.z, 0.0)) / 3.0;
    if d.z >= 0.0 {
        var ciel = lut_ciel(d) * g.ciel[1].x;
        var dn = 0.0;
        if !volumetrique() { dn = densite_nuages(d, empreinte); }
        if volumetrique() {
            let v = textureSampleLevel(t_nuages, s_ciel, uv_nuages(d), 0.0);
            ciel = ciel * (1.0 - v.a) + v.rgb;
        } else if dn > 0.0 {
            // nuage : albédo 0,8 sous le soleil (non voilé) et le ciel, plus clair à
            // contre-jour (diffusion vers l'avant) ; ombre propre : densité un peu plus
            // loin vers le soleil (côté opposé au soleil plus sombre, relief des cumulus)
            let s = g.soleil.xyz;
            let vers_soleil = normalize(d + normalize(s - d * dot(s, d) + vec3f(1e-6)) * 0.03);
            let ombre = clamp(densite_nuages(vers_soleil, empreinte * 2.0) * 1.3, 0.0, 1.0);
            let e_soleil = g.ciel[0].rgb * max(s.z, 0.0);
            let avant = 1.0 + 2.5 * pow(max(dot(d, s), 0.0), 6.0);
            let epais = select(1.0, 0.3, g.ciel[1].w > 3.5);
            let lumineux = mix(1.0, 0.45, ombre * epais) * mix(1.0, 0.85, dn * epais);
            let nuage = 0.8 * (e_soleil * avant * lumineux + li.e_ciel * mix(1.0, 0.7, dn * epais)) / 3.14159265;
            ciel = mix(ciel, nuage, dn);
        }
        return mix(ciel, couvert, part_couvert());
    }
    // sol : albédo sous l'éclairement du soleil et du ciel, voilé vers l'horizon
    let sol = g.ciel[2].rgb * (li.soleil * max(g.soleil.z, 0.0) + li.e_ciel) / 3.14159265;
    let voile = mix(lut_ciel(horizon) * g.ciel[1].x, li.gris / 3.0, g.ciel[1].y);
    return mix(sol, voile, exp(d.z * 25.0));
}

fn vers_lineaire(c: vec3f) -> vec3f {
    return pow(max(c, vec3f(0.0)), vec3f(2.2));
}

fn vers_srgb(c: vec3f) -> vec3f {
    return pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.2));
}

// compression douce des hautes lumières (au-delà de 0,8)
fn compresser(c: vec3f) -> vec3f {
    let x = max(c - 0.8, vec3f(0.0));
    return min(c, vec3f(0.8)) + 0.2 * (1.0 - exp(-x / 0.2));
}

// Fond de ciel : triangle plein écran au plus loin.
struct VarieCiel {
    @builtin(position) clip: vec4f,
    @location(0) ndc: vec2f,
}

@vertex
fn vs_ciel(@builtin(vertex_index) i: u32) -> VarieCiel {
    var o: VarieCiel;
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    o.clip = vec4f(p, 0.0, 1.0);
    o.ndc = p;
    return o;
}

fn point_ecran(ndc: vec2f, z: f32) -> vec3f {
    let q = g.inv_vp * vec4f(ndc, z, 1.0);
    return q.xyz / q.w;
}

@fragment
fn fs_ciel(e: VarieCiel) -> @location(0) vec4f {
    let pres = point_ecran(e.ndc, -1.0);
    var d = normalize(point_ecran(e.ndc, 1.0) - pres);
    // vue orthographique : rayons parallèles, ouverts comme une perspective de 60°
    if g.eye.w > 0.5 {
        let centre = point_ecran(vec2f(0.0), -1.0);
        let demi = max(length(point_ecran(vec2f(1.0, 0.0), -1.0) - centre), 1e-6);
        d = normalize(d + (pres - centre) / demi * 0.58);
    }
    // angle d'un pixel (dérivées hors branche : contrôle uniforme)
    let empreinte = length(fwidth(d));
    let li = lumiere();
    // luminance du ciel à l'échelle des surfaces (blanc diffus : éclairement / π)
    var c = radiance_ciel(d, li, empreinte) * li.k * 3.14159265;
    // disque du soleil (0,27° de rayon apparent, agrandi par la taille du soleil)
    let rayon = 0.0047 * g.ciel[1].z;
    let a = acos(clamp(dot(d, g.soleil.xyz), -1.0, 1.0));
    let w = max(fwidth(a), 1e-5);
    let disque = 1.0 - smoothstep(rayon - w, rayon + w, a);
    c += li.soleil * li.k * disque * 40.0 * select(1.0, 0.0, d.z < 0.0);
    // tramage d'un demi-pas de 8 bits (triangulaire) : pas de bandes dans les dégradés
    let pixel = vec2i(e.clip.xy);
    let tramage = (hachage_nuage(pixel) + hachage_nuage(pixel + vec2i(7919, 104729)) - 1.0) / 255.0;
    return vec4f(vers_srgb(compresser(c)) + tramage, 1.0);
}

// Composition en lumière linéaire d'une vitre fermée sur la copie des opaques.
// La cible mélange en sRGB. Résoudre cible = fond + couverture * (source - fond)
// pour deux faces identiques, avec assez de couverture pour garder la source dans [0,1].
fn couche_vitrage(fond: vec3f, transmission: f32, teinte: vec3f, apport: vec3f) -> vec4f {
    let t2 = transmission * transmission;
    let cible = vers_srgb(min(vec3f(1.0), vers_lineaire(fond) * teinte * t2 + apport * (1.0 + transmission)));
    let delta = cible - fond;
    let marge = select(fond, 1.0 - fond, delta >= vec3f(0.0));
    let besoin = abs(delta) / max(marge, vec3f(1e-5));
    let couverture = clamp(max(1.0 - t2, max(besoin.x, max(besoin.y, besoin.z))), 0.001, 1.0);
    return vec4f(clamp(fond + delta / couverture, vec3f(0.0), vec3f(1.0)), 1.0 - sqrt(1.0 - couverture));
}

// Reflet calculé à l'écran : le rayon réfléchi (p, direction r) avance dans la scène,
// projeté à chaque pas sur l'image des surfaces opaques ; touché quand il passe derrière
// la surface vue à cet endroit (épaisseur bornée). Rend la couleur (déjà exposée,
// linéaire) et la confiance (0 : rien trouvé, bords de l'image estompés).
fn reflet_ecran(p: vec3f, r: vec3f) -> vec4f {
    let taille = vec2f(textureDimensions(t_profondeur_lue));
    let rapide = g.echantillon.w > 0.5;
    var pas = select(0.15, 0.25, rapide);
    var q = p + r * 0.05;
    var precedent = q;
    for (var i = 0; i < select(64, 24, rapide); i++) {
        precedent = q;
        q += r * pas;
        pas *= select(1.09, 1.22, rapide);
        let c = passe.mvp * vec4f(q, 1.0);
        if c.w <= 1e-4 {
            break;
        }
        let ndc = c.xyz / c.w;
        if abs(ndc.x) > 1.0 || abs(ndc.y) > 1.0 || ndc.z < 0.0 || ndc.z > 1.0 {
            break;
        }
        let uv = vec2f(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
        let zs = textureLoad(t_profondeur_lue, clamp(vec2i(uv * taille), vec2i(0), vec2i(taille) - 1), 0).r;
        // Profondeur inversée : un échantillon plus proche a un z supérieur.
        if zs <= ndc.z { continue; }
        let s = point_ecran(ndc.xy, 1.0 - 2.0 * zs);
        if length(q - s) < min(3.0, pas * 2.5) {
            // affinage par dichotomie entre le pas précédent et celui-ci
            var a = precedent;
            var b = q;
            for (var j = 0; j < select(6, 4, rapide); j++) {
                let m = (a + b) * 0.5;
                let cm = passe.mvp * vec4f(m, 1.0);
                let nm = cm.xyz / cm.w;
                let um = vec2f(nm.x * 0.5 + 0.5, 0.5 - nm.y * 0.5);
                let zm = textureLoad(t_profondeur_lue, clamp(vec2i(um * taille), vec2i(0), vec2i(taille) - 1), 0).r;
                if zm > nm.z { b = m; } else { a = m; }
            }
            let cb = passe.mvp * vec4f(b, 1.0);
            let nb = cb.xyz / cb.w;
            let ub = vec2f(nb.x * 0.5 + 0.5, 0.5 - nb.y * 0.5);
            // La dichotomie peut converger sur une silhouette sans toucher sa surface.
            let zb = textureLoad(t_profondeur_lue, clamp(vec2i(ub * taille), vec2i(0), vec2i(taille) - 1), 0).r;
            let ecart = length(b - point_ecran(nb.xy, 1.0 - 2.0 * zb));
            let confiance = 1.0 - smoothstep(0.035, 0.18 + min(0.12, pas * 0.04), ecart);
            if confiance <= 0.0 { continue; }
            let couleur = vers_lineaire(textureSampleLevel(t_copie, s_ciel, ub, 0.0).rgb);
            let bord = 1.0 - smoothstep(0.8, 1.0, max(abs(nb.x), abs(nb.y)));
            return vec4f(couleur, confiance * bord * (1.0 - f32(i) / 64.0 * 0.5));
        }
    }
    return vec4f(0.0);
}

// carte j de l'apparence de rang r au point uv (mm, plan de la face), dérivées dx, dy
fn carte(k: i32, j: i32, uv: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
    let a = apparences[k + 3 + 2 * j];
    let b = apparences[k + 4 + 2 * j];
    let c = cos(a.w);
    let s = sin(a.w);
    let rot = mat2x2f(c, -s, s, c);
    let taille = max(b.xy, vec2f(1.0));
    let q = rot * (uv - b.zw) / taille;
    let inv = vec2f(1.0, -1.0);
    let gx = rot * dx / taille * inv;
    let gy = rot * dy / taille * inv;
    var t = textureSampleGrad(t_apparences, s_apparences, vec2f(q.x, 1.0 - q.y), i32(a.x), gx, gy);
    let drapeaux = u32(a.z + 0.5);
    if (drapeaux & 2u) != 0u {
        // anti-répétition : second échantillonnage tourné de 37° et réduit, mélangé selon
        // un bruit à grande échelle (6 m)
        let r2 = mat2x2f(0.7986, -0.6018, 0.6018, 0.7986);
        let q2 = r2 * q * 0.73 + vec2f(0.37, 0.61);
        let t2 = textureSampleGrad(t_apparences, s_apparences, vec2f(q2.x, 1.0 - q2.y), i32(a.x), r2 * gx * 0.73, r2 * gy * 0.73);
        let m = bruit_valeur(uv / 6000.0) * 0.65 + bruit_valeur(uv / 1700.0) * 0.35;
        t = mix(t, t2, smoothstep(0.35, 0.65, m));
    }
    if (drapeaux & 1u) != 0u {
        t = vec4f(1.0 - t.rgb, t.a);
    }
    return t;
}

fn hachage(p: vec2f) -> f32 {
    return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

// bruit de valeurs (0..1), lissé
fn bruit_valeur(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    return mix(mix(hachage(i), hachage(i + vec2f(1.0, 0.0)), w.x), mix(hachage(i + vec2f(0.0, 1.0)), hachage(i + vec2f(1.0, 1.0)), w.x), w.y);
}

// Seuil de découpe selon la réduction de la texture : au loin, le masque moyenné
// baisse ; le seuil baisse avec lui (le feuillage garde sa couverture).
fn seuil_decoupe(k: i32, j: i32, dx: vec2f, dy: vec2f) -> f32 {
    let taille = max(apparences[k + 4 + 2 * j].xy, vec2f(1.0));
    let lod = log2(max(max(length(dx / taille), length(dy / taille)) * 1024.0, 1.0));
    return 0.5 * (1.0 - clamp((lod - 2.0) * 0.1, 0.0, 0.55));
}

fn a_carte(k: i32, j: i32) -> bool {
    return apparences[k + 3 + 2 * j].x >= 0.0;
}

fn intensite(k: i32, j: i32) -> f32 {
    return apparences[k + 3 + 2 * j].y;
}

struct Effet {
    base: vec3f,
    n: vec3f,
    alpha: f32,
    occl: f32,
    rug: f32,
    metal: f32,
    emis: vec3f,
    coupe: bool,
    // surface découpée (feuillage) : éclairage enveloppant, comme une végétation translucide
    feuillage: bool,
}

// Apparence de rang r : couleur, rugosité, métallique, relief, normales, occlusion,
// transparence, découpe et émission (cartes dans l'ordre de `CarteTexture::TOUTES`).
// Projection d'une apparence : point dans le plan de projection (m), ses dérivées à
// l'écran, axes u et v de ce plan.
struct Projection {
    uv: vec2f,
    dx: vec2f,
    dy: vec2f,
    u: vec3f,
    v: vec3f,
}

// Projection plane sur la face : repère de la face (le même que celui des motifs de
// surface).
fn projection_face(n0: vec3f, uvm: vec2f, dxm: vec2f, dym: vec2f, placement: vec4f) -> Projection {
    let vert = abs(n0.z) <= 0.7;
    let u = select(vec3f(1.0, 0.0, 0.0), normalize(vec3f(-n0.y, n0.x, 0.0) + vec3f(1e-6, 0.0, 0.0)), vert);
    let v = select(vec3f(0.0, 1.0, 0.0), vec3f(0.0, 0.0, 1.0), vert);
    let rot = select(placement.zw, vec2f(1.0, 0.0), placement.w > 1.5 || all(placement.zw == vec2f(0.0)));
    return Projection(uvm, dxm, dym, u * rot.x + v * rot.y, v * rot.x - u * rot.y);
}

// Projection sur un plan vertical d'axe horizontal `u` (dérivées exactes : `u` constant).
fn projection_verticale(u: vec3f, pos: vec3f, dpx: vec3f, dpy: vec3f) -> Projection {
    let v = vec3f(0.0, 0.0, 1.0);
    return Projection(vec2f(dot(pos, u), pos.z), vec2f(dot(dpx, u), dpx.z), vec2f(dot(dpy, u), dpy.z), u, v);
}

// Apparence d'une face verticale courbe (normales lissées : troncs, poteaux ronds). La
// projection de la face y suit la normale : sa coordonnée horizontale dépend alors de la
// distance à l'origine du projet et non du rayon (texture comprimée, moyennée en
// aplat). Ici, projections sur les deux plans verticaux des axes, mélangées selon la
// normale (puissance 4 : mélange court autour des diagonales).
fn effet_courbe(r: i32, pos: vec3f, dpx: vec3f, dpy: vec3f, n0: vec3f, n: vec3f, base: vec3f, vd: vec3f) -> Effet {
    let wx = n0.x * n0.x * n0.x * n0.x;
    let wy = n0.y * n0.y * n0.y * n0.y;
    let w = wy / max(wx + wy, 1e-6);
    let ux = vec3f(0.0, select(-1.0, 1.0, n0.x >= 0.0), 0.0);
    let uy = vec3f(select(1.0, -1.0, n0.y >= 0.0), 0.0, 0.0);
    if w < 0.02 {
        return effet_apparence(r, projection_verticale(ux, pos, dpx, dpy), n0, n, base, vd);
    }
    if w > 0.98 {
        return effet_apparence(r, projection_verticale(uy, pos, dpx, dpy), n0, n, base, vd);
    }
    let a = effet_apparence(r, projection_verticale(ux, pos, dpx, dpy), n0, n, base, vd);
    let b = effet_apparence(r, projection_verticale(uy, pos, dpx, dpy), n0, n, base, vd);
    var e = a;
    e.base = mix(a.base, b.base, w);
    e.n = normalize(mix(a.n, b.n, w));
    e.alpha = mix(a.alpha, b.alpha, w);
    e.occl = mix(a.occl, b.occl, w);
    e.rug = mix(a.rug, b.rug, w);
    e.metal = mix(a.metal, b.metal, w);
    e.emis = mix(a.emis, b.emis, w);
    e.coupe = select(a.coupe, b.coupe, w > 0.5);
    return e;
}

fn effet_apparence(r: i32, pr: Projection, n0: vec3f, n: vec3f, base: vec3f, vd: vec3f) -> Effet {
    let k = r * 22;
    let p0 = apparences[k];
    let p1 = apparences[k + 1];
    // scène en mètres, textures en mm réels
    let uvm = pr.uv;
    let dxm = pr.dx;
    let dym = pr.dy;
    var uv = uvm * 1000.0;
    let dx = dxm * 1000.0;
    let dy = dym * 1000.0;
    let u = pr.u;
    let v = pr.v;
    let p2 = apparences[k + 2];
    // parallaxe (relief) : marche dans la carte de hauteur le long du regard, 16 pas ;
    // le point trouvé sert à toutes les cartes
    if a_carte(k, 3) && p2.x > 0.0 {
        let nf = select(n0, -n0, dot(n0, vd) < 0.0);
        let vt = vec3f(dot(vd, u), dot(vd, v), max(dot(vd, nf), 0.08));
        let decal = -vt.xy / vt.z * p2.x * intensite(k, 3);
        let depart = uv;
        var couche = 0.0;
        var precedent = 0.0;
        for (var i = 0; i < 16; i++) {
            let profondeur = 1.0 - carte(k, 3, depart + decal * couche, dx, dy).r;
            if couche >= profondeur {
                // affinage entre les deux derniers pas
                let avant = 1.0 - carte(k, 3, depart + decal * precedent, dx, dy).r;
                let t = clamp((avant - precedent) / max((avant - precedent) - (profondeur - couche), 1e-4), 0.0, 1.0);
                couche = mix(precedent, couche, t);
                break;
            }
            precedent = couche;
            couche += 1.0 / 16.0;
        }
        uv = depart + decal * couche;
    }
    var e: Effet;
    e.base = base;
    e.n = n;
    e.alpha = 1.0 - p1.y;
    e.occl = 1.0;
    e.rug = p0.w;
    e.metal = p1.x;
    e.coupe = false;
    e.feuillage = a_carte(k, 7);
    if a_carte(k, 0) {
        let t = carte(k, 0, uv, dx, dy);
        let teinte = select(vec3f(1.0), p0.rgb, p1.w > 0.5);
        e.base = mix(base, t.rgb * teinte, intensite(k, 0));
    }
    if a_carte(k, 1) {
        e.rug = mix(e.rug, carte(k, 1, uv, dx, dy).r, intensite(k, 1));
    }
    if a_carte(k, 2) {
        e.metal = mix(e.metal, carte(k, 2, uv, dx, dy).r, intensite(k, 2));
    }
    if a_carte(k, 3) {
        // relief : pente de la hauteur (10 mm pour l'échelle complète, joint de maçonnerie)
        // sur un texel
        let pas = max(apparences[k + 10].xy, vec2f(1.0)) / 1024.0;
        let h0 = carte(k, 3, uv, dx, dy).r;
        let hx = carte(k, 3, uv + vec2f(pas.x, 0.0), dx, dy).r;
        let hy = carte(k, 3, uv + vec2f(0.0, pas.y), dx, dy).r;
        let gr = vec2f(hx - h0, hy - h0) / pas * max(p2.x, 0.01) * intensite(k, 3);
        e.n = normalize(e.n - u * gr.x - v * gr.y);
    }
    if a_carte(k, 4) {
        let t = carte(k, 4, uv, dx, dy).xyz * 2.0 - 1.0;
        e.n = normalize(mix(e.n, normalize(u * t.x + v * t.y + e.n * max(t.z, 0.05)), intensite(k, 4)));
    }
    if a_carte(k, 5) {
        e.occl = mix(1.0, carte(k, 5, uv, dx, dy).r, intensite(k, 5));
    }
    // transparence (noir : transparent) et découpe (noir : retiré)
    if a_carte(k, 6) {
        e.alpha *= mix(1.0, carte(k, 6, uv, dx, dy).r, intensite(k, 6));
    }
    if a_carte(k, 7) {
        e.coupe = mix(1.0, carte(k, 7, uv, dx, dy).r, intensite(k, 7)) < seuil_decoupe(k, 7, dx, dy);
    }
    // pelouse (matériau à herbe en volume) : le sol prend l'aspect des brins vus de loin,
    // là où ils s'effacent : plus sombre (ombre entre les brins) et pommelé en touffes ;
    // le grain fin s'efface quand un pixel couvre plus de 6 cm (pas de scintillement)
    if p2.y > 0.0 {
        let uv_mm = uvm * 1000.0;
        let pied = max(length(dxm), length(dym)) * 1000.0;
        let fin = 1.0 - smoothstep(60.0, 240.0, pied);
        let touffes = mix(0.5, bruit_valeur(uv_mm / 300.0), fin) * 0.6 + bruit_valeur(uv_mm / 1300.0) * 0.4;
        e.base *= 0.86 * (0.82 + 0.36 * touffes);
    }
    // émission : luminance ramenée à 1 pour 1000 cd/m²
    let lum = clamp(p1.z / 1000.0, 0.0, 1.0);
    e.emis = e.base * lum;
    if a_carte(k, 8) {
        e.emis = carte(k, 8, uv, dx, dy).rgb * intensite(k, 8) * select(1.0, lum, p1.z > 0.0);
    }
    return e;
}

// pré-passe de profondeur (couleur non écrite) : mêmes fragments retirés que `fs_main`
@fragment
fn fs_prepasse(e: Varie) -> @location(0) vec4f {
    if retire(e) {
        discard;
    }
    return vec4f(0.0);
}

@fragment
fn fs_main(e: Varie) -> @location(0) vec4f {
    var n = normalize(e.n);
    let n0 = n;
    // motif de surface : traits dans le plan de la face, épaisseur d'un pixel (dérivées
    // calculées avant toute branche)
    let n_uv = normale_projection(e);
    let an = abs(n_uv);
    let uvm = uv_place(select(vec2f(dot(e.pos, normalize(vec3f(-n_uv.y, n_uv.x, 0.0) + vec3f(1e-6, 0.0, 0.0))), e.pos.z), e.pos.xy, an.z > 0.7), e.placement);
    let dxm = dpdx(uvm);
    let dym = dpdy(uvm);
    // face verticale courbe (normale qui tourne de plus de 0,2 rad par mètre : rayon de
    // moins de 5 m) : apparence projetée par `effet_courbe`
    let dpx = dpdx(e.pos);
    let dpy = dpdy(e.pos);
    let courbure = max(length(dpdx(n)), length(dpdy(n))) / max(max(length(dpx), length(dpy)), 1e-6);
    let courbe = an.z <= 0.7 && courbure > 0.2 && all(e.placement.zw == vec2f(0.0));
    if retire(e) {
        discard;
    }
    let dessin = passe.drapeaux.x == 1u;
    let sans_eclairage = passe.drapeaux.y == 1u;
    let materiaux = passe.drapeaux.z == 1u;
    let portees = passe.drapeaux.w == 1u;
    let ao_actif = passe.drapeaux2.x == 1u;
    // faces du dessin : blanches, elles masquent les arêtes cachées
    let blanc = dessin && e.annot == 0u;
    if blanc && !portees && !ao_actif {
        if e.selection == 2u {
            return vec4f(mix(vec3f(1.0), MAGENTA, 0.45), 1.0);
        }
        if e.selection == 3u {
            return vec4f(mix(vec3f(1.0), DEMOLI, 0.3), 1.0);
        }
        // survol (4) : seules les arêtes vues et coupées sont surlignées (fs_plat)
        return vec4f(select(vec3f(1.0), vec3f(1.0, 0.82, 0.62), e.selection == 1u), 1.0);
    }
    // premier plan (4 bits bas : 0 aucun, 15 uni, sinon motif de la table) et arrière-plan
    // (4 bits hauts : 0 uni, sinon motif de la table)
    let code_motif = i32(e.motif.x * 255.0 + 0.5);
    let premier = code_motif & 15;
    let arriere = code_motif >> 4u;
    let trait_premier = traits_motif(premier, uvm, dxm, dym);
    let trait_arriere = traits_motif(arriere, uvm, dxm, dym);
    let vd = select(normalize(g.eye.xyz - e.pos), -passe.view_dir.xyz, g.eye.w > 0.5);
    if dot(n, vd) < 0.0 {
        n = -n;
    }
    let fill = normalize(vec3f(-0.5, -0.7, 0.2));
    // ombres, réglages indépendants du style : part du soleil reçue, lumière ambiante reçue
    let ndl = max(dot(n, g.soleil.xyz), 0.0);
    var ombre = 1.0;
    if portees && ndl > 0.0 {
        ombre = ensoleillement(e.pos, n, ndl, e.clip.xy);
    }
    var ao = 1.0;
    if ao_actif && e.annot == 0u {
        ao = occultation(e.clip.xy);
    }
    let motifs = !materiaux && e.annot == 0u;
    // arrière-plan de surface : uni (couleur des faces), sinon faces blanches
    var base = select(e.c.rgb, vec3f(1.0), blanc || (motifs && arriere != 0));
    if motifs && premier == 15 {
        base = e.motif.yzw;
    }
    var d: f32;
    // ciel physique (style Réaliste) : soleil, ciel et exposition
    let physique = materiaux && g.ciel[1].w > 0.5;
    var li: Lumiere;
    if physique {
        li = lumiere();
    }
    var eclairement = vec3f(1.0);
    // apparence du matériau (rang porté par le sommet)
    var app = false;
    var fx: Effet;
    if materiaux || e.placement.w > 1.5 {
        if e.rendu.a > 0.5 {
            base = e.rendu.rgb;
        }
        let rang = e.rang;
        if e.annot == 0u && rang_valide(rang) {
            app = true;
            if courbe {
                fx = effet_courbe(rang, e.pos, dpx, dpy, n0, n, base, vd);
            } else {
                fx = effet_apparence(rang, projection_face(n_uv, uvm, dxm, dym, e.placement), n0, n, base, vd);
            }
            if fx.coupe {
                discard;
            }
            base = fx.base * (1.0 - 0.85 * fx.metal);
            n = fx.n;
            ao *= fx.occl;
        }
        // calcul physique en valeurs linéaires (retour en sRGB à la fin)
        if physique {
            base = vers_lineaire(base);
            if app {
                fx.base = vers_lineaire(fx.base);
            }
        }
        var ndl = max(dot(n, g.soleil.xyz), 0.0);
        if app && fx.feuillage {
            ndl = 0.35 + 0.65 * ndl;
        }
        // ciel (hémisphère), soleil, un peu de lumière vers l'œil ; l'occultation éteint
        // surtout le ciel, un peu le soleil
        d = (0.30 + 0.28 * (0.5 + 0.5 * n.z)) * ao + 0.62 * ndl * ombre * mix(1.0, ao, 0.35) + 0.05 * max(dot(n, vd), 0.0);
        if physique {
            // ciel au-dessus, sol (albédo) au-dessous ; ombres adoucies par les nuages
            let e_sol = g.ciel[2].rgb * (luminance(li.soleil) * max(g.soleil.z, 0.0) + luminance(li.e_ciel));
            let e_n = li.e_ciel * (0.5 + 0.5 * n.z) + e_sol * (0.5 - 0.5 * n.z);
            let ombre_n = mix(ombre, 1.0, 0.85 * part_couvert());
            eclairement = (li.soleil * ndl * ombre_n * mix(1.0, ao, 0.35) + e_n * ao) * li.k;
            // Approximation ponctuelle, 500 lux pour une surface blanche de référence.
            for (var i = 0; i < 16; i += 2) {
                let src = g.sources[i];
                if src.w <= 0.0 { break; }
                let rayon = src.xyz - e.pos;
                let d2 = max(dot(rayon, rayon), 0.04);
                if d2 < src.w {
                    let attenuation = (1.0 - smoothstep(0.5 * src.w, src.w, d2)) / d2;
                    eclairement += g.sources[i+1].rgb * (ao * max(dot(n, rayon), 0.0) * inverseSqrt(d2) * attenuation / 500.0);
                }
            }
            d = 1.0;
        }
    } else if sans_eclairage || blanc {
        // aplats : les ombres assombrissent sans éclairer
        d = (1.0 - 0.35 * select(0.0, 1.0 - ombre, ndl > 0.0)) * mix(0.55, 1.0, ao);
    } else {
        // éclairage graphique ; soleil des ombres quand elles sont portées
        let sun = select(normalize(vec3f(0.35, 0.25, 0.9)), g.soleil.xyz, portees);
        d = 0.50 * ao + 0.38 * max(dot(n, sun), 0.0) * ombre + 0.12 * max(dot(n, fill), 0.0) * ao + 0.12 * max(dot(n, vd), 0.0);
    }
    var c = base * d * eclairement;
    var a = e.c.a;
    var deja_expose = false;
    if app {
        // reflet du soleil (rugosité, métallique) et émission
        let h = normalize(g.soleil.xyz + vd);
        let brillance = mix(256.0, 4.0, fx.rug);
        let reflet = pow(max(dot(n, h), 0.0), brillance) * (1.0 - fx.rug) * max(dot(n, g.soleil.xyz), 0.0) * ombre;
        // reflet du ciel (ciel bleuté en haut, sol chaud en bas) : part de Fresnel (Schlick),
        // estompée par la rugosité ; un métal reflète dans sa couleur
        let rv = reflect(-vd, n);
        var ciel = mix(vec3f(0.42, 0.40, 0.37), mix(vec3f(0.80, 0.86, 0.93), vec3f(0.45, 0.62, 0.85), smoothstep(0.0, 0.8, rv.z)), smoothstep(-0.15, 0.05, rv.z));
        var soleil_reflet = vec3f(1.0);
        if physique {
            // reflet : direction variable d'un pixel à l'autre, nuages sans fin détail
            ciel = radiance_ciel(rv, li, 0.02) * li.k * 3.14159265;
            soleil_reflet = li.soleil * li.k;
        }
        let indice = clamp(apparences[e.rang * 22 + 2].z, 1.0, 3.0);
        let r0 = (indice - 1.0) / (indice + 1.0);
        let f0 = mix(vec3f(r0 * r0), fx.base, fx.metal);
        let fresnel = f0 + (1.0 - f0) * pow(1.0 - max(dot(n, vd), 0.0), 5.0);
        let poli = mix((1.0 - fx.rug) * (1.0 - fx.rug), 1.0 - 0.68 * fx.rug, fx.metal);
        let part = fresnel * poli;
        // Lobe spéculaire GGX pour le métal. La rugosité élargit la surbrillance.
        let nh = clamp(dot(n, h), 0.0, 1.0);
        let nl = max(dot(n, g.soleil.xyz), 0.0);
        let nv = max(dot(n, vd), 0.0);
        let a2 = max(0.0025, fx.rug * fx.rug * fx.rug * fx.rug);
        let denom = nh * nh * (a2 - 1.0) + 1.0;
        let distribution = a2 / max(denom * denom, 1e-6);
        let vis = 0.5 / max(nl * sqrt(nv * nv * (1.0 - a2) + a2) + nv * sqrt(nl * nl * (1.0 - a2) + a2), 1e-4);
        let speculaire = mix(vec3f(min(1.0, 15.0 * r0 * r0) * reflet * 2.0),
            f0 * min(distribution * vis * nl, 24.0) * ombre, fx.metal) * soleil_reflet;
        if fx.alpha < 0.999 {
            // Fresnel diélectrique non polarisé, indice de l'apparence Revit.
            let ct = sqrt(max(0.0, 1.0 - (1.0 - nv * nv) / (indice * indice)));
            let rs = (nv - indice * ct) / max(nv + indice * ct, 1e-5);
            let rp = (indice * nv - ct) / max(indice * nv + ct, 1e-5);
            let fv = 0.5 * (rs * rs + rp * rp) * poli;
            let corps = 1.0 - sqrt(clamp(1.0 - fx.alpha, 0.0, 1.0));
            let transmission = (1.0 - corps) * (1.0 - fv);
            let poids = fv * mix(1.0, ao, 0.5);
            let diffus = c * corps * (1.0 - fv);
            if physique && g.ciel[2].w > 0.5 {
                let depoli = max(smoothstep(0.2, 0.5, fx.rug), smoothstep(0.55, 0.95, fx.alpha));
                var envir = ciel;
                if depoli < 1.0 && poids > 0.0 {
                    let ecran = reflet_ecran(e.pos, rv);
                    envir = mix(ciel, ecran.rgb, ecran.a * (1.0 - depoli));
                }
                // Verre clair : absorption teintée. Le verre dépoli conserve sa diffusion.
                let teinte = mix(vec3f(1.0), fx.base, corps * (1.0 - depoli));
                let fond = textureLoad(t_copie, vec2i(e.clip.xy), 0).rgb;
                let apport = compresser(envir * poids + speculaire * 4.0 + diffus * depoli + fx.emis);
                let couche = couche_vitrage(fond, transmission, teinte, apport);
                c = couche.rgb;
                a = couche.a;
                deja_expose = true;
            } else {
                a = clamp(1.0 - transmission, 0.02, 1.0);
                c = (ciel * poids + speculaire * 4.0 + diffus + fx.emis) / a;
            }
        } else {
            c = c * (1.0 - part) + ciel * part * mix(1.0, ao, 0.5) + speculaire + fx.emis;
            a = max(fx.alpha, max(part.r, max(part.g, part.b)));
        }
    }
    if !deja_expose {
        c = select(min(c, vec3f(1.0)), vers_srgb(compresser(c)), physique);
    }
    if motifs && arriere != 0 {
        c = mix(c, e.c.rgb, trait_arriere);
    }
    if motifs && premier != 0 && premier != 15 {
        c = mix(c, e.motif.yzw, trait_premier);
    }
    if e.selection == 1u {
        c = mix(c, vec3f(1.0, 0.55, 0.1), 0.65);
        a = max(a, 0.8);
    }
    if e.selection == 2u {
        c = mix(c, MAGENTA, 0.7);
        a = max(a, 0.6);
    }
    if e.selection == 3u {
        c = mix(c, DEMOLI, 0.55);
    }
    return vec4f(c, a);
}

// Poché de la coupe : sans ombrage ; le survol n'y est pas montré (seulement sur les
// traits, `fs_plat`).
@fragment
fn fs_coupe(e: Varie) -> @location(0) vec4f {
    if retire(e) {
        discard;
    }
    if e.selection == 2u {
        return vec4f(mix(e.c.rgb, MAGENTA, 0.8), 1.0);
    }
    if e.selection == 3u {
        return vec4f(mix(e.c.rgb, DEMOLI, 0.8), 1.0);
    }
    return vec4f(select(e.c.rgb, mix(e.c.rgb, vec3f(1.0, 0.55, 0.1), 0.65), e.selection == 1u), 1.0);
}

// Traits et contours de la coupe : sans ombrage.
// Profondeur de la face vue au pixel i (copie des faces opaques ; 0 : fond).
fn profondeur_face(i: vec2i) -> f32 {
    let maxi = vec2i(textureDimensions(t_profondeur_lue)) - 1;
    return textureLoad(t_profondeur_lue, clamp(i, vec2i(0), maxi), 0).r;
}

// Trait caché par une face : la profondeur de la face est lue au pixel du centre du trait
// puis prolongée par sa pente jusqu'au point exact du trait. Le trait d'une arête est
// ainsi à la profondeur de ses faces des deux côtés (aucune ne le recouvre, même de
// biais), et un trait derrière une couche mince est caché dès qu'il en est plus loin que
// son avance (`AVANCE_TRAIT`). La pente du pixel lu est prise à gauche et à droite, en
// haut et en bas (une face étroite, de loin, n'a pas deux pixels) : caché seulement si
// toutes les prolongations le cachent.
fn trait_cache(centre: vec4f) -> bool {
    let ndc = centre.xyz / centre.w;
    let px = vec2f(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5) * vec2f(textureDimensions(t_profondeur_lue));
    let i = vec2i(floor(px));
    let z = profondeur_face(i);
    if z <= 0.0 {
        return false;
    }
    let d = px - (vec2f(i) + g.echantillon.xy);
    // différences vers les quatre voisins (fond : pas de pente de ce côté)
    let v = vec4f(profondeur_face(i - vec2i(1, 0)), profondeur_face(i + vec2i(1, 0)), profondeur_face(i - vec2i(0, 1)), profondeur_face(i + vec2i(0, 1)));
    let pentes = select(vec4f(z - v.x, v.y - z, z - v.z, v.w - z), vec4f(0.0), v <= vec4f(0.0));
    let ex = min(pentes.x * d.x, pentes.y * d.x);
    let ey = min(pentes.z * d.y, pentes.w * d.y);
    return ndc.z < z + ex + ey;
}

@fragment
fn fs_plat(e: Varie) -> @location(0) vec4f {
    if retire(e) || trait_cache(e.centre) {
        discard;
    }
    if e.selection == 2u {
        return vec4f(mix(e.c.rgb, MAGENTA, 0.8), 1.0);
    }
    if e.selection == 3u {
        return vec4f(mix(e.c.rgb, DEMOLI, 0.8), 1.0);
    }
    if e.selection == 4u {
        return vec4f(mix(e.c.rgb, SURVOL, 0.8), 1.0);
    }
    return vec4f(select(e.c.rgb, mix(e.c.rgb, vec3f(1.0, 0.55, 0.1), 0.65), e.selection == 1u), 1.0);
}
