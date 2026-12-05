//! Poteaux et poutres : type de section (famille de profil ou rectangle, dimensions,
//! matériau ; deux listes, `types_poteaux` et `types_poutres`), pose de l'instance
//! (justification horizontale, arase de référence) et solide de la poutre.
//!
//! Trois niveaux, comme les murs : la famille de profil (`Projet::profils`) donne une
//! forme de section paramétrée ; le type de poutre choisit un profil (ou une section
//! rectangulaire), ses dimensions et son matériau ; l'instance (`Barre`) porte son axe,
//! son niveau, sa justification et son arase.
use crate::{Barre, GenreBarre, Projet};
use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

#[path = "raccord_poutre.rs"]
mod raccord;

/// Type de poteau ou de poutre. Sans profil : section rectangulaire `largeur` × `hauteur`
/// (mm). Avec profil : contour de la famille de profil, mis à l'échelle de `largeur` ×
/// `hauteur` (encombrement de la section).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TypeSection {
    pub id: String,
    pub nom: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profil: Option<String>,
    pub largeur: f64,
    pub hauteur: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub materiau: Option<String>,
}

/// Position de la poutre par rapport à la ligne tracée, dans le sens du tracé.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Justification {
    /// La ligne tracée est la face gauche ; la poutre est à droite.
    Gauche,
    #[default]
    Axe,
    /// La ligne tracée est la face droite ; la poutre est à gauche.
    Droite,
}

impl Justification {
    pub const TOUTES: [Justification; 3] = [Justification::Gauche, Justification::Axe, Justification::Droite];

    pub fn libelle(self) -> &'static str {
        match self {
            Justification::Gauche => "Gauche",
            Justification::Axe => "Axe",
            Justification::Droite => "Droite",
        }
    }

    /// Justification suivante (Ctrl pendant le tracé).
    pub fn suivante(self) -> Self {
        match self {
            Justification::Gauche => Justification::Axe,
            Justification::Axe => Justification::Droite,
            Justification::Droite => Justification::Gauche,
        }
    }

    /// Décalage du milieu de la section depuis la ligne tracée, le long de la normale
    /// gauche (mm).
    pub fn decalage(self, largeur: f64) -> f64 {
        match self {
            Justification::Gauche => -largeur / 2.0,
            Justification::Axe => 0.0,
            Justification::Droite => largeur / 2.0,
        }
    }

    fn est_axe(&self) -> bool {
        *self == Justification::Axe
    }
}

/// Hauteur de référence d'une poutre : la cote Z de l'axe (`Barre::debut[2]`, relative au
/// niveau) désigne son arase supérieure, son axe ou son arase inférieure.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Arase {
    Superieure,
    #[default]
    Axe,
    Inferieure,
}

impl Arase {
    pub const TOUTES: [Arase; 3] = [Arase::Superieure, Arase::Axe, Arase::Inferieure];

    pub fn libelle(self) -> &'static str {
        match self {
            Arase::Superieure => "Arase supérieure",
            Arase::Axe => "Axe",
            Arase::Inferieure => "Arase inférieure",
        }
    }

    /// Bas de la section depuis la cote de référence, pour une hauteur `h`.
    pub fn bas(self, h: f64) -> f64 {
        match self {
            Arase::Superieure => -h,
            Arase::Axe => -h / 2.0,
            Arase::Inferieure => 0.0,
        }
    }

    fn est_axe(&self) -> bool {
        *self == Arase::Axe
    }
}

/// Pose d'une poutre (champs à plat dans le JSON de la barre).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct PosePoutre {
    #[serde(default, skip_serializing_if = "Justification::est_axe")]
    pub justification: Justification,
    #[serde(default, skip_serializing_if = "Arase::est_axe")]
    pub arase: Arase,
}

/// Sommet d'un poteau attaché à un niveau, comme le haut d'un mur (`Haut::Niveau`).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SommetPoteau {
    pub niveau: String,
    /// Décalage du sommet par rapport au niveau (mm).
    #[serde(default)]
    pub decalage: f64,
}

