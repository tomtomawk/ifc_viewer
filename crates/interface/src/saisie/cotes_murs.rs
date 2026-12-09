//! Cotes temporaires du mur sélectionné : axe de réglage et distances entre faces parallèles.
use crate::*;
use egui::emath::Rot2;
use glam::DVec2;
use modele::identifiants::id_natif;

/// Les extrémités d’un mur sont enregistrées au micromètre. La norme d’un mur
/// oblique peut donc s’écarter d’au plus deux micromètres d’une cote ronde.
pub(crate) fn longueur_mur_affichable(mm: f64) -> f64 {
    let cm = (mm / 10.0).round() * 10.0;
    if (mm - cm).abs() <= 0.002 { cm } else { mm }
}

#[derive(Clone, Copy)]
struct Bande {
    longueur: [f64; 2],
    faces: [f64; 2],
    altitude: [f64; 2],
}

impl Bande {
    fn depuis(
        o: DVec2,
        u: DVec2,
        [a, b]: [DVec2; 2],
        epaisseur: f64,
        (bas, haut): (f64, f64),
    ) -> Option<Self> {
        let d = (b - a).try_normalize()?;
        if d.perp_dot(u).abs() > 1e-6 {
            return None;
        }
        let [x, y] = [a, b].map(|p| (p - o).dot(u));
        let milieu = ((a + b) * 0.5 - o).dot(u.perp());
        Some(Self {
            longueur: [x.min(y), x.max(y)],
            faces: [milieu - epaisseur * 0.5, milieu + epaisseur * 0.5],
            altitude: [bas, haut],
        })
    }

    fn enveloppe(a: Self, b: Self) -> Self {
        let union = |a: [f64; 2], b: [f64; 2]| [a[0].min(b[0]), a[1].max(b[1])];
        Self {
            longueur: union(a.longueur, b.longueur),
            faces: union(a.faces, b.faces),
            altitude: union(a.altitude, b.altitude),
        }
    }
}

struct Mesure {
    abscisse: f64,
    faces: [f64; 2],
}

fn distances_paralleles<T: Copy>(
    mur: Bande,
    voisins: impl IntoIterator<Item = (T, Bande)>,
) -> [Option<(T, Mesure)>; 2] {
    let mut resultats: [Option<(T, Mesure)>; 2] = [None, None];
    for (id, autre) in voisins {
        let debut = mur.longueur[0].max(autre.longueur[0]);
        let fin = mur.longueur[1].min(autre.longueur[1]);
        if fin <= debut
            || mur.altitude[1].min(autre.altitude[1]) <= mur.altitude[0].max(autre.altitude[0])
        {
            continue;
        }
        for (cote, resultat) in resultats.iter_mut().enumerate() {
            let faces = [mur.faces[cote], autre.faces[1 - cote]];
            let signe = if cote == 0 { -1.0 } else { 1.0 };
            let ecart = (faces[1] - faces[0]) * signe;
            if ecart > 0.1
                && resultat
                    .as_ref()
                    .is_none_or(|(_, mesure)| ecart < (mesure.faces[1] - mesure.faces[0]).abs())
            {
                *resultat = Some((
                    id,
                    Mesure {
                        abscisse: debut + (fin - debut) * 0.35,
                        faces,
                    },
                ));
                break;
            }
        }
    }
    resultats
}

fn ligne_de_cote(
    painter: &egui::Painter,
    attaches: [egui::Pos2; 2],
    cote: [egui::Pos2; 2],
    style: egui::Stroke,
) {
    painter.line_segment(cote, style);
    let u = (cote[1] - cote[0]).normalized();
    let tick = (u + egui::vec2(-u.y, u.x)) * 3.0;
    for (a, b) in attaches.into_iter().zip(cote) {
        painter.line_segment([a, b], style);
        painter.line_segment([b - tick, b + tick], style);
    }
}

fn angle_lisible(axe: egui::Vec2) -> f32 {
    let angle = axe.angle();
    let pi = std::f32::consts::PI;
    (angle + pi * 0.5).rem_euclid(pi) - pi * 0.5
}

