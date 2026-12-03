//! Accrochage et navigation communs aux vues du projet et à l'éditeur de familles :
//! choix du point accroché parmi des candidats (extrémité prioritaire), contraintes
//! depuis un point de départ (Maj : orthogonal, angles ronds de 15°), repères dessinés
//! et sensibilité de la molette.
use crate::{Application, HashSet, OngletRuban};
use eframe::egui;

/// Accrochage d'un point tracé.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum AccrocheMur {
    Grille,
    Extremite,
    Milieu,
    /// Croisement de deux lignes (plans de référence d'une famille).
    Intersection,
    Orthogonal,
    /// Angle rond depuis le départ (degrés).
    Angle(f64),
    /// Angle d'un mur (contour raccordé).
    Coin,
    /// Point le plus proche sur une arête (face, axe, file).
    Proche,
}

/// Rayon d'accrochage à l'écran (px).
pub(crate) const RAYON: f32 = 10.0;

/// Zoom à la molette : facteur appliqué à l'échelle de la vue (> 1 : on s'approche).
pub(crate) fn facteur_molette(defilement: f32) -> f64 {
    (defilement as f64 * 0.0018).exp()
}

/// Candidat le plus proche de `q` à moins de [`RAYON`] ; à distance égale,
/// l'extrémité et l'intersection l'emportent sur le milieu et l'angle.
pub(crate) fn meilleur(q: egui::Pos2, candidats: impl IntoIterator<Item = ([f64; 2], egui::Pos2, AccrocheMur)>) -> Option<([f64; 2], AccrocheMur)> {
    let mut choix = None;
    let mut distance = RAYON;
    for (point, ecran, genre) in candidats {
        let d = q.distance(ecran) + if matches!(genre, AccrocheMur::Extremite | AccrocheMur::Intersection) { 0.0 } else { 0.5 };
        if d < distance {
            distance = d;
            choix = Some((point, if matches!(genre, AccrocheMur::Angle(_)) { AccrocheMur::Coin } else { genre }));
        }
    }
    choix
}

/// Point contraint depuis le départ `a` dans des axes tournés de `theta` : Maj,
/// l'axe dominant ; sinon un angle rond (15°) à moins de 3°. Longueur arrondie à `pas`.
pub(crate) fn contraindre(a: [f64; 2], point: [f64; 2], theta: f64, orthogonal: bool, pas: f64) -> Option<([f64; 2], AccrocheMur)> {
    let (dx, dy) = (point[0] - a[0], point[1] - a[1]);
    let (u, v) = ([theta.cos(), theta.sin()], [-theta.sin(), theta.cos()]);
    let arrondi = |l: f64| (l / pas).round() * pas;
    if orthogonal {
        let (du, dv) = (dx * u[0] + dy * u[1], dx * v[0] + dy * v[1]);
        let (axe, l) = if du.abs() >= dv.abs() { (u, du) } else { (v, dv) };
        let l = arrondi(l);
        return Some(([a[0] + axe[0] * l, a[1] + axe[1] * l], AccrocheMur::Orthogonal));
    }
    let longueur = dx.hypot(dy);
    if longueur > 1.0 {
        let angle = (dy.atan2(dx) - theta).to_degrees();
        let rond = (angle / 15.0).round() * 15.0;
        if (angle - rond).abs() < 3.0 {
            let l = arrondi(longueur);
            let r = rond.to_radians() + theta;
            return Some(([a[0] + l * r.cos(), a[1] + l * r.sin()], AccrocheMur::Angle(rond)));
        }
    }
    None
}

/// Point libre depuis le départ `a` : direction gardée, longueur arrondie à `pas`, pour
/// que la cote du segment tracé tombe ronde même si le départ ne l'est pas.
pub(crate) fn longueur_ronde(a: [f64; 2], point: [f64; 2], pas: f64) -> [f64; 2] {
    let (dx, dy) = (point[0] - a[0], point[1] - a[1]);
    let l = dx.hypot(dy);
    if l < 1e-9 {
        return a;
    }
    let k = (l / pas).round() * pas / l;
    [a[0] + dx * k, a[1] + dy * k]
}

