//! Escaliers et garde-corps : création, schéma, limites.
use crate::*;
use crate::outils::dessiner::dessin_plan::{champ_valeur, HautEscalier};
use commandes::Commande;
use glam::DVec2;

impl Application {
    pub(crate) fn escalier_du_trace(&self, trace: &[[f64; 2]]) -> Result<modele::Escalier, String> {
        use crate::zones::ruban::Outil;
        let (p, _) = self.natif.as_ref().ok_or("Aucun projet natif.")?;
        let (niveau, haut, hauteur, decalage_bas) = self.base_escalier().ok_or("Créez d'abord un niveau.")?;
        Ok(modele::Escalier {
            id: String::new(),
            nom: format!("Escalier {}", p.escaliers.len() + 1),
            niveau: niveau.clone(),
            niveau_haut: haut,
            decalage_bas,
            decalage_haut: self.dessin2d.esc_decalage_haut,
            hauteur,
            trace: self.trace_justifie(trace),
            largeur: self.ruban_edition.nombre_option(Outil::Escalier, 0),
            hauteur_marche: self.ruban_edition.nombre_option(Outil::Escalier, 1),
            paillasse: self.dessin2d.esc_paillasse.unwrap_or(150.0),
            sous_face: self.dessin2d.esc_sous_face,
            balance: self.dessin2d.esc_balance,
            usage: modele::elements::escalier_usage::UsageEscalier::depuis_nom(&self.ruban_edition.texte_option(Outil::Escalier, 2)),
        })
    }

    /// Crée l'escalier ; ses garde-corps se posent ensuite avec l'outil Garde-corps.
    pub(crate) fn creer_escalier(&mut self, trace: Vec<[f64; 2]>) -> Result<(), String> {
        let escalier = self.escalier_du_trace(&trace)?;
        self.executer_bim(Commande::Escalier { escalier })?;
        self.status = "Escalier créé — Ctrl+S pour enregistrer.".into();
        Ok(())
    }

    /// Garde-corps posés sur les côtés `cotes` de l'escalier `id`, à 50 mm du bord ; un
    /// côté qui en porte déjà un est passé.
    pub(crate) fn garde_corps_escalier(&mut self, id: &str, cotes: &[modele::elements::garde_corps_hote::CoteEscalier]) -> Result<(), String> {
        use modele::elements::garde_corps_hote::HoteGardeCorps;
        let (p, _) = self.natif.as_ref().ok_or("Aucun projet natif.")?;
        let libres: Vec<_> = cotes.iter().copied().filter(|c| !p.garde_corps.iter().any(|g| matches!(&g.hote, Some(HoteGardeCorps::Escalier { id: e, cote, .. }) if e == id && cote == c))).collect();
        if libres.is_empty() {
            return Err("Ce côté de l'escalier porte déjà un garde-corps.".into());
        }
        for cote in libres {
            self.creer_garde_corps(Vec::new(), Some(HoteGardeCorps::Escalier { id: id.into(), cote, retrait: 50.0 }))?;
        }
        Ok(())
    }

    /// Garde-corps tracé avec l'outil : hôte du genre choisi dans les paramètres, trouvé
    /// sous le milieu du premier segment.
    pub(crate) fn creer_garde_corps_trace(&mut self, trace: Vec<[f64; 2]>) -> Result<String, String> {
        use crate::zones::ruban::Outil;
        let genre = self.ruban_edition.texte_option(Outil::GardeCorps, 3);
        if genre == "Aucun" {
            return self.creer_garde_corps(trace, None);
        }
        let (p, _) = self.natif.as_ref().ok_or("Aucun projet natif.")?;
        let q = (DVec2::from_array(trace[0]) + DVec2::from_array(trace[1])) / 2.0;
        let niveau = self.niveau_trace();
        let hote = modele::elements::garde_corps_hote::HoteGardeCorps::trouver(p, &genre, q, niveau.as_deref())?;
        self.creer_garde_corps(trace, Some(hote))
    }

