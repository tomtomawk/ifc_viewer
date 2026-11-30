//! Aperçu de l'escalier en cours de tracé : marches au giron visé, ligne de foulée,
//! compte des marches et écarts aux limites de l'usage.
use crate::*;
use glam::DVec2;

impl Application {
    fn apercu_escalier_balance(&self, painter: &egui::Painter, rect: egui::Rect, brut: &[[f64; 2]]) {
        let (Some((projet, _)), Ok(escalier)) = (&self.natif, self.escalier_du_trace(brut)) else { return };
        let Ok(calcul) = escalier.calcul(projet) else { return };
        // giron visé verrouillé : les marches se posent au pas du giron le long du tracé,
        // elles ne s'étirent pas sur la longueur déjà dessinée
        let (giron, total) = (self.giron_vise(), calcul.contremarches.saturating_sub(1));
        let marches = escalier.contours_marches_balancees_au_giron(giron, total);
        let posees = marches.as_ref().map_or(0, |m| m.len());
        let complet = marches.is_ok() && posees == total && (calcul.volees - total as f64 * giron).abs() <= 1.0;
        let couleur = match (&marches, complet) {
            (Err(_), _) => Color32::from_rgb(200, 40, 40),
            (Ok(_), true) => Color32::from_rgb(40, 150, 70),
            (Ok(_), false) => Color32::from_rgb(55, 130, 200),
        };
        let trait_marche = egui::Stroke::new(1.2, couleur);
        let projeter = |p| self.vers_ecran(rect, p);
        // ligne de foulée (giron constant), à distance de la rive intérieure selon l'usage
        let foulee: Vec<_> = escalier.ligne_de_foulee().into_iter().map(DVec2::from_array).filter_map(projeter).collect();
        painter.add(egui::Shape::dashed_line(&foulee, egui::Stroke::new(1.0, couleur), 6.0, 4.0));
        if let Ok(contours) = &marches {
            for contour in contours {
                let points: Vec<_> = contour.iter().filter_map(|&q| projeter(q)).collect();
                if points.len() == contour.len() {
                    painter.add(egui::Shape::closed_line(points, trait_marche));
                }
            }
        }
        for d in [escalier.largeur / 2.0, -escalier.largeur / 2.0] {
            let rive = modele::elements::escalier::decaler_polyligne(&escalier.trace, d)
                .into_iter().map(DVec2::from_array).filter_map(projeter).collect();
            painter.add(egui::Shape::line(rive, trait_marche));
        }
        if let Some(q) = brut.last().and_then(|&p| projeter(DVec2::from_array(p))) {
            let u = modele::unite::unite();
            let mut texte = format!("{posees} / {total} marches · Giron {} · Blondel {:.1} cm", u.afficher(giron), (2.0 * calcul.h + giron) / 10.0);
            if let Err(erreur) = marches {
                texte.push('\n');
                texte.push_str(&erreur);
            } else if complet {
                texte.push_str(" — complet");
            } else {
                texte.push_str(&format!(" · reste {}", u.afficher((total as f64 * giron - calcul.volees).max(0.0))));
            }
            let ecarts = modele::elements::escalier::CalculEscalier { giron, blondel: 2.0 * calcul.h + giron, ..calcul }.ecarts();
            if !ecarts.is_empty() {
                texte.push_str(&format!("\n{} : {}", escalier.usage.nom(), ecarts.join(" ; ")));
            }
            let libelle = painter.layout(texte, egui::FontId::proportional(13.0), couleur, rect.width().min(340.0));
            let x = (q.x + 16.0).min(rect.right() - libelle.size().x).max(rect.left());
            let y = (q.y - 22.0 - libelle.size().y).max(rect.top());
            painter.galley(egui::pos2(x, y), libelle, couleur);
        }
    }

    /// Escalier en cours : emmarchement (bords de la largeur) et flèche de montée.
    pub(crate) fn apercu_escalier(&self, painter: &egui::Painter, rect: egui::Rect, lignes: &[Vec<DVec2>]) {
        let w = self.ruban_edition.nombre_option(crate::zones::ruban::Outil::Escalier, 0) / 2.0;
        let couleur = Color32::from_rgb(55, 130, 200);
        let giron = self.giron_vise();
        for l in lignes.iter().filter(|l| l.len() >= 2) {
            if self.dessin2d.esc_balance.is_some() {
                let mut brut: Vec<_> = l.iter().map(|p| p.to_array()).collect();
                if l[l.len() - 1].distance(l[l.len() - 2]) < 1e-6 { brut.pop(); }
                if brut.len() >= 2 { self.apercu_escalier_balance(painter, rect, &brut); }
                continue;
            }
            let brut: Vec<[f64; 2]> = l.iter().map(|p| p.to_array()).collect();
            // justification : la ligne tracée est l'axe ou un bord ; la foulée est au centre
            let trace = self.trace_justifie(&brut);
            // marches en pointillé : un trait par giron, cumulé d'une volée à l'autre,
            // jusqu'au nombre de marches à poser — pas au-delà
            let total = self.marches_a_poser(trace.len()).max(0);
            let (mut s, mut k) = (0.0, 0_i64);
            for (a, d, longueur) in self.volees_trace(&brut) {
                while k < total {
                    let t = (k + 1) as f64 * giron - s;
                    if t > longueur + 1.0 { break; }
                    let c = a + d * t.min(longueur);
                    let nrm = d.perp() * w;
                    if let (Some(p), Some(q)) = (self.vers_ecran(rect, c - nrm), self.vers_ecran(rect, c + nrm)) {
                        painter.add(egui::Shape::dashed_line(&[p, q], egui::Stroke::new(1.0, couleur), 4.0, 3.0));
                    }
                    k += 1;
                }
                s += longueur;
            }
            // compteur à l'arrivée : marches posées sur marches à poser
            if let Some(q) = self.vers_ecran(rect, l[l.len() - 1]) {
                let (texte, teinte) = if k >= total && total > 0 {
                    (format!("{k} / {total} marches — complet"), Color32::from_rgb(40, 150, 70))
                } else {
                    (format!("{k} / {total} marches · reste {}", (total - k).max(0)), couleur)
                };
                painter.text(q + egui::vec2(16.0, -22.0), egui::Align2::LEFT_BOTTOM, texte, egui::FontId::proportional(13.0), teinte);
            }
            for d in [w, -w] {
                let bord: Vec<egui::Pos2> = modele::elements::escalier::decaler_polyligne(&trace, d).iter().filter_map(|q| self.vers_ecran(rect, DVec2::from_array(*q))).collect();
                painter.add(egui::Shape::line(bord, egui::Stroke::new(1.5, couleur)));
            }
            // flèche à l'arrivée
            let (a, b) = (l[l.len() - 2], l[l.len() - 1]);
            if let (Some(pa), Some(pb)) = (self.vers_ecran(rect, a), self.vers_ecran(rect, b)) {
                let d = (pb - pa).normalized() * 12.0;
                let n = egui::vec2(-d.y, d.x) * 0.5;
                painter.add(egui::Shape::convex_polygon(vec![pb, pb - d + n, pb - d - n], couleur, egui::Stroke::NONE));
            }
        }
    }
}