/// Repère d'accrochage des points de murs et d'éléments : marqueur commun
/// ([`crate::saisie::moteur_accrochage::peindre_marqueur`]) ; angle d'un mur en losange,
/// angle rond et grille en petit cercle.
pub(crate) fn marqueur(painter: &egui::Painter, q: egui::Pos2, acc: AccrocheMur) {
    use moteur2d::dao::Accroche;
    use crate::saisie::moteur_accrochage::{peindre_marqueur, COULEUR_MARQUEUR};
    let commun = match acc {
        AccrocheMur::Extremite => Accroche::Extremite,
        AccrocheMur::Milieu => Accroche::Milieu,
        AccrocheMur::Intersection => Accroche::Intersection,
        AccrocheMur::Coin => Accroche::Quadrant,
        AccrocheMur::Proche => Accroche::Proche,
        AccrocheMur::Grille | AccrocheMur::Orthogonal | AccrocheMur::Angle(_) => {
            painter.circle_stroke(q, 4.0, egui::Stroke::new(1.5, COULEUR_MARQUEUR));
            return;
        }
    };
    peindre_marqueur(painter, q, commun);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extremite_prioritaire_et_contraintes() {
        let q = egui::pos2(100.0, 100.0);
        let c = [([0.0, 0.0], egui::pos2(103.0, 100.0), AccrocheMur::Milieu), ([1.0, 0.0], egui::pos2(103.2, 100.0), AccrocheMur::Extremite), ([2.0, 0.0], egui::pos2(200.0, 100.0), AccrocheMur::Extremite)];
        assert_eq!(meilleur(q, c), Some(([1.0, 0.0], AccrocheMur::Extremite)));
        assert_eq!(meilleur(q, [([0.0, 0.0], egui::pos2(150.0, 100.0), AccrocheMur::Extremite)]), None);
        assert_eq!(contraindre([0.0, 0.0], [1004.0, 230.0], 0.0, true, 10.0), Some(([1000.0, 0.0], AccrocheMur::Orthogonal)));
        let (p, a) = contraindre([0.0, 0.0], [1000.0, 1010.0], 0.0, false, 10.0).unwrap();
        assert_eq!(a, AccrocheMur::Angle(45.0));
        assert!((p[0] - p[1]).abs() < 1e-9);
        // point libre : longueur ronde depuis un départ quelconque
        let q = longueur_ronde([3.7, 12.2], [1203.0, 912.0], 10.0);
        assert!(((q[0] - 3.7).hypot(q[1] - 12.2) - 1500.0).abs() < 1e-9);
    }
}

