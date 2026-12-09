//! Ajuster/prolonger graphique : une arête limite (n'importe quelle arête d'un mur ou
//! d'une poutre), puis les extrémités visées. La ligne prolongée est la ligne de
//! justification du mur (l'axe d'une poutre) : les raccords se font sur les faces.
use commandes::Execution;
use crate::*;
use commandes::Commande;
use modele::Projet;

/// Clé de l'aperçu calculé : révision, référence, élément, extrémité, prolonger seulement,
/// extrémité de la référence (angle), ligne limite arrondie.
type CleApercu = (u64, String, String, bool, bool, Option<bool>, Option<[[u64; 2]; 2]>, Option<u64>);

#[derive(Default)]
pub(crate) struct EtatAjustement {
    pub reference: Option<String>,
    pub rayon_conge: Option<f64>,
    /// Arête limite choisie (plan, mm).
    ligne: Option<[[f64; 2]; 2]>,
    fin_reference: bool,
    /// Angle : abscisse (0 début, 1 fin) du clic sur la ligne de la référence.
    t_reference: f64,
    survol: Option<(String, bool)>,
    /// Arête sous le curseur avant le choix de la limite.
    survol_arete: Option<(String, [[f64; 2]; 2])>,
    cache: Option<CleApercu>,
    apercu: Option<Result<Apercu, String>>,
}
struct Apercu {
    arc: Option<modele::Axe>,
    id: String,
    fin: bool,
    a: [f64; 2],
    b: [f64; 2],
    ancien: [f64; 2],
    point: [f64; 2],
    z: f64,
    contours: Vec<Vec<[f64; 2]>>,
    angle: Option<(bool, [f64; 2], [f64; 2], f64)>,
}

impl EtatAjustement {
    fn reinitialiser(&mut self) {
        *self = Self { rayon_conge: self.rayon_conge, ..Self::default() };
    }
}

fn cle_ligne(l: Option<[[f64; 2]; 2]>) -> Option<[[u64; 2]; 2]> {
    l.map(|l| l.map(|p| p.map(f64::to_bits)))
}

#[allow(clippy::too_many_arguments)] // aperçu : état complet de l'outil en entrée
fn preparer(
    p: &Projet,
    id: &str,
    reference: &str,
    ligne: Option<[[f64; 2]; 2]>,
    fin: bool,
    prolonger: bool,
    angle: Option<bool>,
    rayon: Option<f64>,
) -> Result<Apercu, String> {
    let (a, b) = p
        .ligne_ajustable(id)
        .ok_or("Choisissez un mur droit, un assemblage droit ou une poutre.")?;
    let z = p.altitude_ajustable(id).unwrap_or(0.0);
    let ancien = if fin { b } else { a };
    let fixe = if fin { a } else { b };
    let limite = match (angle, ligne) {
        (Some(_), _) | (None, None) => p.ligne_ajustable(reference).map(|(a, b)| [a, b]).ok_or("Référence absente")?,
        (None, Some(l)) => l,
    };
    let mut point = if rayon.is_some() { ancien } else { p.cible_justification(id, limite, fin)? };
    let direction = glam::DVec2::from_array(ancien) - glam::DVec2::from_array(fixe);
    if prolonger
        && (glam::DVec2::from_array(point) - glam::DVec2::from_array(ancien)).dot(direction) <= 1e-6
    {
        return Err(
            "Cette limite raccourcit le mur. Choisissez le mode « Ajuster ou prolonger ».".into(),
        );
    }
    // La prévisualisation utilise la même transaction validée que le clic final.
    let commande = commande_ajuster(id, reference, fin, angle, ligne, rayon);
    if prolonger && angle.is_some() {
        let (ra, rb) = p.ligne_ajustable(reference).ok_or("Référence absente")?;
        let (ancien, fixe) = if angle == Some(true) { (rb, ra) } else { (ra, rb) };
        if (glam::DVec2::from_array(point) - glam::DVec2::from_array(ancien))
            .dot(glam::DVec2::from_array(ancien) - glam::DVec2::from_array(fixe)) < -1e-6 {
            return Err("La limite serait raccourcie : choisissez « Ajuster ou prolonger ».".into());
        }
    }
    let (q, ids) = p.executer(commande)?;
    let (a, b) = q.ligne_ajustable(id).ok_or("Ligne ajustée absente")?;
    let arc = if rayon.is_some() {
        point = if fin { b } else { a };
        ids.get(2).and_then(|id| q.trajectoire_justification(id)).map(|(axe, _)| axe)
    } else {
        None
    };
    let coupes = modele::murs::jonctions::coupes(&q);
    let contours = q
        .murs
        .iter()
        .filter(|m| m.id == id || m.assemblage.as_deref() == Some(id) || (angle.is_some() && (m.id == reference || m.assemblage.as_deref() == Some(reference))))
        .filter_map(|m| modele::murs::jonctions::contour(&q, m, &coupes).map(|c| c.to_vec()))
        .chain([id, reference].into_iter().filter(|x| *x == id || angle.is_some()).flat_map(|x| {
            // poutres : rectangle de la section en plan
            let a = q.aretes_plan(x);
            (q.barres.iter().any(|b| b.id == x) && a.len() == 4).then(|| a.iter().map(|e| e[0]).collect::<Vec<_>>())
        }))
        .collect();
    Ok(Apercu {
        arc,
        id: id.into(),
        fin,
        a,
        b,
        ancien,
        point,
        z,
        contours,
        angle: match angle {
            Some(fin) => {
                let (a, b) = q.ligne_ajustable(reference).ok_or("Référence introuvable après l'ajustement.")?;
                Some((fin, a, b, q.altitude_ajustable(reference).unwrap_or(z)))
            }
            None => None,
        },
    })
}

