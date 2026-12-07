//! Créer à l'identique (CS) : préparation d'un nouveau placement à partir de l'élément
//! sélectionné. Table unique par genre d'élément ([`GenreElement`]) : outil de création
//! activé et réglages recopiés, ou refus avec la raison.
use crate::zones::ruban::Outil;
use crate::*;
use modele::elements::genre::GenreElement;

const PLACER: &str = "Créer à l'identique : placez le nouvel élément.";

/// Refus de CS pour un genre sans outil de création : la raison est montrée à l'utilisateur.
pub(super) fn hors_identique(genre: GenreElement, raison: &str) -> String {
    format!("Créer à l'identique n'est pas disponible pour les {} : {raison}", genre.nom())
}

impl Application {
    /// Active l'outil de création du genre de l'élément sélectionné et y recopie ses
    /// réglages (type, niveau, hauteur…).
    ///
    /// Le `match` sur [`GenreElement`] n'a pas de joker : un genre ajouté au modèle ne
    /// compile pas tant qu'il n'est pas traité ici ou refusé avec une raison.
    pub(crate) fn creer_identique(&mut self) -> Result<(), String> {
        let ids = self.selection_bim();
        if ids.len() != 1 {
            return Err("Sélectionnez un seul élément pour créer à l'identique.".into());
        }
        let (p, _) = self.natif.as_ref().ok_or("Ouvrez un projet natif.")?;
        let id = &ids[0];
        let genre = p
            .genre_element(id)
            .ok_or("Créer à l'identique : élément absent du projet natif.")?;
        let contexte = p.contextes.get(id).cloned().unwrap_or_default();
        let (onglet, status) = self.preparer_identique(genre, id)?;
        if matches!(
            self.ruban_edition.outil(),
            Some(
                Outil::Poteau
                    | Outil::Poutre
                    | Outil::Ouverture
                    | Outil::Escalier
                    | Outil::GardeCorps
                    | Outil::Composant
                    | Outil::Modenature
            )
        ) {
            self.ruban_edition.phase_creation = contexte.phase;
            self.ruban_edition.sous_projet_creation = contexte.sous_projet;
            self.ruban_edition.variante_creation = contexte.variante;
        }
        self.onglet_ruban = onglet;
        self.select(None, false);
        self.status = status.into();
        Ok(())
    }