impl Application {
    /// Point de tracé sous le curseur sur le plan horizontal `altitude` (mm), et son
    /// accrochage aux points et segments du dessin de la vue, à dix pixels près ; puis
    /// depuis `depart` : Maj (axes du plan) ou angle rond ; sinon grille de 10 mm.
    pub(crate) fn point_tracage(&mut self, q: egui::Pos2, rect: egui::Rect, orthogonal: bool, depart: Option<[f64; 2]>, altitude: f64) -> Option<([f64; 2], AccrocheMur)> {
        if self.vue_en_plan() { self.preparer_segments_accrochage(); }
        let (projet, _) = self.natif.as_ref()?;
        let scene = self.scene.as_ref()?;
        let p = self.point_plan_horizontal(rect, q, altitude)?;
        let point = [(p.x / 10.0).round() * 10.0, (p.y / 10.0).round() * 10.0];
        let accroche = AccrocheMur::Grille;
        let vp = self.camera.view_proj(rect.width() / rect.height().max(1.0));
        // origine du projet : toujours accrochable
        let mut candidats: Vec<([f64; 2], AccrocheMur)> = vec![([0.0, 0.0], AccrocheMur::Extremite)];
        let mut aretes: Vec<[[f64; 2]; 2]> = Vec::new();
        let jonctions = modele::murs::jonctions::coupes(projet);
        // Destination d'un déplacement ou d'une copie : la sélection (et toutes les couches
        // d'un mur composé) reste à sa place d'origine pendant le choix, elle n'attire pas le point.
        let en_deplacement = depart.is_some()
            && self.onglet_ruban == OngletRuban::Modifier
            && matches!(self.ruban_edition.outil(), Some(crate::zones::ruban::Outil::Deplacer | crate::zones::ruban::Outil::Copier));
        let mut deplaces: std::collections::HashSet<String> = std::collections::HashSet::new();
        if en_deplacement {
            for id in self.selection_bim() {
                if projet.assemblage(&id).is_some() { deplaces.extend(projet.couches_assemblage(&id).into_iter().map(|m| m.id.clone())); }
                deplaces.insert(id);
            }
        }
        // vue de dessin : ses traits (et le cadre d'un motif), pas le modèle
        let dessin = self.vue_de_dessin();
        if dessin {
            let (c, a) = self.accroches_vue_dessin(&deplaces);
            candidats.extend(c);
            aretes.extend(a);
        }
        for m in projet.murs.iter().filter(|_| !dessin) {
            if deplaces.contains(&m.id) { continue; }
            // murs qui traversent ce plan (base au niveau, ou plus bas et plus haut)
            if projet.bas_haut(m).is_none_or(|(b, h)| altitude < b - 0.1 || altitude > h + 0.1) { continue; }
            let (modele::Axe::Droit { debut, fin } | modele::Axe::Arc { debut, fin, .. }) = m.axe;
            if projet.bas_haut(m).is_some_and(|(b, _)| (b - altitude).abs() <= 0.1) {
                candidats.push((debut, AccrocheMur::Extremite));
                candidats.push((fin, AccrocheMur::Extremite));
                candidats.push(([(debut[0] + fin[0]) * 0.5, (debut[1] + fin[1]) * 0.5], AccrocheMur::Milieu));
            }
            if let Some(c) = modele::murs::jonctions::contour(projet, m, &jonctions) {
                // milieu des faces et des abouts, arêtes pour l'accrochage « sur l'arête »
                for i in 0..4 {
                    let (a, b) = (c[i], c[(i + 1) % 4]);
                    candidats.push(([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5], AccrocheMur::Milieu));
                    aretes.push([a, b]);
                }
                candidats.extend(c.into_iter().map(|p| (p, AccrocheMur::Angle(f64::NAN))));
            }
        }
        for d in projet.dalles.iter().filter(|d| !dessin && !deplaces.contains(&d.id)) {
            candidats.extend(d.contours.iter().flatten().map(|&p| (p, AccrocheMur::Extremite)));
            for c in &d.contours {
                for i in 0..c.len() {
                    let (a, b) = (c[i], c[(i + 1) % c.len()]);
                    candidats.push(([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5], AccrocheMur::Milieu));
                    aretes.push([a, b]);
                }
            }
        }
        // poteaux et poutres : axe, extrémités, milieu, angles de la section en plan
        for b in projet.barres.iter().filter(|b| !dessin && !deplaces.contains(&b.id)) {
            let (a, f) = ([b.debut[0], b.debut[1]], [b.fin[0], b.fin[1]]);
            candidats.push((a, AccrocheMur::Extremite));
            if (a[0] - f[0]).hypot(a[1] - f[1]) > 1.0 {
                candidats.push((f, AccrocheMur::Extremite));
                candidats.push(([(a[0] + f[0]) * 0.5, (a[1] + f[1]) * 0.5], AccrocheMur::Milieu));
                for e in projet.aretes_plan(&b.id) {
                    candidats.push((e[0], AccrocheMur::Angle(f64::NAN)));
                    aretes.push(e);
                }
            }
        }
        // quadrillage : extrémités, croisements des files, et les files elles-mêmes
        for (i, g) in projet.quadrillages.iter().enumerate().filter(|_| !dessin) {
            candidats.push((g.debut, AccrocheMur::Extremite));
            candidats.push((g.fin, AccrocheMur::Extremite));
            aretes.push([g.debut, g.fin]);
            for h in &projet.quadrillages[i + 1..] {
                let (a, u) = (glam::DVec2::from_array(g.debut), glam::DVec2::from_array(g.fin) - glam::DVec2::from_array(g.debut));
                let (c, v) = (glam::DVec2::from_array(h.debut), glam::DVec2::from_array(h.fin) - glam::DVec2::from_array(h.debut));
                let den = u.perp_dot(v);
                if den.abs() > 1e-9 {
                    candidats.push(((a + u * ((c - a).perp_dot(v) / den)).to_array(), AccrocheMur::Intersection));
                }
            }
        }
        if self.vue_en_plan() && !dessin {
            let mut exclus = if deplaces.is_empty() { HashSet::new() } else {
                crate::saisie::segments_vue::ids_exclus(projet, |id| deplaces.contains(id))
            };
            // Les contours natifs sont déjà parcourus, contrairement aux murs d'un lien IFC.
            exclus.extend(projet.murs.iter().map(|m| modele::identifiants::id_natif("mur", &m.id)));
            for segment in self.dessin2d.segments_vue.iter().flatten() {
                if segment.element.is_some_and(|id| {
                    exclus.contains(&id) || scene.model.parent.get(&id).is_some_and(|parent| exclus.contains(parent))
                }) { continue; }
                let [a, b] = segment.points.map(|p| ((p + scene.origin) * 1000.0).truncate());
                if a.distance_squared(b) < 1e-9 { continue; }
                candidats.extend([
                    (a.to_array(), AccrocheMur::Extremite),
                    (b.to_array(), AccrocheMur::Extremite),
                    (((a + b) * 0.5).to_array(), AccrocheMur::Milieu),
                ]);
                aretes.push([a.to_array(), b.to_array()]);
            }
        }
        let ecran = |v: [f64; 2]| {
            let p = (glam::DVec3::new(v[0], v[1], altitude) * 0.001 - scene.origin).as_vec3();
            let clip = vp * p.extend(1.0);
            if clip.w <= 0.0 { return None; }
            let n = clip.truncate() / clip.w;
            Some(egui::pos2(rect.left() + (n.x + 1.0) * 0.5 * rect.width(), rect.top() + (1.0 - n.y) * 0.5 * rect.height()))
        };
        let ecrans = candidats.into_iter().filter_map(|(v, genre)| Some((v, ecran(v)?, genre)));
        if let Some(c) = crate::saisie::accrochage::meilleur(q, ecrans) { return Some(c); }
        // sur l'arête : le point glisse le long de la face, de l'axe ou de la file visée
        let sur_arete = |cible: [f64; 2]| -> Option<[f64; 2]> {
            let c = glam::DVec2::from_array(cible);
            aretes.iter().filter_map(|e| {
                let (a, b) = (glam::DVec2::from_array(e[0]), glam::DVec2::from_array(e[1]));
                let l2 = (b - a).length_squared();
                if l2 < 1e-9 { return None; }
                let proche = (a + (b - a) * ((c - a).dot(b - a) / l2).clamp(0.0, 1.0)).to_array();
                let d = ecran(proche)?.distance(q);
                (d <= crate::saisie::accrochage::RAYON * 0.8).then_some((d, proche))
            }).min_by(|x, y| x.0.total_cmp(&y.0)).map(|(_, p)| p)
        };
        let Some(a) = depart else {
            return Some(sur_arete([p.x, p.y]).map_or((point, accroche), |p| (p, AccrocheMur::Proche)));
        };
        // Maj : l'axe imposé l'emporte sur les arêtes
        if orthogonal && let Some(c) = crate::saisie::accrochage::contraindre(a, point, self.angle_axes_plan(), true, 10.0) { return Some(c); }
        if let Some(p) = sur_arete([p.x, p.y]) { return Some((p, AccrocheMur::Proche)); }
        // axes du plan tourné (repère du plan) : Maj et angles ronds suivent l'écran
        if let Some(c) = crate::saisie::accrochage::contraindre(a, point, self.angle_axes_plan(), orthogonal, 10.0) { return Some(c); }
        // direction libre : la longueur depuis le départ tombe au centimètre
        Some((crate::saisie::accrochage::longueur_ronde(a, [p.x, p.y], 10.0), accroche))
    }
}
