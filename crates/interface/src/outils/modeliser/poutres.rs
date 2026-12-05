//! Outil Poutre : tracé par le dessin commun (polyligne enchaînée ou rectangle, bandeau
//! de dessin commun), comme les murs ; niveau de référence et décalage ; justification
//! horizontale (Ctrl pendant le tracé) et arase ; type choisi dans la palette ; aperçu
//! de l'emprise réelle, raccords compris.
use crate::*;
use glam::DVec2;
use modele::elements::poutre::{axe_reel, Arase, Justification, PosePoutre};

/// Réglages des prochaines poutres.
pub(crate) struct ReglagesPoutre {
    /// Type des prochaines poutres (`types_poutres`).
    pub type_barre: String,
    pub justification: Justification,
    pub arase: Arase,
    /// Niveau de référence (None : niveau de la vue) et cote de l'arase au-dessus (mm).
    pub niveau: Option<String>,
    pub decalage: f64,
}

impl Default for ReglagesPoutre {
    fn default() -> Self {
        ReglagesPoutre { type_barre: String::new(), justification: Justification::Axe, arase: Arase::Superieure, niveau: None, decalage: 2800.0 }
    }
}

impl ReglagesPoutre {
    fn barre(&self, niveau: String, a: DVec2, b: DVec2) -> modele::Barre {
        modele::Barre {
            id: String::new(),
            nom: "Poutre".into(),
            genre: modele::GenreBarre::Poutre,
            niveau,
            debut: [a.x, a.y, self.decalage],
            fin: [b.x, b.y, self.decalage],
            type_barre: self.type_barre.clone(),
            rotation: 0.0,
            pose: PosePoutre { justification: self.justification, arase: self.arase },
            sommet: None,
            origine: None,
        }
    }

    fn croquis(&self, ui: &mut egui::Ui, projet: &modele::Projet, niveau: Option<&modele::Niveau>) {
        use crate::outils::croquis::{cadre, BLEU};
        let barre = self.barre(String::new(), DVec2::ZERO, DVec2::X);
        let Ok((largeur, hauteur, contour)) = modele::elements::poutre::section(projet, &barre) else { return };
        // Section réelle par rapport au point (ligne tracée, cote d’arase).
        let centre_x = self.justification.decalage(largeur);
        let centre_y = self.arase.bas(hauteur) + hauteur / 2.0;
        let section: Vec<_> = contour.into_iter().map(|[x, y]| [x + centre_x, y + centre_y]).collect();
        cadre(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(90.0, 76.0), egui::Sense::hover());
                let echelle = (64.0 / largeur).min(54.0 / hauteur);
                let point = |[x, y]: [f64; 2]| rect.center() - egui::vec2(((x - centre_x) * echelle) as f32, ((y - centre_y) * echelle) as f32);
                let p = ui.painter();
                let repere = point([0.0, 0.0]);
                let axe = egui::Stroke::new(0.8, ui.visuals().weak_text_color());
                for ligne in [
                    [egui::pos2(rect.left() + 3.0, repere.y), egui::pos2(rect.right() - 3.0, repere.y)],
                    [egui::pos2(repere.x, rect.top() + 3.0), egui::pos2(repere.x, rect.bottom() - 3.0)],
                ] {
                    p.add(egui::Shape::dashed_line(&ligne, axe, 3.0, 3.0));
                }
                p.add(egui::Shape::closed_line(section.iter().copied().map(point).collect(), egui::Stroke::new(1.8, BLEU)));
                p.circle_filled(repere, 2.5, BLEU);
                ui.vertical(|ui| {
                    let unite = modele::unite::unite();
                    ui.label(RichText::new("Coupe de la poutre").strong());
                    ui.label(format!("{} × {}", unite.afficher(largeur), unite.afficher(hauteur)));
                    ui.label(self.arase.libelle());
                    if let Some(niveau) = niveau {
                        let signe = if self.decalage < 0.0 { "−" } else { "+" };
                        ui.label(format!("{} {signe} {}", niveau.nom, unite.afficher(self.decalage.abs())));
                    }
                });
            });
        });
    }
}