    /// Table des genres : outil activé et réglages recopiés, ou refus avec la raison.
    pub(super) fn preparer_identique(&mut self, genre: GenreElement, id: &str) -> Result<(OngletRuban, &'static str), String> {
        use GenreElement as G;
        let (p, _) = self.natif.as_ref().ok_or("Ouvrez un projet natif.")?;
        let introuvable = || format!("Créer à l'identique : {} introuvable.", genre.nom());
        let modeliser = (OngletRuban::Modeliser, PLACER);
        Ok(match genre {
            G::Mur | G::Assemblage => {
                let mur = p.murs.iter().find(|m| m.id == id).or_else(|| {
                    p.assemblage(id)
                        .and_then(|a| a.couches.first())
                        .and_then(|id| p.murs.iter().find(|m| &m.id == id))
                });
                self.ruban_edition.mur_identique(p, mur.ok_or_else(introuvable)?)?;
                modeliser
            }
            G::Dalle => {
                let d = p.dalles.iter().find(|d| d.id == id).ok_or_else(introuvable)?;
                self.ruban_edition.surface_identique(p, d)?;
                modeliser
            }
            G::Barre => {
                let b = p.barres.iter().find(|b| b.id == id).ok_or_else(introuvable)?.clone();
                self.barre_identique(&b);
                modeliser
            }
            G::Ouverture => {
                let o = p.ouvertures.iter().find(|o| o.id == id).ok_or_else(introuvable)?;
                self.ruban_edition.ouverture_identique(o)?;
                modeliser
            }
            G::Escalier => {
                let e = p.escaliers.iter().find(|e| e.id == id).ok_or_else(introuvable)?.clone();
                self.escalier_identique(&e);
                modeliser
            }
            G::GardeCorps => {
                let g = p.garde_corps.iter().find(|g| g.id == id).ok_or_else(introuvable)?;
                self.ruban_edition.type_garde_corps = g.type_garde_corps.clone();
                self.ruban_edition.definir_nombre_option(Outil::GardeCorps, 0, g.hauteur);
                self.ruban_edition.definir_nombre_option(Outil::GardeCorps, 1, g.decalage);
                self.ruban_edition
                    .definir_texte_option(Outil::GardeCorps, 2, g.remplissage.nom());
                self.ruban_edition.activer_outil(Outil::GardeCorps);
                modeliser
            }
            G::Composant => {
                let c = p.composants.iter().find(|c| c.id == id).ok_or_else(introuvable)?;
                if p.types_composants.iter().any(|t| t.id == c.type_composant && t.vegetal()) {
                    self.bim.vegetal = c.clone();
                    self.ruban_edition.activer_outil(Outil::Arbre);
                } else {
                    self.bim.composant = c.clone();
                    self.ruban_edition.activer_outil(Outil::Composant);
                }
                modeliser
            }
            G::Modenature => {
                let m = p.modenatures.iter().find(|m| m.id == id).ok_or_else(introuvable)?;
                self.bim.modenature = crate::outils::modeliser::modenatures::ReglagesModenature {
                    type_id: Some(m.type_modenature.clone()),
                    hauteur: m.hauteur,
                    depuis_haut: m.depuis_haut,
                    interieur: Some(m.interieur),
                };
                self.ruban_edition.activer_outil(Outil::Modenature);
                (OngletRuban::Modeliser, "Créer à l'identique : cliquez le mur qui recevra le profilé.")
            }
            G::Piece => {
                let piece = p.pieces.iter().find(|x| x.id == id).ok_or_else(introuvable)?;
                self.bim.nom_piece = piece.nom.clone();
                self.bim.etiquette_piece = piece.etiquette.clone();
                self.ruban_edition.activer_outil(Outil::Piece);
                modeliser
            }
            G::Terrain => {
                let t = p.terrains.iter().find(|t| t.id == id).ok_or_else(introuvable)?;
                self.dessin2d.terrain_type = t.type_terrain.clone();
                self.dessin2d.terrain_altitude = t.contour.first().map_or(0.0, |point| point[2]);
                self.reinitialiser_terrain();
                self.dessin2d.vider_contours();
                self.ruban_edition.activer_outil(Outil::Terrain);
                modeliser
            }
            G::LimitePropriete => {
                let limite = p.limites_propriete.iter().find(|l| l.id == id).ok_or_else(introuvable)?;
                self.bim.altitude_limite = Some(limite.altitude);
                self.ruban_edition.activer_outil(Outil::LimitePropriete);
                modeliser
            }
            G::Quadrillage => {
                let g = p.quadrillages.iter().find(|g| g.id == id).ok_or_else(introuvable)?;
                self.bim.points = [g.debut, g.fin];
                self.ruban_edition.quadrillage_identique(&g.nom);
                modeliser
            }
            G::Niveau => {
                let en_coupe = self.vue_native_id().is_some_and(|vue| {
                    p.vues.iter().any(|v| v.id == vue && matches!(v.genre, modele::GenreVue::Coupe { .. }))
                });
                if !en_coupe {
                    return Err("Créer à l'identique : ouvrez une coupe ou une élévation pour placer le nouveau niveau.".into());
                }
                self.ruban_edition.activer_outil(Outil::Niveau);
                (OngletRuban::Modeliser, "Créer à l'identique : cliquez à l'altitude du nouveau niveau.")
            }
            G::Annotation => {
                let a = p.annotations.iter().find(|a| a.id == id).ok_or_else(introuvable)?.clone();
                self.annotation_identique(a)?;
                (OngletRuban::Annoter, "Créer à l'identique : placez la nouvelle annotation.")
            }
            G::Vue => {
                let vue = p.vues.iter().find(|v| v.id == id).ok_or_else(introuvable)?;
                if !matches!(vue.genre, modele::GenreVue::Coupe { .. }) {
                    return Err(hors_identique(genre, "seules les coupes et les élévations se recréent ainsi ; les autres vues se créent par Annoter > Vues."));
                }
                self.ruban_edition.coupe_identique(vue)?;
                (OngletRuban::Annoter, "Créer à l'identique : tracez la coupe ou l'élévation.")
            }
            G::Importe => {
                return Err(hors_identique(genre, "lus dans un IFC ou un Revit, ils n'ont pas d'outil de création ; utilisez Copier, ou l'outil natif du même genre."));
            }
            G::Lien => {
                return Err(hors_identique(genre, "un lien se crée par Modéliser > Lien IFC, en choisissant le fichier."));
            }
            G::Feuille => {
                return Err(hors_identique(genre, "une feuille se crée par Annoter > Feuilles."));
            }
            G::Nomenclature => {
                return Err(hors_identique(genre, "une nomenclature se crée par Annoter > Nomenclatures."));
            }
        })
    }