    /// Crée un garde-corps (réglages du ruban), hébergé ou non. Sur un escalier, le
    /// tracé est recalculé depuis l'escalier.
    pub(crate) fn creer_garde_corps(&mut self, trace: Vec<[f64; 2]>, hote: Option<modele::elements::garde_corps_hote::HoteGardeCorps>) -> Result<String, String> {
        use crate::zones::ruban::Outil;
        use modele::elements::garde_corps_hote::HoteGardeCorps;
        let (p, _) = self.natif.as_ref().ok_or("Aucun projet natif.")?;
        let sur_escalier = matches!(hote, Some(HoteGardeCorps::Escalier { .. }));
        let niveau = match &hote {
            Some(HoteGardeCorps::Escalier { id, .. }) => p.escaliers.iter().find(|e| &e.id == id).ok_or("Escalier absent.")?.niveau.clone(),
            _ => self.niveau_trace().ok_or("Créez d'abord un niveau.")?,
        };
        let standard = self.standard_garde_corps();
        let type_actif = self.ruban_edition.type_garde_corps.as_ref()
            .and_then(|id| p.types_garde_corps.iter().find(|t| &t.id == id));
        let t = type_actif.unwrap_or(&standard);
        let garde_corps = modele::GardeCorps {
            id: String::new(),
            nom: format!("Garde-corps {}", p.garde_corps.len() + 1),
            niveau,
            decalage: if sur_escalier { 0.0 } else { self.ruban_edition.nombre_option(Outil::GardeCorps, 1) },
            trace,
            hauteur: t.hauteur,
            remplissage: t.remplissage,
            type_garde_corps: type_actif.map(|t| t.id.clone()),
            hote,
        };
        self.executer_bim(Commande::GardeCorps { garde_corps })?.into_iter().next().ok_or_else(|| "Garde-corps non créé.".to_string())
    }

    /// Niveau de départ, niveau d'arrivée, hauteur à franchir et décalage de la base de
    /// l'escalier en création, selon ses limites (par défaut : niveau du plan, premier
    /// niveau au-dessus, 2,80 m sans niveau au-dessus).
    pub(crate) fn base_escalier(&self) -> Option<(String, Option<String>, f64, f64)> {
        let (p, _) = self.natif.as_ref()?;
        let d = &self.dessin2d;
        let niveau = d.esc_bas.clone().filter(|id| p.niveau(id).is_some()).or_else(|| self.niveau_trace())?;
        let base = p.niveau(&niveau).map_or(0.0, |n| n.altitude) + d.esc_decalage_bas;
        let libre = if d.esc_hauteur_libre > 0.0 { d.esc_hauteur_libre } else { 2800.0 };
        let (haut, hauteur) = match &d.esc_haut {
            HautEscalier::Niveau(id) if p.niveau(id).is_some() => (Some(id.clone()), p.niveau(id).map_or(0.0, |n| n.altitude) + d.esc_decalage_haut - base),
            HautEscalier::Libre => (None, libre),
            _ => match p.niveaux.iter().filter(|n| n.altitude + d.esc_decalage_haut > base + 1.0).min_by(|a, b| a.altitude.total_cmp(&b.altitude)) {
                Some(n) => (Some(n.id.clone()), n.altitude + d.esc_decalage_haut - base),
                None => (None, libre),
            },
        };
        Some((niveau, haut, hauteur, d.esc_decalage_bas))
    }