/// Segments des poutres d'une forme tracée : polyligne (segments enchaînés, fermée ou
/// non) ou contour de rectangle.
pub(crate) fn segments(f: &noyau::forme2d::Forme2D) -> Vec<(DVec2, DVec2)> {
    use noyau::forme2d::Forme2D;
    let (points, fermee): (Vec<DVec2>, bool) = match f {
        Forme2D::Polyligne { points, fermee, .. } => (points.clone(), *fermee),
        _ => match f.polylignes().into_iter().next() {
            Some(p) => (p, true),
            None => return Vec::new(),
        },
    };
    let mut v: Vec<(DVec2, DVec2)> = points.windows(2).map(|w| (w[0], w[1])).collect();
    if fermee && points.len() > 2 && points[0].distance(points[points.len() - 1]) > 1e-6 {
        v.push((points[points.len() - 1], points[0]));
    }
    v.retain(|(a, b)| a.distance(*b) > 1e-6);
    v
}

/// Emprise en plan des poutres d'une polyligne : un quadrilatère par segment, côtés
/// raccordés en onglet aux sommets intérieurs (n° 9).
pub(crate) fn emprise(points: &[DVec2], largeur: f64, justification: Justification) -> Vec<[DVec2; 4]> {
    let segs: Vec<(DVec2, DVec2)> = points.windows(2).filter(|w| w[0].distance(w[1]) > 1e-6).map(|w| (w[0], w[1])).collect();
    let decaler = |d: f64| -> Vec<(DVec2, DVec2)> {
        segs.iter().map(|(a, b)| { let n = (*b - *a).normalize().perp() * d; (*a + n, *b + n) }).collect()
    };
    let c = justification.decalage(largeur);
    let (gauche, droite) = (decaler(c + largeur / 2.0), decaler(c - largeur / 2.0));
    // intersection des côtés de deux segments consécutifs (onglet), sinon bout carré
    let joint = |l: &[(DVec2, DVec2)], i: usize| -> DVec2 {
        let ((a, b), (c, d)) = (l[i], l[(i + 1) % l.len()]);
        let (u, v) = (b - a, d - c);
        let det = u.perp_dot(v);
        if det.abs() < 1e-9 { return b; }
        a + u * ((c - a).perp_dot(v) / det)
    };
    let ferme = segs.len() >= 3 && segs[0].0.distance(segs[segs.len() - 1].1) < 1e-6;
    (0..segs.len()).map(|i| {
        let precedent = (i + segs.len() - 1) % segs.len();
        let g0 = if i > 0 || ferme { joint(&gauche, precedent) } else { gauche[i].0 };
        let d0 = if i > 0 || ferme { joint(&droite, precedent) } else { droite[i].0 };
        let g1 = if i + 1 < segs.len() || ferme { joint(&gauche, i) } else { gauche[i].1 };
        let d1 = if i + 1 < segs.len() || ferme { joint(&droite, i) } else { droite[i].1 };
        [d0, d1, g1, g0]
    }).collect()
}

impl Application {
    fn largeur_poutre(&self) -> f64 {
        let r = &self.bim.poutre;
        self.natif.as_ref().and_then(|(p, _)| p.types_poutres.iter().find(|t| t.id == r.type_barre)).map_or(200.0, |t| t.largeur)
    }