impl Projet {
    /// Recale le sommet des poteaux attachés à un niveau (`fin[2]`, relatif au niveau de
    /// base) : ils suivent l'altitude de leurs niveaux comme le haut des murs. Un niveau
    /// absent laisse le poteau tel quel (refusé par la vérification).
    pub fn recaler_poteaux(&mut self) {
        let altitude = |id: &str| self.niveaux.iter().find(|n| n.id == id).map(|n| n.altitude);
        let cotes: Vec<Option<f64>> = self
            .barres
            .iter()
            .map(|b| {
                let s = b.sommet.as_ref().filter(|_| b.genre == GenreBarre::Poteau)?;
                Some(altitude(&s.niveau)? + s.decalage - altitude(&b.niveau)?)
            })
            .collect();
        for (b, z) in self.barres.iter_mut().zip(cotes) {
            if let Some(z) = z {
                b.fin[2] = (z * 1000.0).round() / 1000.0 + 0.0;
            }
        }
    }
}

impl Projet {
    /// Types de la sorte de barre `genre`.
    pub fn types_section(&self, genre: GenreBarre) -> &[TypeSection] {
        match genre { GenreBarre::Poteau => &self.types_poteaux, GenreBarre::Poutre => &self.types_poutres }
    }

    /// Type de section d'un poteau ou d'une poutre.
    pub fn type_barre(&self, b: &Barre) -> Option<&TypeSection> {
        self.types_section(b.genre).iter().find(|t| t.id == b.type_barre)
    }

    /// Ligne tracée d'une poutre (poignées) : début, fin (mm, plan) et altitude absolue
    /// du début.
    pub fn ligne_poutre(&self, id: &str) -> Option<([f64; 2], [f64; 2], f64)> {
        let b = self.barres.iter().find(|b| b.id == id && b.genre == GenreBarre::Poutre)?;
        let z = self.niveau(&b.niveau)?.altitude + b.debut[2];
        Some(([b.debut[0], b.debut[1]], [b.fin[0], b.fin[1]], z))
    }
}

impl Barre {
    /// Poutre dont une extrémité (`fin` : la fin, sinon le début) est déplacée en plan
    /// au point `p` ; l'autre reste fixe, la hauteur de chaque extrémité est gardée.
    pub fn avec_extremite(&self, fin: bool, p: [f64; 2]) -> Result<Barre, String> {
        if !p.iter().all(|x| x.is_finite()) {
            return Err("Coordonnées non finies.".into());
        }
        let mut b = self.clone();
        let cible = if fin { &mut b.fin } else { &mut b.debut };
        cible[0] = p[0];
        cible[1] = p[1];
        if (b.fin[0] - b.debut[0]).hypot(b.fin[1] - b.debut[1]) < 1.0 {
            return Err("La poutre doit mesurer au moins 1 mm.".into());
        }
        Ok(b)
    }
}

/// Dimensions (largeur, hauteur) et contour de la section d'un poteau ou d'une poutre
/// (mm ; poutre : x vers la gauche du tracé, y vers le haut ; poteau : repère du plan
/// avant rotation ; encombrement centré sur l'origine).
pub fn section(p: &Projet, b: &Barre) -> Result<(f64, f64, Vec<[f64; 2]>), String> {
    let t = p.type_barre(b).ok_or_else(|| format!("{} : type de section absent.", b.nom))?;
    t.contour(p)
}

impl TypeSection {
    /// Dimensions et contour de la section (voir `section`).
    pub fn contour(&self, p: &Projet) -> Result<(f64, f64, Vec<[f64; 2]>), String> {
    let (l, h) = (self.largeur, self.hauteur);
    if !(l.is_finite() && h.is_finite() && l > 0.0 && h > 0.0) {
        return Err(format!("{} : dimensions de section non valides.", self.nom));
    }
    let rectangle = || vec![[-l / 2.0, -h / 2.0], [l / 2.0, -h / 2.0], [l / 2.0, h / 2.0], [-l / 2.0, h / 2.0]];
    let contour = match self.profil.as_ref() {
        None => rectangle(),
        Some(id) => {
            let points = p.profils.iter().find(|x| &x.id == id).ok_or_else(|| format!("{} : profil absent.", self.nom))?.points()?;
            let (mn, mx) = points.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(a, b), q| ([a[0].min(q[0]), a[1].min(q[1])], [b[0].max(q[0]), b[1].max(q[1])]));
            let (dl, dh) = (mx[0] - mn[0], mx[1] - mn[1]);
            if !(dl > 1e-9 && dh > 1e-9) {
                return Err(format!("{} : profil sans surface.", self.nom));
            }
            points.iter().map(|q| [(q[0] - mn[0]) / dl * l - l / 2.0, (q[1] - mn[1]) / dh * h - h / 2.0]).collect()
        }
    };
    Ok((l, h, contour))
    }
}

