//! Panneau des propriétés de la sélection native.
use crate::*;

/// Talus d'une arête de terre-plein : pente en % (0 : sans talus) puis case Remblayer
/// (deux cellules). Retourne vrai si l'arête a changé.
/// Largeur d'une liste de niveaux suivie, sur la même ligne, de son décalage : le
/// champ du décalage (~76 px) reste visible quand la colonne des libellés est large.
pub(crate) fn largeur_niveau(ui: &egui::Ui) -> f32 {
    (ui.available_width() - 80.0).clamp(48.0, 110.0)
}

/// Coordonnées sur une ligne, chaque champ préfixé de son axe (X, Y, Z) et réglé par
/// `reglage` (unité, pas) ; réponse réunie des champs (modifié, glissement fini…).
pub(crate) fn coordonnees<'a>(ui: &mut egui::Ui, valeurs: impl IntoIterator<Item = &'a mut f64>, reglage: impl Fn(egui::DragValue<'a>) -> egui::DragValue<'a>) -> egui::Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let mut reponse: Option<egui::Response> = None;
        for (v, axe) in valeurs.into_iter().zip(["X ", "Y ", "Z "]) {
            let r = ui.add(reglage(egui::DragValue::new(v).prefix(axe)));
            reponse = Some(match reponse { Some(t) => t.union(r), None => r });
        }
        reponse
    })
    .inner
    .unwrap_or_else(|| ui.label(""))
}

pub(crate) fn champs_talus(ui: &mut egui::Ui, d: &mut modele::Dalle, c: usize, k: usize) -> bool {
    use modele::elements::terre_plein as tp;
    let mut change = false;
    let mut talus = d.pente(c, k);
    let mut pourcent = talus.map_or(0.0, |deg| tp::rapport(deg) * 100.0);
    let champ = egui::DragValue::new(&mut pourcent).speed(1.0).range(0.0..=5000.0)
        .custom_formatter(|v, _| if v < 0.5 { "Sans talus".into() } else { format!("{} %", (v * 10.0).round() / 10.0) })
        .custom_parser(|s| if s.trim().to_lowercase().starts_with("sans") { Some(0.0) } else { s.trim().trim_end_matches('%').trim().replace(',', ".").parse().ok() });
    if ui.add_sized([86.0, 20.0], champ).on_hover_text("Pente du talus en % (hauteur / base : 100 % = 1/1, 67 % = 2/3, 50 % = 1/2). 0 : sans talus, paroi verticale.").changed() {
        talus = (pourcent >= 0.5).then(|| tp::angle(pourcent / 100.0));
    }
    let mut oui = talus.is_some() && d.remblaye(c, k);
    if ui.add_enabled(talus.is_some(), egui::Checkbox::new(&mut oui, "Remblayer"))
        .on_hover_text("En déblai : la fouille talutée de cette arête est rebouchée jusqu'à l'arête du terre-plein, du fond de fouille au terrain naturel")
        .changed()
    {
        d.definir_remblai(c, k, oui);
        change = true;
    }
    if talus != d.pente(c, k) {
        d.definir_pente(c, k, talus);
        if talus.is_none() { d.definir_remblai(c, k, false); }
        change = true;
    }
    change
}