    /// Poutre : réglages du tracé ; poteau : barre modèle, sommet attaché au niveau.
    fn barre_identique(&mut self, b: &modele::Barre) {
        if b.genre == modele::GenreBarre::Poutre {
            self.bim.poutre = crate::outils::modeliser::poutres::ReglagesPoutre {
                type_barre: b.type_barre.clone(),
                justification: b.pose.justification,
                arase: b.pose.arase,
                niveau: Some(b.niveau.clone()),
                decalage: b.debut[2],
            };
        } else {
            self.bim.barre = b.clone();
            self.bim.barre.id.clear();
            self.bim.barre.origine = None;
            let sommet = self.bim.barre.sommet.take();
            self.bim.decalage_haut_poteau = sommet.as_ref().map_or(0.0, |s| s.decalage);
            self.bim.niveau_haut_poteau = sommet.map(|s| s.niveau);
        }
        self.ruban_edition
            .activer_structure(b.genre == modele::GenreBarre::Poutre);
    }

    fn escalier_identique(&mut self, e: &modele::Escalier) {
        use crate::outils::dessiner::dessin_plan::HautEscalier;
        self.dessin2d.esc_bas = Some(e.niveau.clone());
        self.dessin2d.esc_haut = e
            .niveau_haut
            .clone()
            .map_or(HautEscalier::Libre, HautEscalier::Niveau);
        self.dessin2d.esc_hauteur_libre = e.hauteur;
        self.dessin2d.esc_decalage_bas = e.decalage_bas;
        self.dessin2d.esc_decalage_haut = e.decalage_haut;
        self.dessin2d.esc_balance = e.balance;
        self.dessin2d.esc_paillasse = Some(e.paillasse);
        self.dessin2d.esc_sous_face = e.sous_face;
        self.dessin2d.giron_impose = None;
        self.dessin2d.justification_escalier = 0;
        self.dessin2d.just_segments.clear();
        self.ruban_edition
            .definir_nombre_option(Outil::Escalier, 0, e.largeur);
        self.ruban_edition
            .definir_nombre_option(Outil::Escalier, 1, e.hauteur_marche);
        self.ruban_edition
            .definir_texte_option(Outil::Escalier, 2, e.usage.nom());
        self.ruban_edition.activer_outil(Outil::Escalier);
    }

    /// Outil de la forme de l'annotation (dans sa vue) ; contenu et hauteur repris de
    /// `bim.annotation_identique` à la saisie.
    fn annotation_identique(&mut self, annotation: modele::documentation::Annotation) -> Result<(), String> {
        use modele::documentation::{AnnotationForme as F, PointCote};
        if self.vue_native_id().as_ref() != Some(&annotation.vue) {
            return Err("Ouvrez la vue de l'annotation pour la créer à l'identique.".into());
        }
        let outil = match &annotation.forme {
            F::Texte { point, .. } => {
                self.bim.points[0] = *point;
                Outil::Texte
            }
            // une ligne se recrée comme une polyligne d'un segment
            F::Ligne { .. } => Outil::Polyligne,
            F::Polyligne { .. } => Outil::Polyligne,
            F::Spline { .. } => Outil::Spline,
            F::Cercle { .. } => Outil::Cercle,
            // un arc se retrace comme un segment d'arc de polyligne (Alt+clic)
            F::Arc { .. } => Outil::Polyligne,
            F::Zone { contour } => {
                if let (Some(a), Some(b)) = (contour.first(), contour.get(2)) {
                    self.bim.points = [*a, *b];
                }
                Outil::Zone
            }
            F::Cote { debut, fin, .. } => {
                if let PointCote::Fixe { point } = debut {
                    self.bim.points[0] = *point;
                }
                if let PointCote::Fixe { point } = fin {
                    self.bim.points[1] = *point;
                }
                Outil::Cote
            }
            F::Etiquette { point, .. } => {
                self.bim.points[0] = *point;
                Outil::Etiquette
            }
            F::CoteAngulaire { .. } => Outil::CoteAngulaire,
            F::CoteDiametre { .. } => Outil::CoteDiametre,
            F::Altimetrie { .. } => Outil::Altimetrie,
        };
        self.bim.annotation_identique = Some(annotation);
        self.ruban_edition.activer_outil(outil);
        Ok(())
    }
}