    /// Crée une poutre par segment des formes tracées (une seule étape d'annulation).
    pub(crate) fn creer_poutres(&mut self, formes: &[noyau::forme2d::Forme2D]) {
        let Some((p, _)) = &self.natif else { return };
        let r = &self.bim.poutre;
        let Some(niveau) = r.niveau.clone().or_else(|| self.niveau_trace()) else {
            self.error = Some("Choisissez un niveau pour la poutre.".into());
            return;
        };
        if !p.types_poutres.iter().any(|t| t.id == r.type_barre) {
            self.error = Some("Choisissez un type de poutre dans la palette.".into());
            return;
        }
        let mut q = p.clone();
        let contexte = modele::ContexteElement {
            phase: self.ruban_edition.phase_creation.clone(),
            sous_projet: self.ruban_edition.sous_projet_creation.clone(),
            variante: self.ruban_edition.variante_creation.clone(),
        };
        let mut n = 0;
        for (a, b) in formes.iter().flat_map(segments) {
            n += 1;
            let id = format!("poutre-{}", noyau::uuid::uuid());
            if contexte.phase.is_some() || contexte.sous_projet.is_some() || contexte.variante.is_some() {
                q.contextes.insert(id.clone(), contexte.clone());
            }
            let mut barre = r.barre(niveau.clone(), a, b);
            barre.id = id;
            barre.nom = format!("Poutre {}", q.barres.iter().filter(|b| b.genre == modele::GenreBarre::Poutre).count() + 1);
            q.barres.push(barre);
        }
        if n == 0 { return; }
        match self.appliquer_projet(q) {
            Ok(()) => self.informer(format!("{n} poutre(s) créée(s)")),
            Err(e) => self.error = Some(e),
        }
    }

    /// Aperçu des poutres en cours de tracé : emprise réelle (largeur, justification,
    /// raccords) et ligne tracée.
    pub(crate) fn apercu_poutres(&self, painter: &egui::Painter, rect: egui::Rect, lignes: &[Vec<DVec2>]) {
        let (largeur, j) = (self.largeur_poutre(), self.bim.poutre.justification);
        let bleu = Color32::from_rgb(0, 120, 215);
        for l in lignes {
            for quad in emprise(l, largeur, j) {
                let pts: Vec<egui::Pos2> = quad.iter().filter_map(|q| self.vers_ecran(rect, *q)).collect();
                if pts.len() == 4 {
                    painter.add(egui::Shape::convex_polygon(pts.clone(), bleu.gamma_multiply(0.18), egui::Stroke::new(1.0, bleu)));
                }
            }
            // axe réel (justifié) en tirets
            for w in l.windows(2) {
                if let Some((a, b)) = axe_reel(w[0], w[1], largeur, j)
                    && let (Some(a), Some(b)) = (self.vers_ecran(rect, a), self.vers_ecran(rect, b))
                {
                    painter.add(egui::Shape::dashed_line(&[a, b], egui::Stroke::new(1.0, bleu), 6.0, 3.0));
                }
            }
        }
    }

    /// Options de la poutre dans le bandeau de dessin : justification et arase.
    pub(crate) fn options_poutre(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        let r = &mut self.bim.poutre;
        for j in Justification::TOUTES {
            if ui.selectable_label(r.justification == j, j.libelle()).on_hover_text("Position de la poutre par rapport à la ligne tracée (Ctrl : suivante, Espace : inverser)").clicked() {
                r.justification = j;
            }
        }
        ui.separator();
        egui::ComboBox::from_id_salt("arase_poutre").selected_text(r.arase.libelle()).show_ui(ui, |ui| {
            for a in Arase::TOUTES { ui.selectable_value(&mut r.arase, a, a.libelle()); }
        });
    }

    /// Ctrl seul : justification suivante ; Espace : gauche et droite échangées.
    pub(crate) fn raccourci_poutre(&mut self, justifier: bool, inverser: bool) {
        let j = &mut self.bim.poutre.justification;
        if justifier { *j = j.suivante(); }
        if inverser { *j = match *j { Justification::Gauche => Justification::Droite, Justification::Droite => Justification::Gauche, x => x }; }
    }

    /// Emplacement « sélecteur » de la poutre : types de poutres (sélecteur commun).
    pub(crate) fn selecteur_poutre(&mut self, ui: &mut egui::Ui) {
        self.selecteur_section(ui, modele::GenreBarre::Poutre);
    }

