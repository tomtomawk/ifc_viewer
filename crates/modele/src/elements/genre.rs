//! Genres des éléments du projet : une variante par collection d'éléments identifiés de
//! [`Projet`] (murs, dalles, profilés, annotations…). Sert aux traitements qui doivent
//! couvrir tous les genres (Créer à l'identique) : un `match` sans joker sur
//! [`GenreElement`] ne compile plus quand un genre est ajouté.
use crate::Projet;

macro_rules! genres {
    ($($genre:ident => $nom:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum GenreElement { $($genre),* }

        impl GenreElement {
            /// Tous les genres, dans l'ordre de déclaration.
            pub const TOUS: &'static [GenreElement] = &[$(GenreElement::$genre),*];

            /// Nom au pluriel, en minuscules (« les profilés »).
            pub fn nom(self) -> &'static str {
                match self { $(GenreElement::$genre => $nom),* }
            }
        }
    };
}

genres! {
    Niveau => "niveaux",
    Mur => "murs",
    Assemblage => "murs composés",
    Ouverture => "ouvertures",
    Dalle => "dalles et toitures",
    Terrain => "terrains",
    LimitePropriete => "limites de propriété",
    Barre => "poteaux et poutres",
    Escalier => "escaliers",
    Piece => "pièces",
    Composant => "composants",
    GardeCorps => "garde-corps",
    Modenature => "profilés",
    Vue => "vues",
    Importe => "éléments importés",
    Lien => "liens IFC",
    Quadrillage => "quadrillages",
    Annotation => "annotations",
    Feuille => "feuilles",
    Nomenclature => "nomenclatures",
}

impl Projet {
    /// Genre de l'élément `id`, ou None s'il n'est dans aucune collection d'éléments.
    pub fn genre_element(&self, id: &str) -> Option<GenreElement> {
        use GenreElement as G;
        // Déstructuration sans `..` : un champ ajouté à `Projet` ne compile pas tant qu'il
        // n'est pas classé ici, comme collection d'éléments (variante de `GenreElement`)
        // ou comme donnée qui n'en est pas une (`_`).
        let Projet {
            niveaux, murs, assemblages, ouvertures, dalles, terrains, limites_propriete,
            barres, escaliers, pieces, composants, garde_corps, modenatures, vues, importes,
            liens, quadrillages, annotations, feuilles, nomenclatures,
            // identité et en-tête
            identite: _, references_figees: _, format: _, version: _, nom: _, sources: _,
            // contextes et états par identifiant
            phases: _, sous_projets: _, variantes: _, contextes: _, verrous: _,
            demolitions: _, contextes_vues: _, attaches_toitures: _, priorites_jonction: _,
            profils_murs: _, implantations: _, placements_surface: _,
            // types, familles et bibliothèques
            types_murs: _, types_dalles: _, types_ouvertures: _, profils: _, materiaux: _,
            plumes: _, motifs: _, familles_materiaux: _, styles_categories: _, types_vues: _,
            types_terrains: _, types_poutres: _, types_poteaux: _, types_composants: _,
            types_garde_corps: _, types_modenatures: _, familles_cartouches: _,
            familles_etiquettes: _, familles_symboles: _, symboles: _, types_traits: _,
            // réglages des vues et du site, arborescence, paramètres, bilan d'import
            rangements_arborescence: _, organisations_arborescence: _, gabarits_vues: _,
            gabarits_vue_affectes: _, echelle_vue_3d: _, poche_vue_3d: _, positions_plan: _,
            orientation_nord: _, coordonnees_origine: _, lieu: _, rendus_vues: _,
            parametres_partages: _, ignores: _,
        } = self;
        macro_rules! chercher {
            ($($liste:ident => $genre:expr),* $(,)?) => {
                $(if $liste.iter().any(|x| x.id == id) { return Some($genre); })*
            };
        }
        chercher! {
            niveaux => G::Niveau, murs => G::Mur, assemblages => G::Assemblage,
            ouvertures => G::Ouverture, dalles => G::Dalle, terrains => G::Terrain,
            limites_propriete => G::LimitePropriete, barres => G::Barre,
            escaliers => G::Escalier, pieces => G::Piece, composants => G::Composant,
            garde_corps => G::GardeCorps, modenatures => G::Modenature, vues => G::Vue,
            importes => G::Importe, liens => G::Lien, quadrillages => G::Quadrillage,
            annotations => G::Annotation, feuilles => G::Feuille,
            nomenclatures => G::Nomenclature,
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::GenreElement;

    #[test]
    fn genre_des_elements() {
        let mut p = crate::Projet::nouveau("Genres");
        p.niveaux.push(crate::Niveau { id: "rdc".into(), nom: "RDC".into(), altitude: 0.0, origine: None });
        p.ajouter_vue_plan("rdc", 1200.0).unwrap();
        assert_eq!(p.genre_element("rdc"), Some(GenreElement::Niveau));
        assert_eq!(p.genre_element(&p.vues[0].id), Some(GenreElement::Vue));
        assert_eq!(p.genre_element("absent"), None);
    }

    #[test]
    fn noms_distincts() {
        let noms: std::collections::HashSet<_> = GenreElement::TOUS.iter().map(|g| g.nom()).collect();
        assert_eq!(noms.len(), GenreElement::TOUS.len());
    }
}
