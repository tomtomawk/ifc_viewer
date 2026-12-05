//! Emplacements de la palette de création pour les tracés : terrain (type, cote NGF) et
//! polyligne (type de trait).
use super::*;

impl Application {
    /// Emplacement « sélecteur » du terrain : type de terrain (couches sous la surface).
    pub(crate) fn selecteur_terrain(&mut self, ui: &mut egui::Ui) {
        let Some((p, _)) = &self.natif else { return };
        let types = p.types_terrains_disponibles();
        let courant = self.dessin2d.terrain_type.clone().filter(|id| types.iter().any(|t| &t.id == id)).unwrap_or_else(|| types[0].id.clone());
        let choix = crate::zones::communes::selecteur_type_terrain(ui, p, Some(&courant), 1);
        if let Some(t) = choix.modifier {
            // même éditeur que les types de murs
            self.ruban_edition.ouvrir_editeur_type_terrain(p, &t);
        } else if let Some(source) = choix.dupliquer {
            let mut q = p.clone();
            if let Some(id) = crate::zones::communes::dupliquer_type_terrain(&mut q, &source) {
                match self.appliquer_projet(q) {
                    Ok(()) => self.dessin2d.terrain_type = Some(id),
                    Err(e) => self.error = Some(e),
                }
            }
        } else if let Some(id) = choix.choisi {
            // type par défaut : inscrit dans le projet à la création du terrain
            self.dessin2d.terrain_type = Some(id);
        }
    }

    /// Emplacement « paramètres » du terrain : cote NGF donnée aux prochains points, sur
    /// une ligne comme la base d'un mur : référence (NGF ou un niveau) puis valeur (cote
    /// NGF ou décalage au-dessus du niveau). Le terrain garde des cotes NGF.
    pub(crate) fn parametres_terrain(&mut self, ui: &mut egui::Ui) {
        crate::zones::palette_creation::titre_parametres(ui, "Terrain");
        let Some((p, _)) = &self.natif else { return };
        let d = &mut self.dessin2d;
        if d.terrain_niveau.as_ref().is_some_and(|id| p.niveau(id).is_none()) {
            d.terrain_niveau = None;
        }
        // cote NGF du niveau de référence (0 : la cote NGF elle-même)
        let reference = d.terrain_niveau.as_ref().and_then(|id| p.niveau(id)).map_or(0.0, |n| p.ngf() + n.altitude);
        egui::Grid::new("parametres_terrain").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
            ui.label("Cote des points");
            ui.horizontal(|ui| {
                let texte = d.terrain_niveau.as_ref().and_then(|id| p.niveau(id)).map_or("Cote NGF", |n| n.nom.as_str());
                egui::ComboBox::from_id_salt("terrain_reference").width(crate::zones::proprietes::largeur_niveau(ui)).truncate().selected_text(texte).show_ui(ui, |ui| {
                    ui.selectable_value(&mut d.terrain_niveau, None, "Cote NGF");
                    for n in &p.niveaux {
                        ui.selectable_value(&mut d.terrain_niveau, Some(n.id.clone()), &n.nom);
                    }
                });
                let mut valeur = d.terrain_altitude - reference;
                let info = if d.terrain_niveau.is_some() { "Décalage au-dessus du niveau (le terrain garde des cotes NGF)" } else { "Cote NGF des prochains points" };
                if ui.add(egui::DragValue::new(&mut valeur).speed(10.0).dimensions()).on_hover_text(info).changed() {
                    d.terrain_altitude = reference + valeur;
                }
            });
            ui.end_row();
        });
    }

    /// Polyligne, spline, cercle : type de trait du tracé créé (chaque segment d'une
    /// polyligne se change ensuite dans Modifier).
    pub(crate) fn selecteur_trait_creation(&mut self, ui: &mut egui::Ui) {
        let Some((projet, _)) = &self.natif else { return };
        if !projet.types_traits.iter().any(|t| t.id == self.dessin2d.trait_creation) {
            self.dessin2d.trait_creation.clear();
        }
        let objet = match self.ruban_edition.outil() {
            Some(crate::zones::ruban::Outil::Spline) => "Spline",
            Some(crate::zones::ruban::Outil::Cercle) => "Cercle",
            _ => "Polyligne",
        };
        if let Some(id) = crate::outils::annoter::types_traits::selecteur_type_trait(ui, Some(&self.dessin2d.trait_creation), projet, objet) {
            self.dessin2d.trait_creation = id;
        }
    }
}