    /// Croquis des limites de l'escalier, comme pour le mur : un escalier en coupe entre
    /// ses deux limites, Haut et Bas sur une ligne chacune (niveau, puis décalage de la
    /// base ou hauteur libre).
    pub(crate) fn croquis_limites_escalier(&mut self, ui: &mut egui::Ui) {
        use config::options::Dimensions;
        let Some((p, _)) = self.natif.as_ref() else { return };
        let niveaux: Vec<(String, String)> = p.niveaux.iter().map(|n| (n.id.clone(), n.nom.clone())).collect();
        let nom_plan = self.niveau_trace().and_then(|id| p.niveau(&id).map(|n| n.nom.clone())).unwrap_or_default();
        let nom = |id: &str| niveaux.iter().find(|(i, _)| i == id).map_or(String::new(), |(_, n)| n.clone());
        let bleu = Color32::from_rgb(18, 158, 205);
        let origine = ui.cursor().min;
        let mut centres = [0.0_f32; 2];
        let mut gauche = 0.0_f32;
        ui.add_space(10.0);
        ui.horizontal_top(|ui| {
            ui.add_space(64.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 14.0;
                for haut in [true, false] {
                    let ligne = ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.add_sized([30.0, 20.0], egui::Label::new(RichText::new(if haut { "Haut" } else { "Bas" }).color(bleu)).extend());
                        let champ = 72.0;
                        let largeur = (ui.available_width() - champ - 4.0).max(60.0);
                        if haut {
                            let texte = match &self.dessin2d.esc_haut {
                                HautEscalier::Auto => "Niveau suivant".to_string(),
                                HautEscalier::Niveau(id) => nom(id),
                                HautEscalier::Libre => "Libre".to_string(),
                            };
                            egui::ComboBox::from_id_salt("esc_haut").width(largeur).wrap().selected_text(texte).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.dessin2d.esc_haut, HautEscalier::Auto, "Niveau suivant");
                                for (id, n) in &niveaux {
                                    ui.selectable_value(&mut self.dessin2d.esc_haut, HautEscalier::Niveau(id.clone()), n);
                                }
                                ui.selectable_value(&mut self.dessin2d.esc_haut, HautEscalier::Libre, "Libre (hauteur)");
                            }).response.on_hover_text("Limite haute : un niveau, le niveau suivant, ou libre (hauteur saisie)");
                            if self.dessin2d.esc_haut == HautEscalier::Libre || (self.dessin2d.esc_haut == HautEscalier::Auto && self.base_escalier().is_some_and(|b| b.1.is_none())) {
                                if self.dessin2d.esc_hauteur_libre <= 0.0 { self.dessin2d.esc_hauteur_libre = 2800.0; }
                                ui.add_sized([champ, 20.0], egui::DragValue::new(&mut self.dessin2d.esc_hauteur_libre).speed(10.0).range(1.0..=f64::MAX).dimensions()).on_hover_text("Hauteur à franchir");
                            } else {
                                ui.add_sized([champ, 20.0], egui::DragValue::new(&mut self.dessin2d.esc_decalage_haut).speed(10.0).dimensions()).on_hover_text("Décalage de l'arrivée par rapport au niveau");
                            }
                        } else {
                            let texte = self.dessin2d.esc_bas.as_deref().map_or(nom_plan.clone(), nom);
                            egui::ComboBox::from_id_salt("esc_bas").width(largeur).wrap().selected_text(texte).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.dessin2d.esc_bas, None, format!("Niveau du plan ({nom_plan})"));
                                for (id, n) in &niveaux {
                                    ui.selectable_value(&mut self.dessin2d.esc_bas, Some(id.clone()), n);
                                }
                            }).response.on_hover_text("Limite basse : niveau de départ de l'escalier");
                            ui.add_sized([champ, 20.0], egui::DragValue::new(&mut self.dessin2d.esc_decalage_bas).speed(10.0).dimensions()).on_hover_text("Décalage de la base par rapport au niveau");
                        }
                    });
                    gauche = ligne.response.rect.left();
                    centres[if haut { 0 } else { 1 }] = ligne.response.rect.center().y;
                }
            });
        });
        ui.add_space(10.0);
        let peintre = ui.painter();
        let (x0, x1) = (origine.x + 6.0, origine.x + 54.0);
        let (yh, yb) = (centres[0], centres[1]);
        let niveau_trait = egui::Stroke::new(1.5, bleu);
        peintre.line_segment([egui::pos2(x0 - 4.0, yh), egui::pos2(x1 + 4.0, yh)], niveau_trait);
        peintre.line_segment([egui::pos2(x0 - 4.0, yb), egui::pos2(x1 + 4.0, yb)], niveau_trait);
        let trait_escalier = egui::Stroke::new(1.4, ui.visuals().text_color());
        if self.dessin2d.esc_balance.is_some() {
            peintre.arrow(egui::pos2(x0, yb), egui::vec2(x1 - x0, yh - yb), trait_escalier);
        } else {
            let (dx, dy) = ((x1 - x0) / 4.0, (yb - yh) / 4.0);
            let mut points = vec![egui::pos2(x0, yb)];
            for _ in 0..4 {
                let b = points[points.len() - 1];
                points.push(b - egui::vec2(0.0, dy));
                points.push(b + egui::vec2(dx, -dy));
            }
            peintre.add(egui::Shape::line(points, trait_escalier));
        }
        // rappels vers les lignes de limites
        let rappel = egui::Stroke::new(0.8, bleu.gamma_multiply(0.8));
        for y in [yh, yb] {
            let mut x = x1 + 6.0;
            while x < gauche - 3.0 {
                peintre.line_segment([egui::pos2(x, y), egui::pos2((x + 2.5).min(gauche - 3.0), y)], rappel);
                x += 5.0;
            }
        }
    }

    /// Giron visé (pas de marche, jamais appliqué au dessin) : imposé, sinon celui que donne Blondel (2h + g = 630) pour la
    /// hauteur de marche choisie. Sert au magnétisme de la longueur des volées.
    pub(crate) fn giron_vise(&self) -> f64 {
        use crate::zones::ruban::Outil;
        let Some((_, _, hauteur, _)) = self.base_escalier() else { return 280.0 };
        let hauteur = hauteur.max(1.0);
        let vise = self.ruban_edition.nombre_option(Outil::Escalier, 1).max(50.0);
        let h = hauteur / ((hauteur / vise).round().max(2.0));
        self.dessin2d.giron_impose.unwrap_or((630.0 - 2.0 * h).max(150.0))
    }

    /// Marches à poser (hors paliers et arrivée) pour un tracé de `sommets` points.
    pub(crate) fn marches_a_poser(&self, sommets: usize) -> i64 {
        use crate::zones::ruban::Outil;
        let Some((_, _, hauteur, _)) = self.base_escalier() else { return 0 };
        let vise = self.ruban_edition.nombre_option(Outil::Escalier, 1).max(50.0);
        let contremarches = ((hauteur.max(1.0) / vise).round() as i64).max(2);
        contremarches - 1 - (sommets as i64 - 2).max(0)
    }

    /// Volées de la ligne tracée (départ, direction, longueur) : la foulée justifiée,
    /// raccourcie de la demi-largeur à chaque palier, comme dans le modèle.
    pub(crate) fn volees_trace(&self, brut: &[[f64; 2]]) -> Vec<(DVec2, DVec2, f64)> {
        let w = self.ruban_edition.nombre_option(crate::zones::ruban::Outil::Escalier, 0) / 2.0;
        let t = self.trace_justifie(brut);
        let n = t.len();
        (0..n.saturating_sub(1)).map(|i| {
            let (a, b) = (DVec2::from_array(t[i]), DVec2::from_array(t[i + 1]));
            let d = (b - a).normalize_or_zero();
            let (debut, fin) = (if i > 0 { w } else { 0.0 }, if i + 2 < n { w } else { 0.0 });
            (a + d * debut, d, (a.distance(b) - debut - fin).max(0.0))
        }).collect()
    }

    /// Vrai quand le tracé porte toutes ses marches : rien ne peut plus s'y ajouter.
    pub(crate) fn escalier_complet(&self, points: &[DVec2]) -> bool {
        if self.dessin2d.esc_balance.is_some() || points.len() < 2 { return false; }
        let brut: Vec<[f64; 2]> = points.iter().map(|p| p.to_array()).collect();
        let total: f64 = self.volees_trace(&brut).iter().map(|v| v.2).sum();
        total >= self.marches_a_poser(brut.len()) as f64 * self.giron_vise() - 1.0
    }

    /// Point d'une volée d'escalier : jamais plus loin que la dernière marche à poser ;
    /// `magnetiser` : la longueur tombe sur un nombre entier de marches.
    pub(crate) fn point_escalier(&self, poses: &[DVec2], p: DVec2, magnetiser: bool) -> DVec2 {
        if self.dessin2d.esc_balance.is_some() { return self.point_escalier_balance(poses, p, magnetiser); }
        let Some(&prec) = poses.last() else { return p };
        let (l, giron) = ((p - prec).length(), self.giron_vise());
        if l < 1e-6 || giron <= 1.0 { return p; }
        let u = (p - prec) / l;
        let brut: Vec<[f64; 2]> = poses.iter().chain([&p]).map(|q| q.to_array()).collect();
        let longueurs: Vec<f64> = self.volees_trace(&brut).iter().map(|v| v.2).collect();
        let Some((&derniere, avant)) = longueurs.split_last() else { return p };
        // la volée en cours vaut la longueur tracée plus `c` (justification, palier)
        let c = derniere - l;
        let reste = self.marches_a_poser(brut.len()) as f64 * giron - avant.iter().sum::<f64>();
        if reste < giron * 0.5 { return p; }
        let mut volee = derniere.min(reste);
        if magnetiser && volee < reste {
            volee = reste - ((reste - volee) / giron).round() * giron;
            if volee < giron * 0.5 { volee += giron; }
            volee = volee.min(reste);
        }
        prec + u * (volee - c).max(1.0)
    }

    /// Longueur de foulée d'un escalier balancé qui respecte le giron visé : une marche par
    /// contremarche moins une, sans palier.
    fn foulee_balancee_visee(&self) -> f64 {
        use crate::zones::ruban::Outil;
        let Some((_, _, hauteur, _)) = self.base_escalier() else { return 0.0 };
        let contremarches = ((hauteur.max(1.0) / self.ruban_edition.nombre_option(Outil::Escalier, 1).max(50.0)).round() as i64).max(2);
        (contremarches - 1) as f64 * self.giron_vise()
    }

    /// Escalier balancé : le giron visé est verrouillé. La ligne de foulée ne dépasse
    /// jamais `marches × giron` et le dernier point s'y accroche à moins d'un demi-giron ;
    /// les sommets intermédiaires (tournants) restent libres.
    fn point_escalier_balance(&self, poses: &[DVec2], p: DVec2, magnetiser: bool) -> DVec2 {
        let Some(&prec) = poses.last() else { return p };
        let (l, giron) = ((p - prec).length(), self.giron_vise());
        if l < 1e-6 || giron <= 1.0 { return p; }
        let brut: Vec<[f64; 2]> = poses.iter().chain([&p]).map(|q| q.to_array()).collect();
        // longueurs mesurées sur la ligne de foulée (décalée vers l'intérieur selon l'usage)
        let trace = self.escalier_du_trace(&brut).map_or_else(|_| self.trace_justifie(&brut), |e| e.ligne_de_foulee());
        let longueurs: Vec<f64> = trace.windows(2).map(|w| DVec2::from_array(w[0]).distance(DVec2::from_array(w[1]))).collect();
        let Some((&derniere, avant)) = longueurs.split_last() else { return p };
        // la volée en cours vaut la longueur tracée plus `c` (justification)
        let c = derniere - l;
        let reste = self.foulee_balancee_visee() - avant.iter().sum::<f64>();
        let mut volee = derniere.min(reste);
        if magnetiser && (reste - volee).abs() < giron * 0.5 { volee = reste; }
        if volee < 1.0 { return p; }
        prec + (p - prec) / l * (volee - c).max(1.0)
    }

    /// Contrôle le giron de rive et la longueur de foulée (giron visé) avant que la fin du
    /// tracé ne vide ses sommets.
    pub(crate) fn verifier_trace_escalier_balance(&self, points: &[DVec2]) -> Result<(), String> {
        let brut: Vec<_> = points.iter().map(|p| p.to_array()).collect();
        let escalier = self.escalier_du_trace(&brut)?;
        let (projet, _) = self.natif.as_ref().ok_or("Aucun projet natif.")?;
        let calcul = escalier.calcul(projet)?;
        escalier.contours_marches_balancees(&calcul)?;
        let visee = self.foulee_balancee_visee();
        if (calcul.volees - visee).abs() > 1.0 {
            let u = modele::unite::unite();
            return Err(format!("Foulée de {} pour {} attendus ({} marches de giron {}) : placer le dernier point à la distance attendue ou modifier le giron visé.",
                u.afficher(calcul.volees), u.afficher(visee), calcul.contremarches - 1, u.afficher(self.giron_vise())));
        }
        Ok(())
    }

    /// Ligne de foulée centrée à partir de la ligne tracée : chaque volée a sa
    /// justification (axe, bord gauche, bord droit), figée quand elle est posée ; Espace
    /// ne change que celle de la volée en cours.
    pub(crate) fn trace_justifie(&self, trace: &[[f64; 2]]) -> Vec<[f64; 2]> {
        let l = self.ruban_edition.nombre_option(crate::zones::ruban::Outil::Escalier, 0);
        let segments = trace.len().saturating_sub(1);
        let d: Vec<f64> = (0..segments).map(|i| match self.dessin2d.just_segments.get(i).copied().unwrap_or(self.dessin2d.justification_escalier) {
            1 => -l / 2.0,
            2 => l / 2.0,
            _ => 0.0,
        }).collect();
        if d.is_empty() || d.iter().all(|x| *x == d[0]) {
            return modele::elements::escalier::decaler_polyligne(trace, d.first().copied().unwrap_or(0.0));
        }
        let p: Vec<DVec2> = trace.iter().map(|q| DVec2::from_array(*q)).collect();
        let t: Vec<DVec2> = (0..segments).map(|i| (p[i + 1] - p[i]).normalize_or_zero()).collect();
        let mut sortie = vec![p[0] + t[0].perp() * d[0]];
        for k in 1..segments {
            let (a0, a1) = (p[k] + t[k - 1].perp() * d[k - 1], p[k] + t[k].perp() * d[k]);
            let den = t[k - 1].perp_dot(t[k]);
            let milieu = (a0 + a1) / 2.0;
            sortie.push(if den.abs() < 1e-6 {
                milieu
            } else {
                let q = a0 + t[k - 1] * ((a1 - a0).perp_dot(t[k]) / den);
                if q.distance(p[k]) > 3.0 * l.max(1.0) { milieu } else { q }
            });
        }
        sortie.push(p[segments] + t[segments - 1].perp() * d[segments - 1]);
        sortie.into_iter().map(|q| q.to_array()).collect()
    }

    /// Propriétés de l'escalier en création : schéma de trois marches (fixe) avec, à côté
    /// de chaque cote, son champ modifiable : giron, hauteur de marche, nombre de marches
    /// et Blondel. Un champ ne s'applique qu'à Entrée ou en le quittant.
    pub(crate) fn schema_escalier(&mut self, ui: &mut egui::Ui) {
        use crate::zones::ruban::Outil;
        ui.label(RichText::new("Escalier").strong());
        self.croquis_limites_escalier(ui);
        // tournants : paliers ou marches balancées (n° 5)
        ui.horizontal(|ui| {
            let mut balance = self.dessin2d.esc_balance.is_some();
            if ui.checkbox(&mut balance, "Marches balancées").on_hover_text("Aux tournants, marches tournantes balancées au lieu de paliers").changed() {
                self.dessin2d.esc_balance = balance.then_some(5);
            }
            if let Some(n) = &mut self.dessin2d.esc_balance {
                ui.add(egui::DragValue::new(n).range(1..=12)).on_hover_text("Marches balancées de part et d'autre de chaque tournant ; giron de rive d'au moins 10 cm");
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Sous-face");
            choix_sous_face_escalier(ui, "creation_sous_face", &mut self.dessin2d.esc_sous_face);
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Paillasse");
            let mut epaisseur = self.dessin2d.esc_paillasse.unwrap_or(150.0);
            if ui.add(egui::DragValue::new(&mut epaisseur).range(1.0..=f64::MAX).speed(5.0).dimensions()).changed() {
                self.dessin2d.esc_paillasse = Some(epaisseur);
            }
        });
        let Some((_, _, hauteur, _)) = self.base_escalier() else { return };
        if hauteur <= 1.0 {
            ui.colored_label(Color32::from_rgb(200, 40, 40), "L'escalier doit monter : limite haute au-dessus de la base.");
            return;
        }
        let vise = self.ruban_edition.nombre_option(Outil::Escalier, 1).max(50.0);
        let nombre = ((hauteur / vise).round() as u32).max(2);
        let h = hauteur / nombre as f64;
        let impose = self.dessin2d.giron_impose;
        // le giron saisi ou par défaut (Blondel) ne suit jamais le tracé : il sert de pas
        let giron = impose.unwrap_or((630.0 - 2.0 * h).max(150.0));
        let blondel = (2.0 * h + giron) / 10.0;
        let hors = !(60.0..=64.0).contains(&blondel);
        let u = modele::unite::unite();
        let balance = self.dessin2d.esc_balance.is_some();
        let (nouvelle_h, nouveau_giron, nouveau_nombre) = if balance {
            let mut resultats = (None, None, None);
            egui::Grid::new("cotes_escalier_balance").num_columns(2).show(ui, |ui| {
                ui.label("Hauteur de marche");
                resultats.0 = champ_valeur(ui, "esc_h", h, u.facteur(), None, 58.0);
                ui.end_row();
                ui.label("Giron visé");
                resultats.1 = champ_valeur(ui, "esc_g", giron, u.facteur(), None, 58.0);
                ui.end_row();
                ui.label("Contremarches");
                resultats.2 = champ_valeur(ui, "esc_n", nombre as f64, 1.0, Some(0), 58.0);
                ui.end_row();
                ui.label("Foulée visée");
                ui.label(u.afficher((nombre - 1) as f64 * giron));
                ui.end_row();
            });
            resultats
        } else {
            let (zone, _) = ui.allocate_exact_size(egui::vec2(ui.available_width().max(220.0), 116.0), Sense::hover());
            let painter = ui.painter_at(zone);
            let trait_ = egui::Stroke::new(1.6, ui.visuals().text_color());
            let cote = egui::Stroke::new(1.0, Color32::from_rgb(55, 130, 200));
            // trois marches, géométrie fixe
            let (g, hm) = (((zone.width() - 158.0) / 3.0).clamp(20.0, 46.0), 22.0);
            let x0 = zone.left() + 84.0;
            let y0 = zone.top() + 82.0;
            let mut points = vec![egui::pos2(x0, y0)];
            for _ in 0..3 {
                let b = points[points.len() - 1];
                points.push(b - egui::vec2(0.0, hm));
                points.push(b + egui::vec2(g, -hm));
            }
            painter.add(egui::Shape::line(points, trait_));
            painter.line_segment([egui::pos2(x0 - 12.0, y0), egui::pos2(x0 + 3.0 * g + 8.0, y0)], egui::Stroke::new(1.0, ui.visuals().weak_text_color()));
            // cote de hauteur (première contremarche) et de giron (deuxième marche)
            painter.line_segment([egui::pos2(x0 - 6.0, y0), egui::pos2(x0 - 6.0, y0 - hm)], cote);
            painter.line_segment([egui::pos2(x0 + g, y0 + 6.0), egui::pos2(x0 + 2.0 * g, y0 + 6.0)], cote);
            let champ = |ui: &mut egui::Ui, rect: egui::Rect, nom: &str, v: f64, facteur: f64, decimales: Option<usize>| -> Option<f64> {
                // new_child : n'avance pas le curseur du panneau (scope_builder le ramènerait dans le schéma)
                let mut enfant = ui.new_child(egui::UiBuilder::new().max_rect(rect));
                champ_valeur(&mut enfant, nom, v, facteur, decimales, rect.width())
            };
            let (l, hc) = (58.0, 20.0);
            let r_h = egui::Rect::from_min_size(egui::pos2(x0 - 12.0 - l, y0 - hm / 2.0 - hc / 2.0), egui::vec2(l, hc));
            let r_g = egui::Rect::from_min_size(egui::pos2(x0 + 1.5 * g - l / 2.0, y0 + 10.0), egui::vec2(l, hc));
            let r_n = egui::Rect::from_min_size(egui::pos2(x0 + 3.0 * g + 12.0, y0 - 3.0 * hm), egui::vec2(l, hc));
            painter.text(egui::pos2(r_h.left(), r_h.top() - 1.0), egui::Align2::LEFT_BOTTOM, "hauteur", egui::FontId::proportional(10.0), cote.color);
            painter.text(egui::pos2(r_g.right() + 4.0, r_g.center().y), egui::Align2::LEFT_CENTER, "giron", egui::FontId::proportional(10.0), cote.color);
            painter.text(egui::pos2(r_n.left(), r_n.top() - 1.0), egui::Align2::LEFT_BOTTOM, "marches", egui::FontId::proportional(10.0), cote.color);
            (
                champ(ui, r_h, "esc_h", h, u.facteur(), None),
                champ(ui, r_g, "esc_g", giron, u.facteur(), None),
                champ(ui, r_n, "esc_n", nombre as f64, 1.0, Some(0)),
            )
        };
        ui.horizontal(|ui| {
            ui.label(if balance { "Blondel visé" } else { "Blondel 2h + g" });
            let rouge = Color32::from_rgb(200, 40, 40);
            if hors { ui.visuals_mut().override_text_color = Some(rouge); }
            let nouveau = champ_valeur(ui, "esc_b", blondel * 10.0, 10.0, Some(1), 52.0);
            ui.label("cm");
            if hors { ui.label("hors confort (60 à 64)"); }
            if let Some(b) = nouveau { self.dessin2d.giron_impose = Some((b - 2.0 * h).max(50.0)); }
            if impose.is_some() && ui.small_button("↺").on_hover_text("Revenir au giron visé par défaut").clicked() {
                self.dessin2d.giron_impose = None;
            }
        });
        if let Some(n) = nouveau_nombre {
            let n = n.round().clamp(2.0, 100.0);
            self.ruban_edition.definir_nombre_option(Outil::Escalier, 1, hauteur / n);
        } else if let Some(v) = nouvelle_h {
            self.ruban_edition.definir_nombre_option(Outil::Escalier, 1, v.clamp(50.0, 400.0));
        }
        if let Some(v) = nouveau_giron {
            self.dessin2d.giron_impose = Some(v.max(50.0));
        }
    }
}

