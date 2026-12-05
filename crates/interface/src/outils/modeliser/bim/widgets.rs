//! Widgets du panneau BIM : choix de famille d'étiquette, de type de composant, barre, points.

use super::*;


/// Sélecteur standard de la famille d'étiquette d'une pièce ; vrai si le choix a changé.
pub(crate) fn choix_famille_etiquette(ui: &mut egui::Ui, choix: &mut String, familles: &[modele::documentation::FamilleEtiquette]) -> bool {
    use crate::zones::ruban::selecteur;
    let noms: Vec<(String, &str)> = std::iter::once((String::new(), "Étiquette standard")).chain(familles.iter().map(|f| (f.id.clone(), f.nom.as_str()))).collect();
    let lignes: Vec<selecteur::Ligne> = noms.iter().map(|(id, nom)| selecteur::Ligne { nom, courant: id == choix, etiquette: None, sous_titre: None, detail: None, actions: &[] }).collect();
    let titre = format!("Pièce · {}", noms.iter().find(|(id, _)| id == choix).map_or("Étiquette standard", |(_, n)| n));
    let vignette = |pe: &egui::Painter, r: egui::Rect, _: usize, c: Color32| crate::zones::ruban::vignettes::piece(pe, r, c);
    let c = selecteur::simple(ui, &titre, None, &format!("{titre}\nFamille d'étiquette de la pièce."), &lignes, None, Some(&vignette));
    match c.ligne {
        Some(k) if noms[k].0 != *choix => { *choix = noms[k].0.clone(); true }
        _ => false,
    }
}

/// Choix fait dans le sélecteur de type de composant.
#[derive(Default)]
pub(crate) struct ChoixComposant {
    /// Le type courant a changé (`choix` mis à jour).
    pub change: bool,
    /// Type dont la famille est à ouvrir dans l'éditeur.
    pub modifier: Option<String>,
    /// Type à dupliquer.
    pub dupliquer: Option<String>,
    /// « + Nouvelle famille de composant… ».
    pub nouvelle: bool,
}

/// Sélecteur standard du type de composant : vignette aux proportions du type, Modifier
/// (famille dans l'éditeur) et Dupliquer au survol, « + Nouvelle famille… ».
/// `vegetal` : sélecteur de l'outil Arbre (familles Végétation).
pub(crate) fn choix_type_composant(ui: &mut egui::Ui, choix: &mut String, types: &[modele::TypeComposant], vegetal: bool) -> ChoixComposant {
    use crate::zones::ruban::selecteur;
    let actions: &[(selecteur::ActionType, &str)] = &[(selecteur::ActionType::Dupliquer, "Dupliquer : nouveau type d'après celui-ci"), (selecteur::ActionType::Modifier, "Modifier la famille dans l'éditeur ; « Charger dans le projet » met à jour tous ses composants")];
    let details: Vec<String> = types.iter().map(|t| format!("{} × {}", modele::unite::unite().afficher(t.largeur), modele::unite::unite().afficher(t.profondeur))).collect();
    let lignes: Vec<selecteur::Ligne> = types.iter().zip(&details).map(|(t, d)| selecteur::Ligne { nom: &t.nom, courant: &t.id == choix, etiquette: None, sous_titre: None, detail: Some(d.clone()), actions }).collect();
    let (objet, ajout) = if vegetal { ("Arbre", "Nouvelle famille de végétal…") } else { ("Composant", "Nouvelle famille de composant…") };
    let titre = format!("{objet} · {}", types.iter().find(|t| &t.id == choix).map_or("Choisir un type", |t| t.nom.as_str()));
    let composant = |pe: &egui::Painter, r: egui::Rect, k: usize, c: Color32| crate::zones::ruban::vignettes::composant(pe, r, types[k].largeur, types[k].profondeur, c);
    let arbre = |pe: &egui::Painter, r: egui::Rect, _: usize, c: Color32| crate::zones::ruban::vignettes::arbre(pe, r, c);
    let vignette: &dyn Fn(&egui::Painter, egui::Rect, usize, Color32) = if vegetal { &arbre } else { &composant };
    let c = selecteur::simple(ui, &titre, None, &format!("{titre}\nType du {}.", objet.to_lowercase()), &lignes, Some(ajout), Some(vignette));
    let mut r = ChoixComposant { nouvelle: c.ajout, ..Default::default() };
    match c.action {
        Some((k, selecteur::ActionType::Modifier)) => r.modifier = Some(types[k].id.clone()),
        Some((k, selecteur::ActionType::Dupliquer)) => r.dupliquer = Some(types[k].id.clone()),
        None => {}
    }
    if let Some(k) = c.ligne.filter(|k| types[*k].id != *choix) {
        *choix = types[k].id.clone();
        r.change = true;
    }
    r
}