fn etiquette(
    painter: &egui::Painter,
    centre: egui::Pos2,
    axe: egui::Vec2,
    texte: String,
    style: egui::Stroke,
) -> egui::Rect {
    let angle = angle_lisible(axe);
    let r = Rot2::from_angle(angle);
    let couleur = Color32::from_gray(30);
    let texte = painter.layout_no_wrap(texte, egui::FontId::proportional(13.0), couleur);
    let demi = texte.size() * 0.5 + egui::vec2(6.0, 3.0);
    let coins = [
        egui::vec2(-demi.x, -demi.y),
        egui::vec2(demi.x, -demi.y),
        demi,
        egui::vec2(-demi.x, demi.y),
    ]
    .map(|p| centre + r * p);
    painter.add(egui::Shape::convex_polygon(
        coins.to_vec(),
        Color32::from_rgba_unmultiplied(255, 255, 255, 240),
        style,
    ));
    let origine = centre - r * (texte.size() * 0.5);
    painter.add(egui::epaint::TextShape::new(origine, texte, couleur).with_angle(angle));
    egui::Rect::from_points(&coins)
}

#[allow(clippy::too_many_arguments)]
fn cote_editable(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    id: egui::Id,
    centre: egui::Pos2,
    axe: egui::Vec2,
    longueur: f64,
    style: egui::Stroke,
    aide: &str,
) -> Option<Result<f64, &'static str>> {
    let unite = modele::unite::unite();
    let mut texte = ui
        .data_mut(|d| d.remove_temp::<String>(id))
        .filter(|_| ui.memory(|m| m.has_focus(id) || m.had_focus_last_frame(id)));
    let ouverture = texte.is_none();
    if ouverture {
        let cadre = etiquette(painter, centre, axe, unite.afficher(longueur), style);
        let clic = ui
            .interact(cadre, id.with("valeur"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::Text)
            .on_hover_text(format!(
                "{aide} : cliquer, saisir en {} puis valider avec Entrée",
                unite.suffixe().trim()
            ));
        if !clic.clicked() {
            return None;
        }
        texte = Some(noyau::nombres::format_real(longueur / unite.facteur()));
        ui.memory_mut(|m| m.request_focus(id));
    }
    let mut texte = texte?;
    let cadre = egui::Rect::from_center_size(centre, egui::vec2(90.0, 22.0));
    let reponse = ui.put(
        cadre,
        egui::TextEdit::singleline(&mut texte)
            .id(id)
            .desired_width(90.0),
    );
    if ouverture {
        reponse.request_focus();
    }
    if reponse.lost_focus() {
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            let valeur = texte
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .map(|v| v * unite.facteur());
            return Some(
                valeur
                    .filter(|v| v.is_finite() && *v >= 0.0)
                    .ok_or("Saisissez une distance positive ou nulle."),
            );
        }
    } else {
        ui.data_mut(|d| d.insert_temp(id, texte));
    }
    None
}