/// Angle : extrémités à déplacer d'après les clics. La partie cliquée de chaque élément
/// est conservée : c'est l'extrémité située de l'autre côté du croisement qui rejoint
/// l'angle (prolongée si elle ne l'atteint pas, coupée si elle le dépasse).
fn fins_angle(p: &Projet, id: &str, t: f64, reference: &str, t_reference: f64, conge: bool) -> Option<(bool, bool)> {
    use glam::DVec2;
    let ligne = |id| {
        if conge {
            let (modele::Axe::Droit { debut, fin }, _, _) = modele::volumes::solides::hote(p, id).ok()? else { return None };
            Some((debut, fin))
        } else {
            p.ligne_ajustable(id)
        }
    };
    let ((a, b), (c, d)) = (ligne(id)?, ligne(reference)?);
    let (a, u, c, v) = (DVec2::from_array(a), DVec2::from_array(b) - DVec2::from_array(a), DVec2::from_array(c), DVec2::from_array(d) - DVec2::from_array(c));
    let den = u.perp_dot(v);
    if den.abs() < 1e-9 { return None; }
    Some((t < (c - a).perp_dot(v) / den, t_reference < (c - a).perp_dot(u) / den))
}

fn commande_ajuster(id: &str, reference: &str, fin: bool, angle: Option<bool>, ligne: Option<[[f64; 2]; 2]>, rayon: Option<f64>) -> Commande {
    match (angle, rayon) {
        (Some(fin_reference), Some(rayon)) => Commande::CongeMurs {
            murs: [reference.into(), id.into()], fins: [fin_reference, fin], rayon,
        },
        (Some(fin_reference), None) => Commande::AjusterAngle { id: id.into(), reference: reference.into(), fin, fin_reference },
        (None, _) => Commande::Ajuster { id: id.into(), reference: reference.into(), fin, ligne },
    }
}

impl Application {
    pub(crate) fn etat_ajustement(&self) -> serde_json::Value {
        let a = self.ajustement.as_ref();
        let apercu = a.and_then(|a| a.apercu.as_ref());
        serde_json::json!({"actif":self.ruban_edition.outil()==Some(crate::zones::ruban::Outil::Ajuster),"angle":self.ruban_edition.prolonger_angle,"rayon_conge":a.and_then(|a|a.rayon_conge),"reference":a.and_then(|a|a.reference.as_ref()),"ligne":a.and_then(|a|a.ligne),"survol":a.and_then(|a|a.survol.as_ref()),
            "apercu":apercu.and_then(|r|r.as_ref().ok()).map(|p|serde_json::json!({"id":p.id,"fin":p.fin,"point":p.point,"arc":p.arc})),
            "erreur":apercu.and_then(|r|r.as_ref().err())})
    }
    pub(crate) fn preparer_outil_ajuster(&mut self) -> bool {
        let actif = self.ruban_edition.outil() == Some(crate::zones::ruban::Outil::Ajuster)
            && self.natif.is_some()
            && self.loading.is_none();
        if actif {
            let etat = self.ajustement.get_or_insert_with(Default::default);
            if etat
                .reference
                .as_ref()
                .is_some_and(|id| self.natif.as_ref().is_some_and(|(p, _)| p.ligne_ajustable(id).is_none() && p.aretes_plan(id).is_empty()))
            {
                etat.reinitialiser();
            }
        } else {
            self.ajustement = None;
        }
        actif
    }