/// Copie d'un type de composant sous un nom et un identifiant libres, ajoutée au projet ;
/// renvoie son identifiant.
pub(crate) fn dupliquer_type_composant(p: &mut modele::Projet, source: &modele::TypeComposant) -> String {
    let mut k = 2;
    let nom = loop {
        let nom = format!("{} {k}", source.nom);
        if p.types_composants.iter().all(|t| t.nom != nom) { break nom; }
        k += 1;
    };
    let id = format!("type-composant-{}", noyau::uuid::uuid());
    p.types_composants.push(modele::TypeComposant { id: id.clone(), nom, ..source.clone() });
    id
}

pub(crate) fn barre_ui(ui: &mut egui::Ui, b: &mut modele::Barre, p: &modele::Projet) {
    use modele::GenreBarre;
    let poteau = b.genre == GenreBarre::Poteau;
    // comme les propriétés d'un mur : chaque limite sur une ligne, niveau puis décalage
    egui::Grid::new("barre_proprietes").num_columns(2).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
        ui.label("Nom");
        ui.add(egui::TextEdit::singleline(&mut b.nom).desired_width(150.0));
        ui.end_row();
        ui.label(if poteau { "Niveau de base" } else { "Niveau de référence" });
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("niveau_structure")
                .width(90.0)
                .truncate()
                .selected_text(p.niveau(&b.niveau).map_or("Choisir un niveau", |n| n.nom.as_str()))
                .show_ui(ui, |ui| {
                    for n in &p.niveaux {
                        ui.selectable_value(&mut b.niveau, n.id.clone(), &n.nom);
                    }
                });
            if poteau {
                // un poteau garde sa hauteur quand sa base bouge
                let base = b.debut[2];
                ui.add(egui::DragValue::new(&mut b.debut[2]).speed(10.0).dimensions()).on_hover_text("Décalage de la base par rapport au niveau");
                b.fin[2] += b.debut[2] - base;
            }
        });
        ui.end_row();
        if poteau {
            ui.label("Contrainte haute");
            sommet_poteau_ui(ui, b, p);
            ui.end_row();
            for (nom, i) in [("X", 0), ("Y", 1)] {
                ui.label(nom);
                ui.add(egui::DragValue::new(&mut b.debut[i]).speed(10.0).dimensions());
                ui.end_row();
            }
        } else {
            // poutre : cote de l'arase à chaque extrémité (différentes : poutre inclinée)
            for (nom, z) in [("Décalage départ", &mut b.debut[2]), ("Décalage arrivée", &mut b.fin[2])] {
                ui.label(nom);
                ui.add(egui::DragValue::new(z).speed(10.0).dimensions()).on_hover_text("Cote de l'arase au-dessus du niveau de référence");
                ui.end_row();
            }
        }
        if poteau {
            ui.label("Rotation");
            ui.add(egui::DragValue::new(&mut b.rotation).speed(1.0).suffix(" °"));
            ui.end_row();
        }
        ui.label("Type");
        crate::outils::modeliser::types_section::choix_type_section(ui, p, b.genre, &mut b.type_barre);
        ui.end_row();
    });
    if poteau {
        b.fin[0] = b.debut[0];
        b.fin[1] = b.debut[1];
    }
}

/// Contrainte haute d'un poteau, comme celle d'un mur, sur une ligne : niveau (ou
/// Libre) puis décalage du sommet, ou hauteur si le sommet est libre.
fn sommet_poteau_ui(ui: &mut egui::Ui, b: &mut modele::Barre, p: &modele::Projet) {
    use modele::elements::poutre::SommetPoteau;
    let texte = b
        .sommet
        .as_ref()
        .map_or("Libre".to_string(), |s| p.niveau(&s.niveau).map_or(s.niveau.clone(), |n| n.nom.clone()));
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("poteau_sommet").width(90.0).truncate().selected_text(texte).show_ui(ui, |ui| {
            if ui.selectable_label(b.sommet.is_none(), "Libre (hauteur)").clicked() {
                b.sommet = None;
            }
            for n in &p.niveaux {
                let actif = b.sommet.as_ref().is_some_and(|s| s.niveau == n.id);
                if ui.selectable_label(actif, &n.nom).clicked() && !actif {
                    b.sommet = Some(SommetPoteau { niveau: n.id.clone(), decalage: 0.0 });
                }
            }
        });
        match &mut b.sommet {
            Some(s) => {
                ui.add(egui::DragValue::new(&mut s.decalage).speed(10.0).dimensions())
                    .on_hover_text("Décalage du sommet par rapport au niveau");
            }
            None => {
                let mut hauteur = b.fin[2] - b.debut[2];
                if ui.add(egui::DragValue::new(&mut hauteur).speed(10.0).range(1.0..=f64::MAX).dimensions())
                    .on_hover_text("Hauteur du poteau")
                    .changed()
                {
                    b.fin[2] = b.debut[2] + hauteur;
                }
            }
        }
    });
}

pub(crate) fn points_ui(ui: &mut egui::Ui, points: &mut [[f64; 2]; 2]) {
    for (k, p) in points.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(format!("Point {}", k + 1));
            for v in p {
                ui.add(egui::DragValue::new(v).speed(10.0).dimensions());
            }
        });
    }
}