impl Application {
    /// Axe du mur sélectionné en tireté et ses extrémités ; pendant un déplacement, le
    /// nouvel axe et sa longueur.
    pub(crate) fn dessiner_axe(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        survol: Option<egui::Pos2>,
    ) {
        self.dessiner_axes_courbes(ui, rect, survol);
        // sélection multiple : ligne d'implantation de chaque mur, sans poignées
        if self.bim.selection.len() > 1
            && let Some((projet, _)) = &self.natif
        {
            let painter = ui.painter().with_clip_rect(rect);
            let bleu = Color32::from_rgb(40, 120, 210);
            for id in &self.bim.selection {
                let (Some((_, _, z)), Some((a, b, _))) =
                    (projet.axe_element(id), projet.ligne_justification(id))
                else {
                    continue;
                };
                if let (Some(ea), Some(eb)) =
                    (self.ecran_plan(rect, a, z), self.ecran_plan(rect, b, z))
                {
                    painter.add(egui::Shape::dashed_line(
                        &[ea, eb],
                        egui::Stroke::new(1.5, bleu),
                        8.0,
                        4.0,
                    ));
                }
            }
        }
        let Some((id, mut a, mut b, z, _)) = self.axe_selection() else {
            return;
        };
        if let Some((_, fin, p)) = &self.poignee_axe {
            if *fin { b = *p } else { a = *p }
        }
        let (Some(ea), Some(eb)) = (self.ecran_plan(rect, a, z), self.ecran_plan(rect, b, z))
        else {
            return;
        };
        let painter = ui.painter().with_clip_rect(rect);
        let bleu = Color32::from_rgb(40, 120, 210);
        painter.add(egui::Shape::dashed_line(
            &[ea, eb],
            egui::Stroke::new(1.5, bleu),
            8.0,
            4.0,
        ));
        for e in [ea, eb] {
            let survole = survol.is_some_and(|s| s.distance(e) <= 9.0);
            painter.circle(
                e,
                if survole { 6.5 } else { 5.0 },
                Color32::WHITE,
                egui::Stroke::new(2.0, bleu),
            );
            if survole {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
            }
        }
        let axe = eb - ea;
        if axe.length_sq() < 1e-4 {
            return;
        }
        let normale = egui::vec2(-axe.y, axe.x).normalized();
        let longueur = DVec2::from_array(a).distance(DVec2::from_array(b));
        let longueur = if self.poignee_axe.is_none() && !self.est_poutre(&id) && !self.est_profile(&id) {
            longueur_mur_affichable(longueur)
        } else {
            longueur
        };
        let decalage = -normale * 18.0;
        let [pa, pb] = [ea + decalage, eb + decalage];
        let milieu = pa.lerp(pb, 0.5);
        let style = egui::Stroke::new(1.0, bleu);
        ligne_de_cote(&painter, [ea, eb], [pa, pb], style);
        let unite = modele::unite::unite();
        let libelle = unite.afficher(longueur);
        if self.poignee_axe.is_some() {
            let libelle = if self.dessin2d.saisie.is_empty() {
                libelle
            } else {
                format!("{}▏{}", self.dessin2d.saisie, unite.suffixe())
            };
            etiquette(&painter, milieu, axe, libelle, style);
        } else {
            let fin = self
                .cote_axe
                .as_ref()
                .filter(|(mur, _)| mur == &id)
                .is_none_or(|(_, fin)| *fin);
            let widget = ui.make_persistent_id(("cote_poignee_mur", &id));
            if let Some(valeur) = cote_editable(
                ui,
                &painter,
                widget,
                milieu,
                axe,
                longueur,
                style,
                "Longueur de la ligne d’implantation",
            ) {
                let Some(valeur) = valeur.ok().filter(|v| *v > 0.0) else {
                    self.error = Some("Saisissez une longueur positive et finie.".into());
                    return;
                };
                let (fixe, mobile) = if fin { (a, b) } else { (b, a) };
                let fixe = DVec2::from_array(fixe);
                if let Some(direction) = (DVec2::from_array(mobile) - fixe).try_normalize() {
                    let point = (fixe + direction * valeur).to_array();
                    match self.deplacer_extremite_selection(&id, fin, point) {
                        Ok(nom) => self.status = format!("Longueur {nom} modifiée."),
                        Err(e) => self.error = Some(e),
                    }
                }
                return;
            }
            if self.glisse_milieu.is_none() && self.vue_en_plan() && !self.est_poutre(&id) && !self.est_profile(&id) {
                self.cotes_murs_paralleles(ui, rect, &painter, &id, a, b, z, style);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn cotes_murs_paralleles(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        painter: &egui::Painter,
        id: &str,
        a: [f64; 2],
        b: [f64; 2],
        z: f64,
        style: egui::Stroke,
    ) {
        let Some((projet, _)) = &self.natif else {
            return;
        };
        let Some(scene) = &self.scene else { return };
        let a = DVec2::from_array(a);
        let Some(u) = (DVec2::from_array(b) - a).try_normalize() else {
            return;
        };
        let n = u.perp();
        let selection = projet
            .murs
            .iter()
            .find(|m| m.id == id)
            .and_then(|m| m.assemblage.as_deref())
            .unwrap_or(id)
            .to_owned();
        let visible = |m: &modele::Mur| {
            scene
                .object_of
                .get(&id_natif("mur", &m.id))
                .and_then(|&i| self.visible.get(i as usize))
                .copied()
                .unwrap_or(false)
        };
        let bandes = projet.murs.iter().filter(|m| visible(m)).filter_map(|m| {
            let modele::Axe::Droit { debut, fin } = m.axe else {
                return None;
            };
            let epaisseur = projet.type_mur(&m.type_mur)?.epaisseur();
            let altitude = projet.bas_haut(m)?;
            Bande::depuis(
                a,
                u,
                [debut, fin].map(DVec2::from_array),
                epaisseur,
                altitude,
            )
            .map(|bande| (m, bande))
        });
        let (murs, voisins): (Vec<_>, Vec<_>) =
            bandes.partition(|(m, _)| m.assemblage.as_deref().unwrap_or(&m.id) == selection);
        let Some(bande) = murs
            .into_iter()
            .map(|(_, bande)| bande)
            .reduce(Bande::enveloppe)
        else {
            return;
        };
        let origine = |t: f64, d: f64| (a + u * t + n * d).to_array();

        let distances = distances_paralleles(bande, voisins)
            .map(|d| d.map(|(mur, mesure)| (id_natif("mur", &mur.id), mesure)));
        for (cote, distance) in distances.into_iter().enumerate() {
            let Some((mur, mesure)) = distance else {
                continue;
            };
            let [pa, pb] = mesure
                .faces
                .map(|face| self.ecran_plan(rect, origine(mesure.abscisse, face), z));
            let (Some(pa), Some(pb)) = (pa, pb) else {
                continue;
            };
            let axe = pb - pa;
            if axe.length_sq() < 1e-4 {
                continue;
            }
            let normale = egui::vec2(-axe.y, axe.x).normalized();
            ligne_de_cote(
                painter,
                [pa - normale * 6.0, pb - normale * 6.0],
                [pa, pb],
                style,
            );
            let widget = ui.make_persistent_id(("cote_murs_paralleles", &selection, mur, cote));
            let ecart = (mesure.faces[1] - mesure.faces[0]).abs();
            let centre = pa.lerp(pb, 0.5) - normale * 15.0;
            if let Some(valeur) = cote_editable(
                ui,
                painter,
                widget,
                centre,
                axe,
                ecart,
                style,
                "Distance libre entre les faces des murs",
            ) {
                let valeur = match valeur {
                    Ok(v) => v,
                    Err(e) => {
                        self.error = Some(e.into());
                        return;
                    }
                };
                let d = n * (mesure.faces[1] - mesure.faces[0]).signum() * (ecart - valeur);
                if d.length_squared() > 1e-12 {
                    match self.executer_bim(commandes::Commande::Deplacer {
                        ids: vec![selection],
                        delta: [d.x, d.y, 0.0],
                    }) {
                        Ok(_) => self.status = "Distance entre les murs modifiée.".into(),
                        Err(e) => self.error = Some(e),
                    }
                }
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cotes_retiennent_les_faces_paralleles_les_plus_proches() {
        let bande =
            |a, b, e, z| Bande::depuis(DVec2::ZERO, DVec2::X, [a, b].map(DVec2::from_array), e, z);
        let mur = bande([0.0, 0.0], [4000.0, 0.0], 200.0, (0.0, 2800.0)).unwrap();
        let voisins = [
            (
                "loin",
                [0.0, 5000.0],
                [4000.0, 5000.0],
                200.0,
                (0.0, 2800.0),
            ),
            (
                "proche inversé",
                [4500.0, 3000.0],
                [2000.0, 3000.0],
                300.0,
                (0.0, 2800.0),
            ),
            (
                "autre côté",
                [0.0, -2400.0],
                [4000.0, -2400.0],
                100.0,
                (0.0, 2800.0),
            ),
            (
                "hors longueur",
                [4500.0, 1000.0],
                [6000.0, 1000.0],
                200.0,
                (0.0, 2800.0),
            ),
            (
                "étage supérieur",
                [0.0, 1000.0],
                [4000.0, 1000.0],
                200.0,
                (2800.0, 5600.0),
            ),
            (
                "en biais",
                [0.0, 1200.0],
                [4000.0, 1300.0],
                200.0,
                (0.0, 2800.0),
            ),
        ];
        let resultats = distances_paralleles(
            mur,
            voisins
                .into_iter()
                .filter_map(|(id, a, b, e, z)| bande(a, b, e, z).map(|b| (id, b))),
        );
        let [Some((gauche, g)), Some((droite, d))] = resultats else {
            panic!("deux distances attendues")
        };
        assert_eq!((gauche, g.faces), ("autre côté", [-100.0, -2350.0]));
        assert_eq!((droite, d.faces), ("proche inversé", [100.0, 2850.0]));
        assert!((2000.0..4000.0).contains(&d.abscisse));
    }

    #[test]
    fn cote_suit_l_axe_sans_retourner_son_texte() {
        let axe = egui::vec2(4.0, -3.0);
        let angle = angle_lisible(axe);
        assert!((angle - axe.angle()).abs() < 1e-6);
        assert!((angle_lisible(-axe) - angle).abs() < 1e-6);
        assert!((angle_lisible(egui::Vec2::Y).abs() - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }
}