/// Ligne de la face gauche, de l'axe et de la face droite d'une poutre posée sur le
/// segment a → b : milieu de la section en plan (mm), compte tenu de la justification.
pub fn axe_reel(a: DVec2, b: DVec2, largeur: f64, justification: Justification) -> Option<(DVec2, DVec2)> {
    let n = (b - a).try_normalize()?.perp();
    let d = n * justification.decalage(largeur);
    Some((a + d, b + d))
}

/// Solide d'une poutre (mm, repère du projet) : section extrudée le long de son axe,
/// justifiée en plan et calée sur son arase. Poutre inclinée (`debut[2]` ≠ `fin[2]`) :
/// section perpendiculaire à l'axe 3D (largeur horizontale, hauteur dans le plan
/// vertical de la poutre), arase mesurée perpendiculairement à l'axe depuis la ligne
/// des cotes de départ et d'arrivée ; about libre perpendiculaire à l'axe. About
/// raccordé : chaque sommet glisse le long de l'axe jusqu'au plan vertical de coupe,
/// commun aux deux poutres (`raccord::about`).
pub fn solide(p: &Projet, b: &Barre) -> Result<Vec<[DVec3; 3]>, String> {
    debug_assert_eq!(b.genre, GenreBarre::Poutre);
    let z = p.niveau(&b.niveau).ok_or("Niveau de la structure absent.")?.altitude;
    if b.debut.iter().chain(&b.fin).any(|v| !v.is_finite()) {
        return Err("Dimensions de structure non valides.".into());
    }
    let (a, f) = (DVec2::new(b.debut[0], b.debut[1]), DVec2::new(b.fin[0], b.fin[1]));
    let (largeur, h, contour) = section(p, b)?;
    let (a, f) = axe_reel(a, f, largeur, b.pose.justification).ok_or("La poutre doit avoir une longueur en plan positive.")?;
    let dir = (f - a).normalize();
    let (a3, f3) = (a.extend(z + b.debut[2]), f.extend(z + b.fin[2]));
    let longueur = a3.distance(f3);
    // repère de la section : x vers la gauche du tracé (horizontal), z le long de l'axe,
    // y perpendiculaire à l'axe, vers le haut (Z pour une poutre horizontale)
    let uz = (f3 - a3).normalize();
    let ux = dir.perp().extend(0.0);
    let uy = uz.cross(ux);
    let origine = a3 + uy * (b.pose.arase.bas(h) + h / 2.0);
    let mut contour = contour;
    // prisme extrudé selon +z local : contour dans le sens direct vu depuis +z
    let aire: f64 = (0..contour.len()).map(|i| { let (p, q) = (contour[i], contour[(i + 1) % contour.len()]); p[0] * q[1] - q[0] * p[1] }).sum();
    if aire < 0.0 { contour.reverse(); }
    let debut = raccord::about(p, b, false, largeur, h);
    let fin = raccord::about(p, b, true, largeur, h);
    let avance_plan = uz.truncate();
    Ok(crate::volumes::solides::prisme(&contour, 0.0, longueur).into_iter()
        .map(|t| t.map(|q| {
            let v = origine + ux * q.x + uy * q.y + uz * q.z;
            match if q.z == 0.0 { debut } else { fin } {
                // glissement le long de l'axe jusqu'au plan vertical de coupe
                Some((point, normale)) => v - uz * ((v.truncate() - point).dot(normale) / avance_plan.dot(normale)),
                None => v,
            }
        }))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometrie::volume;

    fn projet() -> Projet {
        let mut p = Projet::depuis_gabarit("Poutres", &crate::gabarit::Gabarit::defaut());
        p.types_poutres.push(TypeSection { id: "t".into(), nom: "Poutre BA 20×50".into(), profil: None, largeur: 200.0, hauteur: 500.0, materiau: Some("Béton armé".into()) });
        p.types_poutres.push(TypeSection { id: "t100".into(), nom: "Poutre 10×10".into(), profil: None, largeur: 100.0, hauteur: 100.0, materiau: None });
        p.types_poutres.push(TypeSection { id: "t200".into(), nom: "Poutre 20×10".into(), profil: None, largeur: 200.0, hauteur: 100.0, materiau: None });
        p
    }

    fn poutre(p: &Projet, type_barre: &str, pose: PosePoutre, z: f64) -> Barre {
        Barre { id: "b".into(), nom: "P1".into(), genre: GenreBarre::Poutre, niveau: p.niveaux[0].id.clone(), debut: [0.0, 0.0, z], fin: [4000.0, 0.0, z], type_barre: type_barre.into(), rotation: 0.0, pose, sommet: None, origine: None }
    }

    /// Poignées : allonger, pivoter autour de l'autre extrémité, hauteurs gardées.
    #[test]
    fn poignees_extremites() {
        let p = projet();
        let mut b = poutre(&p, "t100", PosePoutre::default(), 2800.0);
        b.fin[2] = 2900.0;
        let l = b.avec_extremite(true, [6000.0, 0.0]).unwrap();
        assert_eq!((l.debut, l.fin), ([0.0, 0.0, 2800.0], [6000.0, 0.0, 2900.0]));
        let r = b.avec_extremite(false, [4000.0, 3000.0]).unwrap();
        assert_eq!((r.debut, r.fin), ([4000.0, 3000.0, 2800.0], [4000.0, 0.0, 2900.0]));
        assert!(b.avec_extremite(true, [0.2, 0.0]).is_err());
        assert!(b.avec_extremite(true, [f64::NAN, 0.0]).is_err());
        let mut q = p.clone();
        q.barres.push(b);
        let n = q.niveau(&q.niveaux[0].id).unwrap().altitude;
        assert_eq!(q.ligne_poutre("b"), Some(([0.0, 0.0], [4000.0, 0.0], n + 2800.0)));
    }

    fn etendue(t: &[[DVec3; 3]]) -> (DVec3, DVec3) {
        t.iter().flatten().fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(a, b), q| (a.min(*q), b.max(*q)))
    }

    /// N° 10, 7, 8 : la section vient du type ; justification gauche / droite décalent
    /// la poutre d'une demi-largeur de part et d'autre de la ligne ; l'arase supérieure
    /// met le dessus à la cote, l'inférieure le dessous.
    #[test]
    fn type_justification_et_arase() {
        let p = projet();
        let pose = |justification, arase| PosePoutre { justification, arase };
        let b = poutre(&p, "t", pose(Justification::Axe, Arase::Axe), 2500.0);
        let t = solide(&p, &b).unwrap();
        assert!((volume(&t) - 4000.0 * 200.0 * 500.0).abs() < 1.0);
        let (mn, mx) = etendue(&t);
        assert!((mn.y + 100.0).abs() < 1e-6 && (mx.y - 100.0).abs() < 1e-6);
        assert!((mn.z - 2250.0).abs() < 1e-6 && (mx.z - 2750.0).abs() < 1e-6);
        // tracé vers +x : la gauche est +y
        let (mn, mx) = etendue(&solide(&p, &poutre(&p, "t", pose(Justification::Gauche, Arase::Superieure), 2500.0)).unwrap());
        assert!((mn.y + 200.0).abs() < 1e-6 && mx.y.abs() < 1e-6, "gauche : la poutre est à droite de la ligne");
        assert!((mx.z - 2500.0).abs() < 1e-6 && (mn.z - 2000.0).abs() < 1e-6);
        let (mn, mx) = etendue(&solide(&p, &poutre(&p, "t", pose(Justification::Droite, Arase::Inferieure), 2500.0)).unwrap());
        assert!(mn.y.abs() < 1e-6 && (mx.y - 200.0).abs() < 1e-6);
        assert!((mn.z - 2500.0).abs() < 1e-6 && (mx.z - 3000.0).abs() < 1e-6);
    }

    #[test]
    fn raccord_en_angle_et_en_t_sur_les_solides() {
        let mut p = projet();
        let a = poutre(&p, "t100", PosePoutre::default(), 2500.);
        let mut b = a.clone();
        b.id = "seconde".into();
        b.type_barre = "t200".into();
        b.debut = a.fin;
        b.fin = [4000., 3000., 2500.];
        p.barres = vec![a.clone(), b.clone()];
        for inverse in [false, true] {
            if inverse { std::mem::swap(&mut b.debut, &mut b.fin); p.barres[1] = b.clone(); }
            for barre in [&a, &b] {
                let tris = solide(&p, barre).unwrap();
                for x in [[3900., 50.], [4100., -50.]] {
                    for z in [2450., 2550.] {
                        assert!(tris.iter().flatten().any(|v| v.distance(DVec3::new(x[0], x[1], z)) < 1e-6));
                    }
                }
            }
        }
        b.debut = [2000., 0., 2500.];
        b.fin = [2000., 3000., 2500.];
        p.barres[1] = b.clone();
        assert_eq!(etendue(&solide(&p, &b).unwrap()).0.y, 50.);
        b.debut[2] += 1000.;
        b.fin[2] += 1000.;
        assert_eq!(etendue(&solide(&p, &b).unwrap()).0.y, 0.);
    }

    /// Poutre inclinée : section perpendiculaire à l'axe ; volume = section × longueur
    /// de l'axe ; arêtes parallèles à l'axe, abouts perpendiculaires ; horizontale : le
    /// solide d'avant.
    #[test]
    fn poutre_inclinee_section_perpendiculaire() {
        let p = projet();
        let mut b = poutre(&p, "t", PosePoutre::default(), 2500.0);
        b.fin[2] = 5500.0;
        let t = solide(&p, &b).unwrap();
        // axe de 4000 × 3000 : longueur 5000, pente 3/4
        assert!((volume(&t) - 5000.0 * 200.0 * 500.0).abs() < 1.0);
        // arase à l'axe : face supérieure à 250 mm perpendiculairement à l'axe
        let n = DVec3::new(-0.6, 0.0, 0.8);
        for (x, z) in [(0.0, 2500.0), (4000.0, 5500.0)] {
            let dessus = DVec3::new(x, 100.0, z) + n * 250.0;
            assert!(t.iter().flatten().any(|v| v.distance(dessus) < 1e-6), "{dessus}");
        }
        // section : toutes les arêtes d'about sont perpendiculaires à l'axe
        let axe = DVec3::new(0.8, 0.0, 0.6);
        let debut: Vec<_> = t.iter().flatten().filter(|v| (*v - DVec3::new(0.0, 0.0, 2500.0)).dot(axe).abs() < 1e-6).collect();
        assert!(debut.len() >= 4, "about de départ perpendiculaire à l'axe");
        // horizontale : inchangée
        let h = solide(&p, &poutre(&p, "t", PosePoutre::default(), 2500.0)).unwrap();
        let (mn, mx) = etendue(&h);
        assert!((mn.z - 2250.0).abs() < 1e-6 && (mx.z - 2750.0).abs() < 1e-6);
    }

    /// Onglet entre une poutre horizontale et une poutre inclinée : les deux abouts
    /// s'arrêtent sur le même plan vertical (bissectrice en plan), sans recouvrement ;
    /// l'about libre de l'inclinée reste perpendiculaire à son axe.
    #[test]
    fn onglet_d_une_poutre_inclinee_sur_un_plan_commun() {
        let mut p = projet();
        let a = poutre(&p, "t", PosePoutre::default(), 2500.0);
        let mut b = a.clone();
        b.id = "inclinee".into();
        b.debut = a.fin;
        b.fin = [4000.0, 3000.0, 4750.0];
        p.barres = vec![a.clone(), b.clone()];
        let (ta, tb) = (solide(&p, &a).unwrap(), solide(&p, &b).unwrap());
        // plan d'onglet : x + y = 4000 (de l'angle intérieur (3900, 100) à l'extérieur (4100, −100))
        let sur_plan = |v: &DVec3| (v.x + v.y - 4000.0).abs() < 1e-6;
        let angle_a: Vec<_> = ta.iter().flatten().filter(|v| v.x > 3500.0).collect();
        let angle_b: Vec<_> = tb.iter().flatten().filter(|v| v.y < 500.0).collect();
        assert!(!angle_a.is_empty() && angle_a.iter().all(|v| sur_plan(v)), "{angle_a:?}");
        assert!(!angle_b.is_empty() && angle_b.iter().all(|v| sur_plan(v)), "{angle_b:?}");
        // aucun sommet d'une poutre de l'autre côté du plan
        assert!(ta.iter().flatten().all(|v| v.x + v.y <= 4000.0 + 1e-6));
        assert!(tb.iter().flatten().all(|v| v.x + v.y >= 4000.0 - 1e-6));
        // about libre de l'inclinée : perpendiculaire à l'axe (0, 0.8, 0.6)
        let axe = DVec3::new(0.0, 0.8, 0.6);
        let bout = DVec3::new(4000.0, 3000.0, 4750.0);
        assert!(tb.iter().flatten().filter(|v| v.y > 2500.0).all(|v| (*v - bout).dot(axe).abs() < 1e-6));
    }

    /// Profil de famille : contour mis à l'encombrement du type ; volume positif.
    #[test]
    fn profil_de_famille_a_l_echelle_du_type() {
        let mut p = projet();
        let profil = p.profils.first().cloned().or_else(|| crate::gabarit::Gabarit::defaut().profils.first().cloned()).unwrap();
        if p.profils.is_empty() { p.profils.push(profil.clone()); }
        p.types_poutres.push(TypeSection { id: "pf".into(), nom: "Profil".into(), profil: Some(profil.id.clone()), largeur: 150.0, hauteur: 300.0, materiau: None });
        let b = poutre(&p, "pf", PosePoutre::default(), 2500.0);
        let t = solide(&p, &b).unwrap();
        let (mn, mx) = etendue(&t);
        assert!(((mx.y - mn.y) - 150.0).abs() < 1e-6 && ((mx.z - mn.z) - 300.0).abs() < 1e-6);
        assert!(volume(&t) > 0.0);
    }

    /// Le JSON d'une poutre sans pose particulière ne change pas ; la pose s'écrit à plat.
    #[test]
    fn pose_a_plat_dans_le_json() {
        let p = projet();
        let b = poutre(&p, "t", PosePoutre::default(), 0.0);
        let j = serde_json::to_value(&b).unwrap();
        assert!(j.get("justification").is_none() && j["type_barre"] == "t");
        let b = poutre(&p, "t", PosePoutre { justification: Justification::Gauche, arase: Arase::Superieure }, 0.0);
        let j = serde_json::to_value(&b).unwrap();
        assert_eq!(j["justification"], "gauche");
        assert_eq!(j["arase"], "superieure");
        let relu: Barre = serde_json::from_value(j).unwrap();
        assert_eq!(relu.pose, b.pose);
    }

    /// Gabarit : types de poteaux et de poutres, dont des profils, valides et utilisables.
    #[test]
    fn types_du_gabarit() {
        let mut p = Projet::depuis_gabarit("Structure", &crate::gabarit::Gabarit::defaut());
        assert!(p.types_poteaux.len() >= 2 && p.types_poutres.len() >= 2);
        assert!(p.types_poteaux.iter().chain(&p.types_poutres).any(|t| t.profil.is_some()));
        p.verifier().unwrap();
        for (k, t) in p.types_poteaux.clone().iter().enumerate() {
            let b = Barre { id: format!("poteau{k}"), nom: "P".into(), genre: GenreBarre::Poteau, niveau: p.niveaux[0].id.clone(), debut: [k as f64 * 1000.0, 0.0, 0.0], fin: [k as f64 * 1000.0, 0.0, 3000.0], type_barre: t.id.clone(), rotation: 30.0, pose: PosePoutre::default(), sommet: None, origine: None };
            let (mn, mx) = etendue(&crate::volumes::solides::barre(&p, &b).unwrap());
            assert!((mx.z - mn.z - 3000.0).abs() < 1e-6 && volume(&crate::volumes::solides::barre(&p, &b).unwrap()) > 0.0, "{}", t.nom);
            p.barres.push(b);
        }
        for (k, t) in p.types_poutres.clone().iter().enumerate() {
            let b = poutre(&p, &t.id, PosePoutre::default(), 2800.0 + k as f64 * 1000.0);
            assert!(volume(&solide(&p, &b).unwrap()) > 0.0, "{}", t.nom);
        }
        p.verifier().unwrap();
        // type absent : refusé
        p.barres[0].type_barre = "absent".into();
        assert!(p.verifier().is_err());
    }
}