impl Application {
    pub(crate) fn proprietes_natif(&mut self, ui: &mut egui::Ui, id: Id) -> Option<modele::Projet> {
        use modele::Haut;
        let mut pente_defaut = self.pente_defaut;
        let (projet, _) = self.natif.as_ref()?;
        let mut nouveau: Option<modele::Projet> = None;
        let mut selection: Option<Id> = None;
        // remblai d'un terre-plein : volume, et type de terrain (matériau, poché)
        if let Some(d) = projet.dalles.iter().find(|d| modele::identifiants::id_natif("remblai", &d.id) == id) {
            let actuel = projet.type_remblai(d);
            let types = projet.types_terrains_disponibles();
            let mut choisi = actuel.id.clone();
            ui.label(RichText::new("Remblai").strong());
            egui::Grid::new("remblai_terre_plein").num_columns(2).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                ui.label("Terre-plein");
                if ui.link(&d.nom).on_hover_text("Sélectionner le terre-plein : talus et remblai de ses arêtes").clicked() {
                    selection = Some(modele::identifiants::id_natif("dalle", &d.id));
                }
                ui.end_row();
                ui.label("Type").on_hover_text("Type de terrain du remblai : son matériau donne la couleur et le poché");
                egui::ComboBox::from_id_salt("type_remblai").width(150.0).truncate().selected_text(&actuel.nom).show_ui(ui, |ui| {
                    if types.iter().all(|t| t.id != actuel.id) { ui.selectable_value(&mut choisi, actuel.id.clone(), &actuel.nom); }
                    for t in &types { ui.selectable_value(&mut choisi, t.id.clone(), &t.nom); }
                });
                ui.end_row();
                ui.label("Matériau");
                ui.label(actuel.materiau.as_deref().unwrap_or("Remblai"));
                ui.end_row();
                if let Some(r) = modele::elements::terre_plein::remblai(projet, d) {
                    ui.label("Volume").on_hover_text("Remblai entre le terrain naturel et le terre-plein prolongé par ses talus, et fouilles rebouchées");
                    ui.label(format!("{:.2} m³", r.volume / 1e9));
                    ui.end_row();
                    if r.rebouchage > 0.0 {
                        ui.label("  dont fouilles rebouchées").on_hover_text("Arêtes cochées Remblayer : du fond de fouille au terrain naturel");
                        ui.label(format!("{:.2} m³", r.rebouchage / 1e9));
                        ui.end_row();
                        ui.label("  dont sous la plate-forme");
                        ui.label(format!("{:.2} m³", (r.volume - r.rebouchage) / 1e9));
                        ui.end_row();
                    }
                    ui.label("Déblai").on_hover_text("Volume du terrain naturel au-dessus du fond de forme et des talus");
                    ui.label(format!("{:.2} m³", r.deblai / 1e9));
                    ui.end_row();
                }
            });
            ui.separator();
            if choisi != actuel.id {
                let mut p = projet.clone();
                p.fixer_types_terrains();
                if let Some(x) = p.dalles.iter_mut().find(|x| x.id == d.id) { x.type_remblai = Some(choisi); }
                nouveau = Some(p);
            }
            if let Some(sel) = selection {
                self.select(Some(sel), true);
            }
            return nouveau;
        }
        if let Some(a) = projet.assemblages.iter().find(|a| modele::identifiants::id_natif("assemblage", &a.id) == id) {
            // le nom est dans la grille (Nom) et le type dans le sélecteur : pas de titre
            let couches = projet.couches_assemblage(&a.id);
            egui::Grid::new("assemblage_identite").num_columns(2).striped(true).show(ui,|ui| {
                if let Some(m)=couches.first() {
                    ui.label("Niveau de base");ui.label(projet.niveau(&m.niveau).map_or("",|n|n.nom.as_str()));ui.end_row();
                    ui.label("Contrainte haute");
                    ui.label(match &m.haut {Haut::Libre{hauteur}=>modele::unite::unite().afficher(*hauteur),Haut::Niveau{niveau,..}=>projet.niveau(niveau).map_or_else(||niveau.clone(),|n|n.nom.clone())});ui.end_row();
                }
                ui.label("Nom");ui.label(&a.nom);ui.end_row();
                if let Some((axe,_))=projet.trajectoire_justification(&a.id) {ui.label("Longueur");ui.label(modele::unite::unite().afficher(crate::saisie::cotes_murs::longueur_mur_affichable(axe.longueur())));ui.end_row();}
                let volume:f64=couches.iter().filter_map(|m|projet.volume_mur(m)).sum();
                ui.label("Volume");ui.label(format!("{:.3} m³",volume/1e9));ui.end_row();
                let ossature:f64=couches.iter().map(|m|modele::murs::ossature::lineaire_mur(projet,m)).sum();
                if ossature>0.0 {ui.label("Ossature").on_hover_text("Longueur cumulée des montants, lisses, linteaux et appuis");ui.label(format!("{:.1} m",ossature/1000.0));ui.end_row();}
            });
            // le plan des couches est dans le sélecteur de type, juste au-dessus
            egui::Grid::new("couches_assemblage").num_columns(4).striped(true).spacing([8.0, 3.0]).show(ui, |ui| {
                for m in &couches {
                    let c = projet.type_mur(&m.type_mur).and_then(|t| t.couches.first());
                    let nom = c.and_then(|c| c.materiau.clone()).unwrap_or_else(|| m.nom.clone());
                    if ui.link(nom).clicked() {
                        selection = Some(modele::identifiants::id_natif("mur", &m.id));
                    }
                    ui.label(modele::unite::unite().afficher(c.map_or(0.0, |c| c.epaisseur)));
                    ui.label(projet.bas_haut(m).map_or(String::new(), |(b, h)| format!("h {:.0}", h - b)));
                    ui.label(RichText::new(m.phase.as_deref().unwrap_or("")).weak());
                    ui.end_row();
                }
            });
            ui.separator();
        } else if let Some(mur) = projet.murs.iter().find(|m| modele::identifiants::id_natif("mur", &m.id) == id) {
            let mut m = mur.clone();
            let epaisseur = projet.type_mur(&m.type_mur).map_or(0.0, |t| t.epaisseur());
            let materiau = projet.type_mur(&m.type_mur).and_then(|t| (t.couches.len() == 1).then(|| t.couches[0].materiau.clone()).flatten());
            let assemblage = m.assemblage.as_ref().and_then(|a| projet.assemblage(a));
            // mur seul : son nom est dans la grille ; une couche dit de quel mur elle fait partie
            match (assemblage, &materiau) {
                (Some(a), Some(x)) => { ui.label(RichText::new(format!("Couche · {x} · de {}", a.nom)).strong()); }
                (Some(a), None) => { ui.label(RichText::new(format!("Couche de {}", a.nom)).strong()); }
                (None, _) => {}
            }
            let mut change = false;
            egui::Grid::new("mur_natif_proprietes").num_columns(2).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                let niveaux: Vec<(String, String)> = projet.niveaux.iter().map(|n| (n.id.clone(), n.nom.clone())).collect();
                let nom_niveau = |id: &str| niveaux.iter().find(|n| n.0 == id).map_or(id.to_string(), |n| n.1.clone());
                ui.label("Niveau de base");
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("mur_niveau").width(90.0).truncate().selected_text(nom_niveau(&m.niveau)).show_ui(ui, |ui| {
                        for (nid, nom) in &niveaux {
                            change |= ui.selectable_value(&mut m.niveau, nid.clone(), nom).changed();
                        }
                    });
                    change |= ui.add(egui::DragValue::new(&mut m.decalage_bas).speed(10.0).dimensions()).on_hover_text("Décalage de la base par rapport au niveau").changed();
                });
                ui.end_row();
                ui.label("Contrainte haute");
                let libre = matches!(m.haut, Haut::Libre { .. });
                let texte = match &m.haut { Haut::Libre { .. } => "Libre".to_string(), Haut::Niveau { niveau, .. } => nom_niveau(niveau) };
                let (bas, haut) = projet.bas_haut(&m).unwrap_or((0.0, 2800.0));
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("mur_haut").width(90.0).truncate().selected_text(texte).show_ui(ui, |ui| {
                        if ui.selectable_label(libre, "Libre (hauteur)").clicked() && !libre {
                            m.haut = Haut::Libre { hauteur: haut - bas };
                            change = true;
                        }
                        for (nid, nom) in &niveaux {
                            let actif = matches!(&m.haut, Haut::Niveau { niveau, .. } if niveau == nid);
                            if ui.selectable_label(actif, nom).clicked() && !actif {
                                m.haut = Haut::Niveau { niveau: nid.clone(), decalage: 0.0 };
                                change = true;
                            }
                        }
                    });
                    match &mut m.haut {
                        Haut::Libre { hauteur } => {
                            change |= ui.add(egui::DragValue::new(hauteur).speed(10.0).range(1.0..=f64::MAX).dimensions()).on_hover_text("Hauteur du mur").changed();
                        }
                        Haut::Niveau { decalage, .. } => {
                            change |= ui.add(egui::DragValue::new(decalage).speed(10.0).dimensions()).on_hover_text("Décalage du haut par rapport au niveau").changed();
                        }
                    }
                });
                ui.end_row();
                ui.label("Nom");ui.label(&m.nom);ui.end_row();
                let longueur=projet.trajectoire_justification(m.assemblage.as_deref().unwrap_or(&m.id)).map_or_else(||m.axe.longueur(),|(axe,_)|axe.longueur());
                for (nom, valeur) in [
                    ("Longueur", modele::unite::unite().afficher(crate::saisie::cotes_murs::longueur_mur_affichable(longueur))),
                    ("Hauteur résultante", modele::unite::unite().afficher(haut - bas)),
                    ("Épaisseur", modele::unite::unite().afficher(epaisseur)),
                    ("Volume", format!("{:.3} m³", projet.volume_mur(&m).unwrap_or(0.0) / 1e9)),
                ] {
                    ui.label(nom);
                    ui.label(valeur);
                    ui.end_row();
                }
            });
            if change {
                let mut p = projet.clone();
                if let Some(x) = p.murs.iter_mut().find(|x| x.id == m.id) {
                    *x = m.clone();
                }
                match p.bas_haut(&m) {
                    Some((b, h)) if h > b => nouveau = Some(p),
                    _ => self.error = Some("La limite haute du mur doit être au-dessus de sa limite basse.".into()),
                }
            }
            ui.separator();
        } else if let Some(e) = projet.importes.iter().find(|e| modele::identifiants::id_natif("importe", &e.id)==id) {
            ui.heading(&e.nom); ui.label(&e.categorie); ui.label("Géométrie importée"); ui.label(&e.raison);
            if let Some(n)=e.niveau.as_ref().and_then(|n|projet.niveau(n)) { ui.label(format!("Niveau : {}",n.nom)); }
            if let Some(o)=&e.origine { ui.label(format!("Source : {} · {}",o.source,o.id)); if let Some(g)=&o.guid {ui.label(g);} }
            crate::zones::donnees_importees::afficher(ui, &e.id, &e.donnees);
        } else if let Some(o) = projet.ouvertures.iter().find(|o| modele::identifiants::id_natif("ouverture", &o.id)==id) {
            let mut o=o.clone(); let mut change=false;
            ui.heading(&o.nom);
            for (nom,v) in [("Abscisse",&mut o.abscisse),("Largeur",&mut o.largeur),("Hauteur",&mut o.hauteur),("Allège",&mut o.allege)] {
                ui.horizontal(|ui| { ui.label(nom); change|=ui.add_enabled(o.representation.is_none() || matches!(nom,"Abscisse"|"Allège"),egui::DragValue::new(v).dimensions().speed(10.0)).changed(); });
            }
            // paramètres d'occurrence de la famille : propres à cette ouverture
            if let Some(f) = o.type_ouverture.as_ref().and_then(|t| projet.types_ouvertures.iter().find(|x| &x.id == t)).map(|t| &t.modele) {
                use modele::famille::modelee::{GenreParametre, Portee};
                let occurrences: Vec<&modele::famille::modelee::Parametre> = f.parametres.iter().filter(|p| p.portee == Portee::Occurrence).collect();
                if !occurrences.is_empty() {
                    let e = modele::volumes::solides::hote(projet, &o.mur).map_or(200.0, |h| h.1);
                    let surcharges = projet.surcharges(&o);
                    let r = f.resoudre_occurrence(o.largeur, o.hauteur, e, &surcharges, &o.materiaux);
                    ui.label(RichText::new("Paramètres d'occurrence").strong());
                    for p in occurrences {
                        let nom = p.nom.as_str();
                        ui.horizontal(|ui| {
                            ui.label(nom);
                            match p.genre {
                                GenreParametre::OuiNon => {
                                    let mut oui = r.valeurs.get(nom).is_none_or(|v| v.abs() > 1e-9);
                                    if ui.checkbox(&mut oui, "").changed() {
                                        o.valeurs.insert(nom.to_string(), if oui { 1.0 } else { 0.0 });
                                        change = true;
                                    }
                                }
                                GenreParametre::Materiau => {
                                    let mut m = r.materiaux.get(nom).cloned().unwrap_or_default();
                                    let avant = m.clone();
                                    egui::ComboBox::from_id_salt(("materiau_occurrence", nom)).width(140.0).selected_text(if m.is_empty() { "(rôle)" } else { m.as_str() }).show_ui(ui, |ui| {
                                        ui.selectable_value(&mut m, String::new(), "(couleur du rôle)");
                                        for x in &projet.materiaux {
                                            ui.selectable_value(&mut m, x.nom.clone(), &x.nom);
                                        }
                                    });
                                    if m != avant {
                                        o.materiaux.insert(nom.to_string(), m);
                                        change = true;
                                    }
                                }
                                // texte : paramètre de type, jamais d'occurrence
                                GenreParametre::Texte => {}
                                GenreParametre::Longueur => {
                                    let mut v = r.valeurs.get(nom).copied().unwrap_or(0.0);
                                    if ui.add(egui::DragValue::new(&mut v).dimensions().speed(5.0)).changed() {
                                        o.valeurs.insert(nom.to_string(), v);
                                        change = true;
                                    }
                                }
                            }
                            if (o.valeurs.contains_key(nom) || o.materiaux.contains_key(nom)) && ui.small_button("Défaut").on_hover_text("Reprendre la valeur de la famille").clicked() {
                                o.valeurs.remove(nom);
                                o.materiaux.remove(nom);
                                change = true;
                            }
                        });
                    }
                }
            }
            if o.type_ouverture.as_ref().and_then(|t| projet.types_ouvertures.iter().find(|x| &x.id == t)).is_some() {
                ui.horizontal(|ui| {
                    change |= ui.checkbox(&mut o.retournee, "Retourner").on_hover_text("Échange intérieur et extérieur : sens d'ouverture").changed();
                    change |= ui.checkbox(&mut o.inversee, "Inverser").on_hover_text("Échange gauche et droite : main de la porte").changed();
                });
            }
            if o.representation.is_some() && ui.button("Remplacer la menuiserie importée par un cadre paramétrique").clicked() {o.representation=None;change=true;}
            if change {
                if o.representation.is_some() { ui.label("La menuiserie importée est conservée ; sa forme n'est pas paramétrique."); }
                let mut p=projet.clone(); if let Some(x)=p.ouvertures.iter_mut().find(|x|x.id==o.id) {*x=o.clone(); nouveau=Some(p);}
            }
        } else if let Some(e) = projet.escaliers.iter().find(|e| modele::identifiants::id_natif("escalier", &e.id) == id) {
            let mut e = e.clone();
            let mut change = false;
            ui.label(RichText::new(format!("Escalier · {}", e.nom)).strong());
            egui::Grid::new("proprietes_escalier").num_columns(2).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                ui.label("Nom");
                change |= ui.text_edit_singleline(&mut e.nom).lost_focus();
                ui.end_row();
                let nom_niveau = |id: &str| projet.niveau(id).map_or(String::new(), |n| n.nom.clone());
                ui.label("Niveau de base");
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("escalier_niveau").width(largeur_niveau(ui)).truncate().selected_text(nom_niveau(&e.niveau)).show_ui(ui, |ui| {
                        for n in &projet.niveaux {
                            change |= ui.selectable_value(&mut e.niveau, n.id.clone(), &n.nom).changed();
                        }
                    });
                    change |= ui.add(egui::DragValue::new(&mut e.decalage_bas).dimensions().speed(5.0)).on_hover_text("Décalage de la base par rapport au niveau").changed();
                });
                ui.end_row();
                ui.label("Niveau d'arrivée");
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("escalier_haut").width(largeur_niveau(ui)).truncate().selected_text(e.niveau_haut.as_deref().map_or("Libre".to_string(), nom_niveau)).show_ui(ui, |ui| {
                        change |= ui.selectable_value(&mut e.niveau_haut, None, "Hauteur libre").changed();
                        for n in &projet.niveaux {
                            change |= ui.selectable_value(&mut e.niveau_haut, Some(n.id.clone()), &n.nom).changed();
                        }
                    });
                    if e.niveau_haut.is_none() {
                        change |= ui.add(egui::DragValue::new(&mut e.hauteur).dimensions().speed(5.0)).on_hover_text("Hauteur libre").changed();
                    } else {
                        change |= ui.add(egui::DragValue::new(&mut e.decalage_haut).dimensions().speed(5.0)).on_hover_text("Décalage de l'arrivée par rapport au niveau").changed();
                    }
                });
                ui.end_row();
                ui.label("Usage");
                egui::ComboBox::from_id_salt("proprietes_usage_escalier").selected_text(e.usage.nom()).show_ui(ui, |ui| {
                    for u in modele::elements::escalier_usage::UsageEscalier::CHOIX {
                        change |= ui.selectable_value(&mut e.usage, u, u.nom()).changed();
                    }
                }).response.on_hover_text("Ligne de foulée des escaliers balancés (0,50 m de la rive intérieure, 0,60 m en ERP) et limites contrôlées");
                ui.end_row();
                ui.label("Sous-face");
                change |= crate::outils::modeliser::escalier::choix_sous_face_escalier(ui, "proprietes_sous_face", &mut e.sous_face);
                ui.end_row();
                for (nom, v, actif) in [("Largeur", &mut e.largeur, true), ("Hauteur de marche visée", &mut e.hauteur_marche, true), ("Paillasse", &mut e.paillasse, true)] {
                    ui.label(nom);
                    change |= ui.add_enabled(actif, egui::DragValue::new(v).dimensions().speed(5.0)).changed();
                    ui.end_row();
                }
            });
            // caractéristiques calculées et confort (Blondel)
            match e.calcul(projet) {
                Ok(c) => {
                    let u = modele::unite::unite();
                    ui.label(format!("{} contremarches de {} · giron {} · {} palier(s)", c.contremarches, u.afficher(c.h), u.afficher(c.giron), c.paliers));
                    let texte = format!("Blondel 2h + g = {}", u.afficher(c.blondel));
                    let ecarts = c.ecarts();
                    if ecarts.is_empty() { ui.label(texte); } else { ui.colored_label(Color32::from_rgb(200, 120, 20), format!("{texte}\n{} : {}", c.usage.nom(), ecarts.join(" ; "))); }
                }
                Err(x) => { ui.colored_label(Color32::from_rgb(200, 40, 40), x); }
            }
            if change {
                let mut p = projet.clone();
                let id = e.id.clone();
                if let Some(x) = p.escaliers.iter_mut().find(|x| x.id == id) {
                    *x = e;
                    nouveau = Some(p);
                }
            }
        } else if let Some(m) = projet.modenatures.iter().find(|m| modele::identifiants::id_natif("modenature", &m.id) == id) {
            nouveau = crate::zones::proprietes_modenature::proprietes(ui, projet, m);
        } else if let Some(g) = projet.garde_corps.iter().find(|g| modele::identifiants::id_natif("garde_corps", &g.id) == id) {
            let mut g = g.clone();
            let mut change = false;
            ui.label(RichText::new(format!("Garde-corps · {}", g.nom)).strong());
            egui::Grid::new("proprietes_garde_corps").num_columns(2).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                ui.label("Nom");
                change |= ui.text_edit_singleline(&mut g.nom).lost_focus();
                ui.end_row();
                // garde-corps typé : hauteur et remplissage viennent du type (Propriétés du type)
                let libre = g.type_garde_corps.is_none();
                ui.label("Hauteur");
                change |= ui.add_enabled(libre, egui::DragValue::new(&mut g.hauteur).dimensions().speed(5.0)).changed();
                ui.end_row();
                ui.label("Remplissage");
                ui.add_enabled_ui(libre, |ui| {
                    egui::ComboBox::from_id_salt("garde_corps_remplissage").selected_text(g.remplissage.nom()).show_ui(ui, |ui| {
                        for r in modele::Remplissage::TOUS {
                            change |= ui.selectable_value(&mut g.remplissage, r, r.nom()).changed();
                        }
                    });
                });
                ui.end_row();
                if g.hote.is_some() {
                    ui.label("Décalage");
                    change |= ui.add(egui::DragValue::new(&mut g.decalage).dimensions().speed(5.0)).on_hover_text("Au-dessus de l'hôte").changed();
                } else {
                    // sans hôte : niveau et décalage sur une ligne, comme la base d'un mur
                    ui.label("Niveau");
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("garde_corps_niveau").width(largeur_niveau(ui)).truncate()
                            .selected_text(projet.niveau(&g.niveau).map_or(g.niveau.clone(), |n| n.nom.clone()))
                            .show_ui(ui, |ui| {
                                for n in &projet.niveaux {
                                    change |= ui.selectable_value(&mut g.niveau, n.id.clone(), &n.nom).changed();
                                }
                            });
                        change |= ui.add(egui::DragValue::new(&mut g.decalage).dimensions().speed(5.0)).on_hover_text("Au-dessus du niveau").changed();
                    });
                }
                ui.end_row();
                change |= crate::zones::proprietes_garde_corps::champs_hote(ui, projet, &mut g);
            });
            ui.label(RichText::new(format!("Longueur {}", modele::unite::unite().afficher(g.longueur()))).weak());
            if change {
                let mut p = projet.clone();
                let id = g.id.clone();
                if let Some(x) = p.garde_corps.iter_mut().find(|x| x.id == id) {
                    *x = g;
                    nouveau = Some(p);
                }
            }
        } else {
            let dalle = projet.dalles.iter().find(|d| modele::identifiants::id_natif("dalle", &d.id) == id)?;
            let mut d = dalle.clone();
            let t = projet.type_dalle(&d.type_dalle);
            ui.label(RichText::new(format!("{} · {}", d.sorte.nom(), t.map_or("", |t| t.nom.as_str()))).strong());
            if let Some(t) = t {
                for c in &t.couches {
                    ui.horizontal(|ui| {
                        let [r, g, b] = c.materiau.as_ref().and_then(|n| projet.materiau(n)).map_or([200, 200, 196], |m| m.couleur);
                        let (q, _) = ui.allocate_exact_size(egui::vec2(16.0, 12.0), Sense::hover());
                        ui.painter().rect_filled(q, 0.0, Color32::from_rgb(r, g, b));
                        ui.label(RichText::new(format!("{} · {}", c.materiau.as_deref().unwrap_or("Couche"), modele::unite::unite().afficher(c.epaisseur))).small());
                    });
                }
            }
            let mut change = false;
            egui::Grid::new("dalle_natif_proprietes").num_columns(2).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                // niveau et décalage sur une ligne, comme la base d'un mur
                ui.label("Niveau");
                let nom = projet.niveau(&d.niveau).map_or(d.niveau.clone(), |n| n.nom.clone());
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("dalle_niveau").width(largeur_niveau(ui)).truncate().selected_text(nom).show_ui(ui, |ui| {
                        for n in &projet.niveaux {
                            change |= ui.selectable_value(&mut d.niveau, n.id.clone(), &n.nom).changed();
                        }
                    });
                    let info = match d.sorte {
                        modele::SorteDalle::Plafond => "Hauteur de la sous-face au-dessus du niveau",
                        modele::SorteDalle::Toiture => "Décalage à l’égout par rapport au niveau",
                        _ => "Décalage du dessus par rapport au niveau",
                    };
                    change |= ui.add(egui::DragValue::new(&mut d.decalage).speed(10.0).dimensions()).on_hover_text(info).changed();
                });
                ui.end_row();
                // le terre-plein est un élément à part : pas de changement de sorte
                if !d.sorte.talus() {
                    ui.label("Sorte");
                    egui::ComboBox::from_id_salt("dalle_sorte").width(150.0).selected_text(d.sorte.nom()).show_ui(ui, |ui| {
                        for s in modele::SorteDalle::TOUTES.into_iter().filter(|s| !s.talus()) {
                            change |= ui.selectable_value(&mut d.sorte, s, s.nom()).changed();
                        }
                    })
                    .response
                    .on_hover_text("Change la référence d’altitude : dessus, sous-face du plafond ou égout de la toiture");
                    ui.end_row();
                }
                if d.sorte.talus() {
                    // altitude NGF du dessus : niveau + décalage + cote NGF de l'origine
                    let alt = projet.niveau(&d.niveau).map_or(0.0, |n| n.altitude);
                    let mut ngf = projet.ngf() + alt + d.decalage;
                    ui.label("Altitude NGF (dessus)").on_hover_text("Cote NGF du dessus du terre-plein ; modifie le décalage par rapport au niveau");
                    if ui.add(egui::DragValue::new(&mut ngf).speed(10.0).dimensions()).changed() {
                        d.decalage = ngf - projet.ngf() - alt;
                        change = true;
                    }
                    ui.end_row();
                    ui.label("Terrain").on_hover_text("Terrain naturel sur lequel le terre-plein se cale et qu'il creuse. Tous : chaque point prend le plus haut des terrains qui le portent.");
                    let nom = |id: &Option<String>| id.as_ref().map_or("Tous les terrains".to_string(), |id| projet.terrains.iter().find(|t| &t.id == id).map_or(id.clone(), |t| t.nom.clone()));
                    egui::ComboBox::from_id_salt("terre_plein_terrain").width(150.0).truncate().selected_text(nom(&d.terrain)).show_ui(ui, |ui| {
                        change |= ui.selectable_value(&mut d.terrain, None, "Tous les terrains").changed();
                        for t in &projet.terrains {
                            change |= ui.selectable_value(&mut d.terrain, Some(t.id.clone()), &t.nom).changed();
                        }
                    });
                    ui.end_row();
                    ui.label("Départ des talus");
                    change |= ui.checkbox(&mut d.talus_dessus, "Arête du dessus")
                        .on_hover_text("Coché : les talus partent de l'arête du dessus, le remblai (ou le terrain en déblai) couvre la tranche du terre-plein. Décoché : ils partent de la sous-face.")
                        .changed();
                    ui.end_row();
                    let aretes: Vec<(usize, usize)> = (0..d.contours.len()).flat_map(|c| (0..d.contours[c].len()).map(move |k| (c, k))).filter(|&(c, k)| d.pente(c, k).is_some()).collect();
                    let mut tout = !aretes.is_empty() && aretes.iter().all(|&(c, k)| d.remblaye(c, k));
                    ui.label("Remblayer");
                    if ui.add_enabled(!aretes.is_empty(), egui::Checkbox::new(&mut tout, "Toutes les arêtes"))
                        .on_hover_text("En déblai : les fouilles talutées sont rebouchées jusqu'à l'arête du terre-plein, du fond de fouille au terrain naturel. Se règle aussi arête par arête ci-dessous.")
                        .changed()
                    {
                        for (c, k) in aretes { d.definir_remblai(c, k, tout); }
                        change = true;
                    }
                    ui.end_row();
                }
                let aire = modele::volumes::geometrie::aire_pair_impair(&d.contours);
                for (nom, valeur) in [
                    ("Aire", format!("{:.2} m²", aire / 1e6)),
                    ("Épaisseur", modele::unite::unite().afficher(t.map_or(0.0, |t| t.epaisseur()))),
                    ("Volume", format!("{:.3} m³", projet.volume_dalle(&d).unwrap_or(0.0) / 1e9)),
                ] {
                    ui.label(nom);
                    ui.label(valeur);
                    ui.end_row();
                }
                if dalle.sorte.talus() {
                    ui.label("Remblai").on_hover_text("Volume entre le terrain naturel et la sous-face du terre-plein prolongée par ses talus, et fouilles rebouchées. Le remblai se sélectionne dans la vue pour changer son type.");
                    match modele::elements::terre_plein::remblai(projet, dalle).filter(|r| !r.tris.is_empty() || r.volume > 0.0 || r.deblai > 0.0) {
                        Some(r) => {
                            if r.hors_terrain {
                                ui.label(RichText::new("Hors du terrain").color(ui.visuals().warn_fg_color))
                                    .on_hover_text("La plate-forme ou ses talus sortent du terrain naturel : remblai et déblai n'y sont pas comptés. Étendre le terrain ou choisir le terrain de référence.");
                                ui.end_row();
                                ui.label("");
                            }
                            ui.label(format!("{:.2} m³", r.volume / 1e9));
                            ui.end_row();
                            if r.rebouchage > 0.0 {
                                ui.label("  dont fouilles rebouchées");
                                ui.label(format!("{:.2} m³", r.rebouchage / 1e9));
                                ui.end_row();
                            }
                            ui.label("Déblai").on_hover_text("Volume du terrain naturel au-dessus du fond de forme (sous-face du terre-plein) et de ses talus");
                            ui.label(format!("{:.2} m³", r.deblai / 1e9))
                        }
                        None => ui.label(RichText::new("Aucun terrain sous le terre-plein").weak()),
                    };
                    ui.end_row();
                }
            });
            if d.sorte.talus() {
                ui.add_space(4.0);
                ui.label(RichText::new("Talus des arêtes").strong())
                    .on_hover_text("Pente du talus de chaque arête en % (hauteur / base : 100 % = 1/1, 67 % = 2/3, 50 % = 1/2) ; 0 : sans talus (paroi verticale). Remblayer : la fouille de l'arête est rebouchée jusqu'à l'arête. Aussi par ses repères dans la vue.");
                egui::Grid::new("terre_plein_talus").num_columns(3).striped(true).spacing([8.0, 3.0]).show(ui, |ui| {
                    for c in 0..d.contours.len() {
                        let n = d.contours[c].len();
                        for k in 0..n {
                            let (a, b) = (d.contours[c][k], d.contours[c][(k + 1) % n]);
                            let nom = if d.contours.len() > 1 { format!("{}.{}", c + 1, k + 1) } else { format!("{}", k + 1) };
                            ui.label(format!("Arête {nom} · {}", modele::unite::unite().afficher((b[0] - a[0]).hypot(b[1] - a[1]).round())));
                            change |= champs_talus(ui, &mut d, c, k);
                            ui.end_row();
                        }
                    }
                });
            }
            if d.sorte.pente_possible() {
                ui.add_space(4.0);
                ui.label(RichText::new("Arêtes").strong())
                    .on_hover_text("Une arête cochée définit une pente : le versant monte depuis elle vers l'intérieur. Aussi en cliquant ses repères dans la vue.");
                egui::Grid::new("dalle_aretes").num_columns(3).striped(true).spacing([8.0, 3.0]).show(ui, |ui| {
                    for c in 0..d.contours.len() {
                        let n = d.contours[c].len();
                        for k in 0..n {
                            let (a, b) = (d.contours[c][k], d.contours[c][(k + 1) % n]);
                            let nom = if d.contours.len() > 1 { format!("{}.{}", c + 1, k + 1) } else { format!("{}", k + 1) };
                            ui.label(format!("Arête {nom} · {}", modele::unite::unite().afficher((b[0] - a[0]).hypot(b[1] - a[1]).round())));
                            let mut pente = d.pente(c, k);
                            let mut oui = pente.is_some();
                            if ui.checkbox(&mut oui, "Pente").changed() {
                                pente = oui.then_some(pente_defaut);
                            }
                            match &mut pente {
                                Some(a) => {
                                    ui.add(egui::DragValue::new(a).speed(0.5).range(0.5..=85.0).max_decimals(1).suffix(" °"));
                                }
                                None => {
                                    ui.label("");
                                }
                            }
                            ui.end_row();
                            if pente != d.pente(c, k) {
                                if let Some(a) = pente { pente_defaut = a; }
                                d.definir_pente(c, k, pente);
                                change = true;
                            }
                        }
                    }
                });
            }
            if change {
                let mut p = projet.clone();
                if let Some(x) = p.dalles.iter_mut().find(|x| x.id == d.id) {
                    *x = d;
                }
                nouveau = Some(p);
            }
            ui.separator();
        }
        self.pente_defaut = pente_defaut;
        if let Some(sel) = selection {
            self.select(Some(sel), true);
        }
        nouveau
    }

}