pub(crate) fn choix_sous_face_escalier(ui: &mut egui::Ui, id: &str, valeur: &mut modele::elements::escalier::SousFace) -> bool {
    use modele::elements::escalier::SousFace;
    let avant = *valeur;
    egui::ComboBox::from_id_salt(id).selected_text(valeur.nom()).show_ui(ui, |ui| {
        for option in SousFace::CHOIX {
            ui.selectable_value(valeur, option, option.nom());
        }
    }).response.on_hover_text("Lissée : dessous incliné sous les marches, horizontal sous les paliers.");
    *valeur != avant
}

#[cfg(test)]
mod tests {
    use crate::*;
    use crate::zones::ruban::Outil;
    use glam::DVec2;
    use moteur2d::dao::{OutilDessin, Trace};

    #[test]
    fn escalier_balance_garde_le_trace_libre_et_valide_les_girons_reels() {
        let ctx = egui::Context::default();
        let mut app = Application::new(&eframe::CreationContext::_new_kittest(ctx), None);
        let mut p = modele::Projet::nouveau("Escalier balancé");
        p.niveaux.push(modele::Niveau {
            id: "rdc".into(),
            nom: "RDC".into(),
            altitude: 0.0,
            origine: None,
        });
        let chemin = std::env::temp_dir().join(format!("escalier-{}.bem", noyau::uuid::uuid()));
        app.scene = Some(maillage::depuis_natif(&p, &chemin).unwrap());
        app.natif = Some((p, chemin.clone()));
        app.onglet_ruban = OngletRuban::Modeliser;
        app.ruban_edition.activer_outil(Outil::Escalier);
        app.ruban_edition.definir_nombre_option(Outil::Escalier, 0, 1000.0);
        app.ruban_edition.definir_nombre_option(Outil::Escalier, 1, 175.0);
        app.dessin2d.esc_balance = Some(5);
        app.dessin2d.giron_impose = Some(300.0);

        let virage = DVec2::new(2400.0, 0.0);
        let points = [DVec2::ZERO, virage, DVec2::new(2400.0, 2100.0)];
        // giron verrouillé : 15 marches × 300 = 4500 mm de foulée, jamais au-delà
        assert_eq!(app.point_escalier(&points[..2], points[2], true), points[2]);
        let loin = app.point_escalier(&points[..2], DVec2::new(2400.0, 2600.0), true);
        assert!(loin.distance(points[2]) < 1e-6, "{loin:?}");
        let proche = app.point_escalier(&points[..2], DVec2::new(2400.0, 2000.0), true);
        assert!(proche.distance(points[2]) < 1e-6, "{proche:?}");
        let libre = app.point_escalier(&points[..2], DVec2::new(2400.0, 1000.0), true);
        assert!(libre.distance(DVec2::new(2400.0, 1000.0)) < 1e-6, "{libre:?}");
        assert!(!app.escalier_complet(&points));

        // aperçu du tracé en cours : giron visé conservé, seules les marches qui tiennent
        let partiel = app.escalier_du_trace(&[[0.0, 0.0], [2400.0, 0.0], [2400.0, 2000.0]]).unwrap();
        let en_cours = partiel.contours_marches_balancees_au_giron(300.0, 15).unwrap();
        assert_eq!(en_cours.len(), 14);
        assert!(en_cours.iter().take(4).all(|m| (m[0].distance(m[1]) - 300.0).abs() < 1e-6), "{en_cours:?}");

        let mut trace = Trace::new(OutilDessin::Polyligne);
        trace.points = vec![points[0], virage, DVec2::new(2400.0, 200.0)];
        let points_invalides = trace.points.clone();
        app.dessin2d.trace = Some(trace);
        app.quitter_commande(true);
        assert_eq!(app.dessin2d.trace.as_ref().unwrap().points, points_invalides);
        assert!(app.dessin2d.message.as_deref().unwrap().contains("giron de rive"));
        assert!(app.natif.as_ref().unwrap().0.escaliers.is_empty());

        // foulée trop courte pour le giron visé : refus, tracé conservé
        app.dessin2d.trace.as_mut().unwrap().points = vec![points[0], virage, DVec2::new(2400.0, 1900.0)];
        app.quitter_commande(true);
        assert!(app.dessin2d.message.as_deref().unwrap().contains("Foulée"), "{:?}", app.dessin2d.message);
        assert!(app.natif.as_ref().unwrap().0.escaliers.is_empty());

        app.dessin2d.trace.as_mut().unwrap().points = points.to_vec();
        app.quitter_commande(true);
        echanges::enregistrement::effacer_recuperation(&chemin);
        let p = &app.natif.as_ref().unwrap().0;
        assert_eq!(p.escaliers.len(), 1, "{:?}", app.dessin2d.message);
        let e = &p.escaliers[0];
        let calcul = e.calcul(p).unwrap();
        assert_eq!(calcul.paliers, 0);
        assert!((calcul.giron - 300.0).abs() < 1e-6);
        assert_eq!(e.trace, points.map(|p| p.to_array()));
        let marches = e.contours_marches_balancees(&calcul).unwrap();
        assert_eq!(marches.len(), 15);
        assert!(marches.iter().flat_map(|m| m.windows(2)).any(|w| {
            let d = (w[1] - w[0]).abs();
            d.x > 1.0 && d.y > 1.0
        }));
    }

