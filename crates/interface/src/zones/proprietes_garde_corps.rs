//! Propriétés d'un garde-corps : hôte (escalier, terrain, dalle, mur), côté et retrait
//! sur un escalier, détachement.
use crate::*;
use modele::elements::garde_corps_hote::{CoteEscalier, HoteGardeCorps};

/// Lignes « Hôte » (et, sur un escalier, « Côté » et « Retrait ») de la grille des
/// propriétés. Vrai si le garde-corps a changé.
pub(crate) fn champs_hote(ui: &mut egui::Ui, projet: &modele::Projet, g: &mut modele::GardeCorps) -> bool {
    let mut change = false;
    ui.label("Hôte");
    match &g.hote {
        None => {
            ui.label(RichText::new("Aucun (niveau)").weak()).on_hover_text("Un hôte se choisit à la création, dans les paramètres de l'outil Garde-corps");
        }
        Some(h) => {
            let texte = format!("{} « {} »", h.genre(), h.nom_dans(projet).unwrap_or_else(|| "absent".into()));
            ui.horizontal(|ui| {
                ui.label(texte);
                if ui.small_button("Détacher").on_hover_text("Le garde-corps garde son tracé ; sa base revient au niveau et au décalage").clicked() {
                    g.hote = None;
                    change = true;
                }
            });
        }
    }
    ui.end_row();
    if let Some(HoteGardeCorps::Escalier { cote, retrait, .. }) = &mut g.hote {
        ui.label("Côté");
        egui::ComboBox::from_id_salt("garde_corps_cote").selected_text(cote.nom()).show_ui(ui, |ui| {
            for c in CoteEscalier::TOUS {
                change |= ui.selectable_value(cote, c, c.nom()).changed();
            }
        });
        ui.end_row();
        ui.label("Retrait");
        change |= ui.add(egui::DragValue::new(retrait).range(0.0..=f64::MAX).dimensions().speed(5.0))
            .on_hover_text("Distance au bord de l'escalier").changed();
        ui.end_row();
    }
    change
}

#[cfg(test)]
mod tests {
    use crate::*;
    use crate::zones::ruban::Outil;
    use modele::elements::garde_corps_hote::{CoteEscalier, HoteGardeCorps};

    /// Escalier créé sans garde-corps ; un côté n'en reçoit qu'un ; l'outil, hôte
    /// Escalier, se cale sur le côté le plus proche.
    #[test]
    fn garde_corps_poses_sur_un_escalier() {
        let ctx = egui::Context::default();
        let mut app = Application::new(&eframe::CreationContext::_new_kittest(ctx), None);
        let mut p = modele::Projet::nouveau("GC");
        p.niveaux.push(modele::Niveau { id: "rdc".into(), nom: "RDC".into(), altitude: 0.0, origine: None });
        let chemin = std::env::temp_dir().join(format!("gc-{}.bem", noyau::uuid::uuid()));
        app.scene = Some(maillage::depuis_natif(&p, &chemin).unwrap());
        app.natif = Some((p, chemin.clone()));
        app.ruban_edition.activer_outil(Outil::Escalier);
        app.ruban_edition.definir_nombre_option(Outil::Escalier, 0, 1000.0);
        app.ruban_edition.definir_nombre_option(Outil::Escalier, 1, 175.0);
        app.creer_escalier(vec![[0.0, 0.0], [4000.0, 0.0]]).unwrap();
        assert!(app.natif.as_ref().unwrap().0.garde_corps.is_empty());
        let id = app.natif.as_ref().unwrap().0.escaliers[0].id.clone();
        app.garde_corps_escalier(&id, &[CoteEscalier::Gauche]).unwrap();
        assert!(app.garde_corps_escalier(&id, &[CoteEscalier::Gauche]).is_err());
        // outil : hôte Escalier, tracé grossier côté droit
        app.ruban_edition.definir_texte_option(Outil::GardeCorps, 3, "Escalier");
        app.creer_garde_corps_trace(vec![[500.0, -380.0], [3000.0, -420.0]]).unwrap();
        let p = app.natif.as_ref().unwrap().0.clone();
        echanges::enregistrement::effacer_recuperation(&app.natif.as_ref().unwrap().1);
        assert_eq!(p.garde_corps.len(), 2);
        assert_eq!(p.garde_corps[1].hote, Some(HoteGardeCorps::Escalier { id: id.clone(), cote: CoteEscalier::Droite, retrait: 50.0 }));
        assert_eq!(p.garde_corps[1].trace, vec![[0.0, -450.0], [4000.0, -450.0]]);
    }
}