    /// Emplacement « schéma » de la poutre : coupe de la poutre avec ses cotes.
    pub(crate) fn schema_poutre(&mut self, ui: &mut egui::Ui) {
        let Some((p, _)) = &self.natif else { return };
        let niveau_vue = self.niveau_trace();
        let r = &mut self.bim.poutre;
        let niveau = r.niveau.as_ref().or(niveau_vue.as_ref()).and_then(|id| p.niveau(id));
        r.croquis(ui, p, niveau);
    }

    /// Emplacement « paramètres » de la poutre : niveau de référence, décalage, arase.
    pub(crate) fn parametres_poutre(&mut self, ui: &mut egui::Ui) {
        let Some((p, _)) = &self.natif else { return };
        let niveaux = p.niveaux.clone();
        let niveau_vue = self.niveau_trace();
        let r = &mut self.bim.poutre;
        if r.niveau.as_ref().is_some_and(|id| !niveaux.iter().any(|n| &n.id == id)) {
            r.niveau = None;
        }
        crate::zones::palette_creation::titre_parametres(ui, "Poutre");
        let actuel = r.niveau.clone().or(niveau_vue.clone());
        // niveau et décalage sur une ligne, comme les limites d'un mur
        egui::Grid::new("grille_creation_poutre").num_columns(2).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
            ui.label("Niveau");
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("niveau_poutre").width(90.0).truncate().selected_text(actuel.as_ref().and_then(|id| niveaux.iter().find(|n| &n.id == id)).map_or("—", |n| n.nom.as_str())).show_ui(ui, |ui| {
                    for n in &niveaux { if ui.selectable_label(actuel.as_ref() == Some(&n.id), &n.nom).clicked() { r.niveau = Some(n.id.clone()); } }
                });
                ui.add(egui::DragValue::new(&mut r.decalage).speed(10.0).dimensions()).on_hover_text("Cote de l'arase choisie au-dessus du niveau de référence");
            });
            ui.end_row();
            ui.label("Arase");
            egui::ComboBox::from_id_salt("arase_poutre").selected_text(r.arase.libelle()).show_ui(ui, |ui| {
                for a in Arase::TOUTES { ui.selectable_value(&mut r.arase, a, a.libelle()); }
            });
            ui.end_row();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// N° 9 : emprise d'une polyligne en L de 200 mm de large, justifiée à gauche :
    /// deux quadrilatères raccordés en onglet, toute la largeur d'un côté de la ligne.
    #[test]
    fn emprise_en_l_raccordee() {
        let points = [DVec2::ZERO, DVec2::new(1000.0, 0.0), DVec2::new(1000.0, 1000.0)];
        let q = emprise(&points, 200.0, Justification::Gauche);
        assert_eq!(q.len(), 2);
        // tracé vers +x, puis +y : la poutre est à droite de la ligne (y < 0, puis x > 1000)
        assert!(q[0].iter().all(|p| p.y <= 1e-9 && p.y >= -200.0 - 1e-9));
        // sommet d'onglet partagé par les deux segments, au coin extérieur (1200, −200)
        assert!(q[0][1].distance(DVec2::new(1200.0, -200.0)) < 1e-6 && q[1][0].distance(DVec2::new(1200.0, -200.0)) < 1e-6);
        let axe = emprise(&points, 200.0, Justification::Axe);
        assert!(axe[0].iter().all(|p| p.y.abs() <= 100.0 + 1e-9));
    }

    /// Rectangle tracé : quatre poutres fermant le contour.
    #[test]
    fn rectangle_quatre_poutres() {
        let f = noyau::forme2d::Forme2D::Polyligne { points: vec![DVec2::ZERO, DVec2::new(3000.0, 0.0), DVec2::new(3000.0, 2000.0), DVec2::new(0.0, 2000.0)], fermee: true, courbures: Vec::new() };
        assert_eq!(segments(&f).len(), 4);
        let mut points: Vec<_> = segments(&f).into_iter().map(|s| s.0).collect();
        points.push(points[0]);
        let q = emprise(&points, 200.0, Justification::Axe);
        assert_eq!((q[0][0], q[0][3]), (q[3][1], q[3][2]));
    }
}