    /// Emmarchement de 1,40 m en ERP : la foulée verrouillée (15 × 300) se mesure à
    /// 0,60 m de la rive intérieure, pas sur l'axe.
    #[test]
    fn escalier_balance_erp_mesure_la_foulee_a_60_cm_du_jour() {
        let ctx = egui::Context::default();
        let mut app = Application::new(&eframe::CreationContext::_new_kittest(ctx), None);
        let mut p = modele::Projet::nouveau("Escalier ERP");
        p.niveaux.push(modele::Niveau { id: "rdc".into(), nom: "RDC".into(), altitude: 0.0, origine: None });
        let chemin = std::env::temp_dir().join(format!("escalier-{}.bem", noyau::uuid::uuid()));
        app.natif = Some((p, chemin));
        app.ruban_edition.activer_outil(Outil::Escalier);
        app.ruban_edition.definir_nombre_option(Outil::Escalier, 0, 1400.0);
        app.ruban_edition.definir_nombre_option(Outil::Escalier, 1, 175.0);
        app.ruban_edition.definir_texte_option(Outil::Escalier, 2, "ERP");
        app.dessin2d.esc_balance = Some(5);
        app.dessin2d.giron_impose = Some(300.0);
        // axe : 2500 puis montée ; foulée à 100 mm de l'axe côté intérieur (gauche)
        let points = [DVec2::ZERO, DVec2::new(2500.0, 0.0)];
        let fin = app.point_escalier(&points, DVec2::new(2500.0, 5000.0), true);
        // foulée : (2500 − 100) + (y − 100) = 4500  →  y = 2200
        assert!(fin.distance(DVec2::new(2500.0, 2200.0)) < 1e-6, "{fin:?}");
        let e = app.escalier_du_trace(&[[0.0, 0.0], [2500.0, 0.0], [2500.0, 2200.0]]).unwrap();
        assert_eq!(e.usage, modele::elements::escalier_usage::UsageEscalier::Erp);
        assert!((e.longueur_foulee() - 4500.0).abs() < 1e-6);
    }
}