    /// Éléments ajustables visibles : murs (simples ou composés) et poutres.
    fn ajustables_visibles(&self) -> Vec<String> {
        let Some((p, _)) = &self.natif else { return Vec::new() };
        p.murs
            .iter()
            .filter(|m| m.assemblage.is_none())
            .map(|m| (&m.id, "mur"))
            .chain(p.assemblages.iter().map(|a| (&a.id, "assemblage")))
            .chain(p.barres.iter().filter(|b| b.genre == modele::GenreBarre::Poutre).map(|b| (&b.id, "barre")))
            .filter(|(id, genre)| self.objects_under(modele::identifiants::id_natif(genre, id)).iter().any(|i| self.visible.get(*i as usize).copied().unwrap_or(false)))
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Distance à l'écran du point `q` au segment (a, b) du plan à l'altitude `z`.
    fn distance_ecran(&self, rect: egui::Rect, q: egui::Pos2, a: [f64; 2], b: [f64; 2], z: f64) -> Option<f32> {
        let (a, b) = (self.ecran_plan(rect, a, z)?, self.ecran_plan(rect, b, z)?);
        let d = b - a;
        let t = if d.length_sq() > 0.0 { ((q - a).dot(d) / d.length_sq()).clamp(0.0, 1.0) } else { 0.0 };
        Some(q.distance(a + t * d))
    }

    /// Arête la plus proche du curseur, sur n'importe quel mur ou poutre visible.
    fn arete_ajuster_visee(&self, rect: egui::Rect, q: egui::Pos2) -> Option<(String, [[f64; 2]; 2])> {
        let (p, _) = self.natif.as_ref()?;
        if !self.point_dans_cadrage(rect, q) {
            return None;
        }
        self.ajustables_visibles()
            .into_iter()
            .flat_map(|id| {
                let z = p.altitude_ajustable(&id).unwrap_or(0.0);
                p.aretes_plan(&id).into_iter().map(move |e| (id.clone(), e, z))
            })
            .filter_map(|(id, e, z)| {
                let d = self.distance_ecran(rect, q, e[0], e[1], z)?;
                (d <= 12.0).then_some((d, id, e))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id, e)| (id, e))
    }

    /// Abscisse du curseur le long de la ligne ajustable de `id` (0 début, 1 fin).
    fn abscisse_ecran(&self, rect: egui::Rect, q: egui::Pos2, id: &str) -> Option<f64> {
        let p = &self.natif.as_ref()?.0;
        let ((a, b), z) = (p.ligne_ajustable(id)?, p.altitude_ajustable(id)?);
        let (a, b) = (self.ecran_plan(rect, a, z)?, self.ecran_plan(rect, b, z)?);
        let d = b - a;
        (d.length_sq() > 0.0).then(|| ((q - a).dot(d) / d.length_sq()) as f64)
    }

    /// Mur ou poutre visé et extrémité la plus proche du curseur.
    fn mur_ajuster_vise(
        &self,
        rect: egui::Rect,
        q: egui::Pos2,
        hit: Option<u32>,
    ) -> Option<(String, bool)> {
        let p = &self.natif.as_ref()?.0;
        let s = self.scene.as_ref()?;
        let candidat = |id: String| -> Option<(String, bool)> {
            let (a, b) = p.ligne_ajustable(&id)?;
            let z = p.altitude_ajustable(&id)?;
            let (a, b) = (self.ecran_plan(rect, a, z)?, self.ecran_plan(rect, b, z)?);
            Some((id, q.distance(b) <= q.distance(a)))
        };
        if let Some(id) = hit
            .and_then(|i| s.objects.get(i as usize))
            .and_then(|o| self.cle_native(self.cible_clic(o.id)))
            && let Some(c) = candidat(id) {
                return Some(c);
            }
        if !self.point_dans_cadrage(rect, q) {
            return None;
        }
        // Tolérance sur toutes les arêtes pour les vues au trait et les murs très fins.
        self.ajustables_visibles()
            .into_iter()
            .filter_map(|id| {
                let z = p.altitude_ajustable(&id)?;
                let d = p.aretes_plan(&id).into_iter().filter_map(|e| self.distance_ecran(rect, q, e[0], e[1], z)).fold(f32::MAX, f32::min);
                (d <= 12.0).then_some((d, id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .and_then(|(_, id)| candidat(id))
    }

    pub(crate) fn souris_ajuster(
        &mut self,
        ui: &egui::Ui,
        rect: egui::Rect,
        resp: &egui::Response,
        hit: Option<u32>,
    ) {
        if resp.clicked_by(PointerButton::Secondary) {
            if let Some(etat) = self.ajustement.as_mut().filter(|a| a.reference.is_some()) {
                etat.reinitialiser();
            } else {
                self.ruban_edition.annuler();
                self.ajustement = None;
            }
            return;
        }
        let rayon = self.ajustement.as_ref().and_then(|a| a.rayon_conge);
        let angle = rayon.is_some() || self.ruban_edition.prolonger_angle;
        let curseur = resp.hover_pos().or(resp.interact_pointer_pos())
            .filter(|_| rayon.is_none() || self.vue_en_plan());
        let choix_arete = !angle && self.ajustement.as_ref().is_some_and(|e| e.reference.is_none());
        let survol_arete = if choix_arete { curseur.and_then(|q| self.arete_ajuster_visee(rect, q)) } else { None };
        let mut survol = curseur.and_then(|q| self.mur_ajuster_vise(rect, q, hit))
            .filter(|(id, _)| rayon.is_none() || self.natif.as_ref().is_some_and(|(p, _)| p.axe_element(id).is_some()));
        let t_survol = curseur.zip(survol.as_ref()).and_then(|(q, (id, _))| self.abscisse_ecran(rect, q, id));
        let prolonger = rayon.is_none() && self
            .ruban_edition
            .texte_option(crate::zones::ruban::Outil::Ajuster, 0)
            == "Prolonger seulement";
        let Some((projet, _)) = self.natif.as_ref() else {
            return;
        };
        let Some(etat) = self.ajustement.as_mut() else {
            return;
        };
        // angle : le côté du clic décide de l'extrémité déplacée, pas l'extrémité la plus proche
        if angle && let (Some(r), Some((id, fin)), Some(t)) = (etat.reference.as_deref(), survol.as_mut(), t_survol)
            && let Some((f, fr)) = fins_angle(projet, id, t, r, etat.t_reference, rayon.is_some())
        {
            *fin = f;
            etat.fin_reference = fr;
        }
        etat.survol = survol.clone();
        etat.survol_arete = survol_arete.clone();
        if let (Some(reference), Some((id, fin))) = (&etat.reference, &survol) {
            let cle = (
                self.bim.revision,
                reference.clone(),
                id.clone(),
                *fin,
                prolonger,
                angle.then_some(etat.fin_reference),
                cle_ligne(etat.ligne),
                rayon.map(f64::to_bits),
            );
            if etat.cache.as_ref() != Some(&cle) {
                etat.apercu = Some(preparer(
                    projet,
                    id,
                    reference,
                    etat.ligne,
                    *fin,
                    prolonger,
                    angle.then_some(etat.fin_reference),
                    rayon,
                ));
                etat.cache = Some(cle);
            }
        } else {
            etat.apercu = None;
            etat.cache = None;
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if !resp.clicked_by(PointerButton::Primary) {
            return;
        }
        if etat.reference.is_none() {
            if angle {
                if let Some((id, fin)) = survol {
                    etat.fin_reference = fin;
                    etat.t_reference = t_survol.unwrap_or(if fin { 1.0 } else { 0.0 });
                    etat.reference = Some(id);
                    etat.cache = None;
                    self.status = "Premier élément choisi : cliquez la partie à conserver du second.".into();
                }
            } else if let Some((id, ligne)) = survol_arete {
                etat.reference = Some(id);
                etat.ligne = Some(ligne);
                etat.cache = None;
                self.status = "Arête limite choisie : cliquez près de l'extrémité à ajuster ou prolonger.".into();
            }
            return;
        }
        let commande = match &etat.apercu {
            Some(Ok(a)) => etat.reference.as_deref().map(|r| {
                commande_ajuster(&a.id, r, a.fin, a.angle.map(|a| a.0), etat.ligne, rayon)
            }),
            Some(Err(e)) => {
                self.status = e.clone();
                None
            }
            None => None,
        };
        if let Some(c) = commande {
            match self.executer_bim(c) {
                Ok(_) => {
                    self.status = match (rayon, angle) {
                        (Some(_), _) => "Congé créé.",
                        (_, true) => "Angle créé.",
                        _ => "Élément ajusté — autre extrémité, ou Échap pour changer d'arête.",
                    }.into();
                    if angle && let Some(e) = &mut self.ajustement {
                        e.reinitialiser();
                    }
                }
                Err(e) => self.error = Some(e),
            }
            if let Some(e) = &mut self.ajustement {
                e.cache = None;
                e.apercu = None;
            }
        }
    }

    pub(crate) fn dessiner_ajustement(&self, ui: &egui::Ui, rect: egui::Rect) {
        let Some(e) = &self.ajustement else { return };
        let Some((p, _)) = &self.natif else { return };
        let painter = ui.painter().with_clip_rect(rect);
        let orange = Color32::from_rgb(220, 125, 10);
        let bleu = Color32::from_rgb(0, 125, 215);
        let segment = |a: [f64; 2], b: [f64; 2], z: f64, couleur: Color32, infini: bool| {
            if let (Some(a), Some(b)) = (self.ecran_plan(rect, a, z), self.ecran_plan(rect, b, z)) {
                if infini {
                    let u = (b - a).normalized();
                    painter.add(egui::Shape::dashed_line(&[a - u * rect.size().length(), b + u * rect.size().length()], egui::Stroke::new(1.5, couleur), 7.0, 4.0));
                }
                painter.line_segment([a, b], egui::Stroke::new(3.0, couleur));
            }
        };
        let ligne = |id: &str, couleur: Color32, infini: bool| {
            if let (Some((a, b)), Some(z)) = (p.ligne_ajustable(id), p.altitude_ajustable(id)) {
                segment(a, b, z, couleur, infini);
            }
        };
        let conge = e.rayon_conge.is_some();
        let angle = conge || self.ruban_edition.prolonger_angle;
        // consigne de l'étape au curseur et sous le bandeau, comme les autres commandes
        let titre = if conge { "CONGÉ" } else { "AJUSTER / PROLONGER" };
        let consigne = match (conge, angle, e.reference.is_some()) {
            (true, _, _) if !self.vue_en_plan() => "Ouvrir une vue en plan",
            (true, _, false) => "Cliquer la partie à conserver du premier mur",
            (true, _, true) => "Cliquer la partie à conserver du second mur",
            (_, true, false) => "Angle : cliquer la partie à conserver du 1ᵉʳ élément",
            (_, true, true) => "Angle : cliquer la partie à conserver du 2ᵉ élément",
            (_, false, false) => "Cliquer l'arête limite",
            (_, false, true) => "Cliquer près de l'extrémité à ajuster · clic droit : autre limite",
        };
        if !self.message_visible() {
            crate::socle::messages::consigne_vue(ui, rect, self.dessin2d.bas_barre, &format!("{titre} · {consigne} · Échap : quitter"));
        }
        if let Some(q) = ui.input(|i| i.pointer.hover_pos()).filter(|q| rect.contains(*q)) {
            painter.text(q + egui::vec2(16.0, -8.0), egui::Align2::LEFT_BOTTOM, consigne, egui::FontId::proportional(12.0), bleu);
        }
        if angle && e.reference.is_none() && let Some((id, _)) = &e.survol {
            ligne(id, orange, !conge);
        }
        // arête limite (choisie, ou survolée avant le choix), prolongée en pointillés
        match (&e.reference, e.ligne, &e.survol_arete) {
            (Some(id), Some(l), _) => segment(l[0], l[1], p.altitude_ajustable(id).unwrap_or(0.0), orange, true),
            (Some(id), None, _) => ligne(id, orange, !conge),
            (None, _, Some((id, l))) => segment(l[0], l[1], p.altitude_ajustable(id).unwrap_or(0.0), orange, true),
            _ => {}
        }
        if let Some((id, _)) = &e.survol
            && e.reference.is_some() && e.reference.as_ref() != Some(id) {
                ligne(id, bleu, false);
            }
        match &e.apercu {
            Some(Ok(a)) => {
                if let Some(arc) = a.arc {
                    let longueur = arc.longueur();
                    let pts: Vec<_> = (0..=32).filter_map(|i| {
                        let (p, _) = modele::volumes::solides::repere(&arc, longueur * f64::from(i) / 32.0);
                        self.ecran_plan(rect, p.to_array(), a.z)
                    }).collect();
                    painter.add(egui::Shape::line(pts, egui::Stroke::new(2.5, bleu)));
                }
                if let Some((_, x, y, z)) = a.angle {
                    segment(x, y, z, bleu, false);
                }
                for c in &a.contours {
                    let pts: Vec<_> = c.iter().filter_map(|p| self.ecran_plan(rect, *p, a.z)).collect();
                    if pts.len() >= 3 {
                        painter.add(egui::Shape::convex_polygon(pts, bleu.gamma_multiply(0.2), egui::Stroke::new(1.5, bleu)));
                    }
                }
                if let (Some(x), Some(y), Some(ancien), Some(point)) = (
                    self.ecran_plan(rect, a.a, a.z),
                    self.ecran_plan(rect, a.b, a.z),
                    self.ecran_plan(rect, a.ancien, a.z),
                    self.ecran_plan(rect, a.point, a.z),
                ) {
                    painter.line_segment([x, y], egui::Stroke::new(2.5, bleu));
                    painter.add(egui::Shape::dashed_line(&[ancien, point], egui::Stroke::new(2.0, Color32::from_rgb(210, 70, 55)), 5.0, 3.0));
                    painter.circle(point, 6.0, Color32::WHITE, egui::Stroke::new(2.0, bleu));
                }
            }
            Some(Err(erreur)) => {
                if let Some(q) = ui.input(|i| i.pointer.hover_pos()).filter(|q| rect.contains(*q)) {
                    painter.text(q + egui::vec2(15.0, 20.0), egui::Align2::LEFT_TOP, erreur, egui::FontId::proportional(12.0), Color32::from_rgb(185, 55, 40));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn angle_raccorde_deux_lignes_de_justification_en_une_transaction() {
        let mut p = Projet::depuis_gabarit("Angle", &modele::gabarit::Gabarit::defaut());
        let id = p.ajouter_mur([0., 0.], [2000., 0.], &Default::default()).unwrap();
        let reference = p.ajouter_mur([4000., -3000.], [4000., -1000.], &Default::default()).unwrap();
        let (ja, _) = p.ligne_ajustable(&reference).unwrap();
        let apercu = preparer(&p, &id, &reference, None, true, true, Some(true), None).unwrap();
        let (q, ids) = p.executer(commande_ajuster(&id, &reference, true, Some(true), None, None)).unwrap();
        assert_eq!(ids, vec![id.clone(), reference.clone()]);
        // les deux lignes de justification se rejoignent au point de l'aperçu
        assert_eq!(q.ligne_ajustable(&id).unwrap().1, apercu.point);
        assert_eq!(q.ligne_ajustable(&reference).unwrap().1, apercu.point);
        assert_eq!(apercu.point[0], ja[0]);
        assert!(preparer(&p, &id, &reference, None, true, false, Some(false), None).is_err());
        assert_eq!(p.axe_element(&id).unwrap().1, [2000., 0.]);
    }
    #[test]
    fn angle_garde_le_cote_du_clic() {
        let mut p = Projet::depuis_gabarit("Angle", &modele::gabarit::Gabarit::defaut());
        let a = p.ajouter_mur([0., 0.], [10000., 0.], &Default::default()).unwrap();
        let b = p.ajouter_mur([2000., -3000.], [2000., 3000.], &Default::default()).unwrap();
        // croisement vers x = 2000 (abscisse 0,2 de a) et y = 0 (abscisse 0,5 de b)
        assert_eq!(fins_angle(&p, &a, 0.9, &b, 0.9, false), Some((false, false)));
        assert_eq!(fins_angle(&p, &a, 0.05, &b, 0.1, false), Some((true, true)));
        // mur qui n'atteint pas le croisement : son extrémité proche est prolongée, où que soit le clic
        let c = p.ajouter_mur([6000., 5000.], [9000., 5000.], &Default::default()).unwrap();
        assert_eq!(fins_angle(&p, &c, 0.9, &b, 0.9, false).map(|f| f.0), Some(false));
        assert_eq!(fins_angle(&p, &c, 0.1, &b, 0.9, false).map(|f| f.0), Some(false));
        let parallele = p.ajouter_mur([0., 8000.], [3000., 8000.], &Default::default()).unwrap();
        assert_eq!(fins_angle(&p, &a, 0.5, &parallele, 0.5, false), None);
    }
    #[test]
    fn prolonge_la_justification_jusqu_a_une_arete_quelconque() {
        let mut p = Projet::depuis_gabarit("Ajuster", &modele::gabarit::Gabarit::defaut());
        let cible = p.ajouter_mur([0.0, 0.0], [2000.0, 0.0], &Default::default()).unwrap();
        let limite = p.ajouter_mur([4000.0, -2000.0], [4000.0, 2000.0], &Default::default()).unwrap();
        // chaque arête du mur limite donne un point différent ; la justification y arrive
        let aretes: Vec<_> = p.aretes_plan(&limite).into_iter().filter(|e| (e[0][0] - e[1][0]).abs() < 1e-6).collect();
        assert!(aretes.len() >= 2);
        let mut xs = Vec::new();
        for e in &aretes {
            let (q, _) = p.executer(Commande::Ajuster { id: cible.clone(), reference: limite.clone(), fin: true, ligne: Some(*e) }).unwrap();
            let (_, b) = q.ligne_ajustable(&cible).unwrap();
            assert!((b[0] - e[0][0]).abs() < 1e-6, "justification sur l'arête : {b:?} {e:?}");
            xs.push(b[0]);
        }
        xs.sort_by(f64::total_cmp);
        assert!(xs.last().unwrap() - xs.first().unwrap() > 50.0, "faces distinctes : {xs:?}");
        assert!(preparer(&p, &cible, &limite, None, false, false, None, None).is_err());
        let parallele = p.ajouter_mur([0.0, 3000.0], [3000.0, 3000.0], &Default::default()).unwrap();
        assert!(preparer(&p, &cible, &parallele, None, true, false, None, None).is_err());
    }
    #[test]
    fn poutre_prolongee_jusqu_a_l_arete_d_un_mur() {
        let mut p = Projet::depuis_gabarit("Poutre", &modele::gabarit::Gabarit::defaut());
        let mur = p.ajouter_mur([4000.0, -2000.0], [4000.0, 2000.0], &Default::default()).unwrap();
        let niveau = p.niveaux[0].id.clone();
        let b: modele::Barre = serde_json::from_value(serde_json::json!({
            "id": "poutre-1", "nom": "Poutre", "genre": "poutre", "niveau": niveau,
            "debut": [0.0, 0.0, 2500.0], "fin": [2000.0, 0.0, 2500.0], "type_barre": p.types_poutres[0].id
        })).unwrap();
        p.barres.push(b);
        let arete = p.aretes_plan(&mur).into_iter().find(|e| (e[0][0] - e[1][0]).abs() < 1e-6).unwrap();
        let (q, _) = p.executer(Commande::Ajuster { id: "poutre-1".into(), reference: mur, fin: true, ligne: Some(arete) }).unwrap();
        let b = q.barres.iter().find(|b| b.id == "poutre-1").unwrap();
        assert!((b.fin[0] - arete[0][0]).abs() < 1e-6 && b.fin[2] == 2500.0, "{:?}", b.fin);
        assert_eq!(p.aretes_plan("poutre-1").len(), 4);
    }
}
