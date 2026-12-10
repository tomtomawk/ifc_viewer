//! Modèle natif v0 : le format d'édition, source de vérité d'un projet (voir
//! docs/MODELE.md). Un fichier Revit ou IFC est converti vers ce modèle : ce qui est
//! reconnu devient paramétrique (niveaux, murs, ouvertures, dalles), le reste un élément
//! importé (géométrie figée et propriétés). Chaque élément garde son origine (fichier,
//! identifiant source) pour réimporter une version suivante.
//!
//! Unités : millimètres ; coordonnées du fichier source (Revit : origine interne ; IFC :
//! repère du projet).

pub mod vitrage;
pub mod contextes;
pub mod categories;
pub use categories::{CategorieMateriau, StyleCategorie};
pub mod types_surfaces;
pub mod creation;
pub mod documentation;
pub mod elements;
pub mod famille;
pub mod gabarit;
pub mod gabarits_vues;
pub mod identifiants;
pub mod importes;
pub mod liens;
pub mod motif_tuile;
pub mod placement_surface;
pub mod murs;
pub mod soleil;
pub mod unite;
pub(crate) mod validation;
pub mod volumes;
pub use elements::escalier::{Escalier, GardeCorps, Remplissage};
pub use elements::garde_corps::TypeGardeCorps;
pub use elements::composant::{Composant, TypeComposant};
pub use elements::piece::Piece;
// Noms courts des sous-modules, visibles dans tout `modele` (par `use crate::*`).
#[allow(unused_imports)]
use {
    elements::{cadrage, escalier, pente, site},
    murs::{assemblage, jonctions, retours},
    volumes::{geometrie, solides},
};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Nom du format, en tête de chaque fichier.
pub const FORMAT: &str = "bimedit-modele";
/// Version du schéma ; toute évolution incompatible l'incrémente (migrations).
pub const VERSION: u32 = 1;

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Projet {
    #[serde(default)]
    pub identite: String,
    #[serde(default)]
    pub references_figees: bool,
    pub format: String,
    pub version: u32,
    pub nom: String,
    pub sources: Vec<Source>,
    #[serde(default)]
    pub phases: Vec<String>,
    #[serde(default)]
    pub sous_projets: Vec<String>,
    #[serde(default)]
    pub variantes: Vec<Variante>,
    pub niveaux: Vec<Niveau>,
    pub types_murs: Vec<TypeCompose>,
    pub types_dalles: Vec<TypeCompose>,
    pub types_ouvertures: Vec<TypeOuverture>,
    /// Familles de profils 2D paramétriques du projet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub profils: Vec<famille::profil::Profil>,
    pub murs: Vec<Mur>,
    /// Murs composés : chaque couche y est un mur à part entière (voir [`Assemblage`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assemblages: Vec<Assemblage>,
    /// Matériaux nommés par les couches : couleur et motif de coupe.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub materiaux: Vec<Materiau>,
    /// Épaisseurs des plumes 1 à 12 (mm du papier), copiées du gabarit à la création ;
    /// vide : celles du code (`PLUMES`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plumes: Vec<f64>,
    /// Motifs de hachures du projet (copiés du gabarit à la création ; en plus des motifs
    /// de base du code).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub motifs: Vec<DefinitionMotif>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub placements_surface: BTreeMap<String, Vec<placement_surface::PlacementSurface>>,
    /// Familles de matériaux (mots du nom -> couleur, motifs, apparence), copiées du
    /// gabarit à la création : apparence d'un matériau nommé absent du projet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub familles_materiaux: Vec<crate::gabarit::FamilleMateriau>,
    /// Styles d'objets : par catégorie, matériau par défaut, plumes de coupe et de
    /// projection, type de trait ; copiés du gabarit à la création.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub styles_categories: BTreeMap<CategorieMateriau, StyleCategorie>,
    /// Types de coupe et d'élévation (échelle, profondeur), copiés du gabarit à la
    /// création ; vide : `gabarit::TypeVue::par_defaut`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types_vues: Vec<crate::gabarit::TypeVue>,
    pub ouvertures: Vec<Ouverture>,
    pub dalles: Vec<Dalle>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terrains: Vec<site::Terrain>,
    /// Types de terrain (épaisseur, matériau) ; vide : le type par défaut.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types_terrains: Vec<site::TypeTerrain>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub limites_propriete: Vec<site::LimitePropriete>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub barres: Vec<Barre>,
    /// Types de poutres : profil (ou section rectangulaire), dimensions, matériau.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types_poutres: Vec<elements::poutre::TypeSection>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types_poteaux: Vec<elements::poutre::TypeSection>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub escaliers: Vec<Escalier>,
    /// Pièces : point placé et contour calculé depuis les murs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<Piece>,
    /// Types de composants : familles modélisées chargées (mobilier, équipements).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types_composants: Vec<TypeComposant>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub composants: Vec<Composant>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub garde_corps: Vec<GardeCorps>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types_garde_corps: Vec<TypeGardeCorps>,
    /// Profilés de mur (relief ou creux) et leurs types (`elements::modenature`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modenatures: Vec<elements::modenature::Modenature>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types_modenatures: Vec<elements::modenature::TypeModenature>,
    /// Contexte des éléments dont le format ne porte pas ces propriétés directement.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub contextes: BTreeMap<String, ContexteElement>,
    /// Éléments verrouillés (identifiant → vrai) : ni déplacés, ni modifiés, ni supprimés.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub verrous: BTreeMap<String, bool>,
    /// Éléments démolis (identifiant → phase de démolition).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub demolitions: BTreeMap<String, String>,
    /// Vues du projet (arborescence) : plans d'étage et coupes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vues: Vec<Vue>,
    /// Rangement libre des vues, nomenclatures et feuilles, par identifiant.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rangements_arborescence: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub organisations_arborescence: BTreeMap<String, OrganisationArborescence>,
    /// Filtres de contexte enregistrés par vue ; « 3d » désigne la vue 3D par défaut.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub contextes_vues: BTreeMap<String, contextes::FiltresContextes>,
    /// Gabarits partagés et affectations par vue (« 3d » : vue 3D par défaut).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gabarits_vues: Vec<gabarits_vues::GabaritVue>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub gabarits_vue_affectes: BTreeMap<String, String>,
    /// Derniers réglages du gabarit appliqué à la vue 3D par défaut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub echelle_vue_3d: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poche_vue_3d: Option<String>,
    /// Orientations enregistrées des plans (repère du plan).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub positions_plan: Vec<PositionPlan>,
    /// Rotation du nord géographique par rapport à l'axe Y du projet, en radians.
    #[serde(default)]
    pub orientation_nord: f64,
    /// Coordonnées de l'origine du projet : E/O et N/S (mm, système de coordonnées du
    /// site), cote NGF (mm). Changer la cote NGF remonte ou descend le projet par
    /// rapport au terrain.
    #[serde(default, skip_serializing_if = "origine_nulle_3d")]
    pub coordonnees_origine: [f64; 3],
    /// Lieu géographique du projet (soleil des ombres et du ciel) ; None : Rennes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lieu: Option<soleil::Lieu>,
    /// Réglages de rendu de chaque vue (style, ombres, soleil, ciel), par identifiant de
    /// vue (« 3d » : la vue 3D).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rendus_vues: BTreeMap<String, soleil::RenduVue>,
    pub importes: Vec<ElementImporte>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub liens: Vec<liens::LienIfc>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quadrillages: Vec<documentation::Quadrillage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub annotations: Vec<documentation::Annotation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feuilles: Vec<documentation::Feuille>,
    /// Familles de cartouches et affectation aux feuilles ; absence : cartouche standard.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub familles_cartouches: Vec<documentation::FamilleCartouche>,
    /// Familles d'étiquettes de pièces ; absence : étiquette standard.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub familles_etiquettes: Vec<documentation::FamilleEtiquette>,
    /// Familles des symboles d'annotation (têtes de niveau et de quadrillage, repères de
    /// coupe et d'élévation) ; leur catégorie est celle de leur document.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub familles_symboles: Vec<documentation::FamilleSymbole>,
    /// Famille choisie pour chaque symbole ; absente : symbole standard.
    #[serde(default, skip_serializing_if = "documentation::SymbolesVues::est_vide")]
    pub symboles: documentation::SymbolesVues,
    /// Types de trait du dessin 2D (épaisseur et tirets), affectés aux segments des
    /// polylignes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types_traits: Vec<documentation::TypeTrait>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nomenclatures: Vec<documentation::Nomenclature>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attaches_toitures: BTreeMap<String, std::collections::BTreeSet<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub priorites_jonction: BTreeMap<String,i32>,
    /// Profils d'élévation des murs, par mur indépendant ou assemblage (`murs::profil`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub profils_murs: BTreeMap<String, murs::profil::ProfilMur>,
    /// Ligne d'implantation (justification) choisie à la création d'un mur ou d'un
    /// assemblage ; absente : axe médian.
    pub implantations: BTreeMap<String, assemblage::Reference>,
    /// Paramètres partagés du projet (mm) : repris par les familles qui les déclarent.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parametres_partages: BTreeMap<String, f64>,
    /// Éléments de la source qui n'ont rien donné (sans géométrie, hors du périmètre v0),
    /// comptés par catégorie.
    pub ignores: BTreeMap<String, usize>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct OrganisationArborescence {
    #[serde(default)]
    pub filtre: String,
    #[serde(default)]
    pub trier_rangement: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ContexteElement {
    pub phase: Option<String>,
    pub sous_projet: Option<String>,
    pub variante: Option<String>,
}

/// Poteau ou poutre : axe et type de section (profil ou rectangle), en millimètres.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Barre {
    pub id: String,
    pub nom: String,
    pub genre: GenreBarre,
    pub niveau: String,
    /// Extrémités de l'axe, Z relatif au niveau.
    pub debut: [f64; 3],
    pub fin: [f64; 3],
    /// Type de section : dans `types_poteaux` ou `types_poutres` selon le genre.
    pub type_barre: String,
    /// Orientation en degrés de la section d'un poteau.
    #[serde(default)]
    pub rotation: f64,
    /// Poutre : justification horizontale et arase (champs à plat).
    #[serde(flatten)]
    pub pose: elements::poutre::PosePoutre,
    /// Poteau : sommet attaché à un niveau (`fin[2]` recalé après chaque commande) ;
    /// None : sommet libre à `fin[2]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sommet: Option<elements::poutre::SommetPoteau>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub origine: Option<Origine>,
}
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GenreBarre { Poteau, Poutre }

/// Option de conception ; les identifiants distinguent les options homonymes.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Variante {
    pub id: String,
    pub nom: String,
    pub jeu: String,
    /// Variante affichée par défaut dans son jeu ; à défaut, la première du jeu.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retenue: bool,
}

impl Variante {
    pub fn libelle(&self) -> String {
        if self.jeu.is_empty() { self.nom.clone() } else { format!("{} — {}", self.jeu, self.nom) }
    }
}

/// Fichier d'où vient une partie du projet.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Source {
    /// Clé courte (« s1 ») reprise par les origines.
    pub id: String,
    pub fichier: String,
    /// « RVT » ou « IFC ».
    pub format: String,
    pub octets: u64,
    /// Date de modification du fichier (secondes depuis 1970), 0 si inconnue.
    pub modifie: u64,
}

/// Élément source dont vient un élément du modèle.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Origine {
    pub source: String,
    /// ElementId Revit, ou numéro d'entité STEP (« #123 »).
    pub id: String,
    /// IfcGUID (IFC ; Revit 2024 et suivants).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub guid: Option<String>,
    /// Classe source (`SWall`, `IFCWALL`…).
    pub classe: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Niveau {
    pub id: String,
    pub nom: String,
    /// Altitude, mm.
    pub altitude: f64,
    pub origine: Option<Origine>,
}

/// Couche d'un type composé, de l'extérieur vers l'intérieur (murs) ou du haut vers le
/// bas (dalles).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Couche {
    pub materiau: Option<String>,
    /// Épaisseur, mm.
    pub epaisseur: f64,
    #[serde(default, skip_serializing_if = "FonctionCouche::est_autre")]
    pub fonction: FonctionCouche,
    /// Plume du contour de coupe (1 à 12, table des épaisseurs) ; None : selon la fonction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plume: Option<u8>,
    /// Retour aux insertions : la couche tourne dans les tableaux et le linteau des
    /// ouvertures, dans l'épaisseur du mur, jusqu'au plan « Retour extérieur » ou
    /// « Retour intérieur » de la famille (selon le côté de la couche).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retour: bool,
    /// Ossature : montants (murs) ou solives (dalles) dans l'épaisseur de la couche,
    /// dont le matériau de la couche remplit les travées.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ossature: Option<murs::ossature::Ossature>,
}

/// Épaisseurs des plumes 1 à 12 (mm du papier) par défaut, comme les épaisseurs de
/// lignes de Revit.
pub const PLUMES: [f64; 12] = [0.05, 0.07, 0.09, 0.13, 0.18, 0.25, 0.35, 0.50, 0.70, 1.00, 0.025, 0.04];

impl Couche {
    /// Plume du contour de coupe : la sienne, sinon selon la fonction (structure 5,
    /// isolation 3, finition et autre 2).
    pub fn plume(&self) -> u8 {
        self.plume.unwrap_or(match self.fonction {
            FonctionCouche::Structure => 5,
            FonctionCouche::Isolation => 3,
            _ => 2,
        })
    }
}

/// Rôle d'une couche ; la structure sert de référence d'implantation (axe du porteur).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FonctionCouche {
    Structure,
    Isolation,
    Finition,
    /// Lame d'air : la couche garde son épaisseur, mais reste vide (ni matériau ni
    /// remplissage en 3D, ni contour propre en coupe).
    LameAir,
    /// Membrane : couche sans épaisseur (0 mm) qui porte un matériau (film, revêtement,
    /// surface d'un terre-plein) ; ni volume ni bande de coupe.
    Membrane,
    #[default]
    Autre,
}

impl FonctionCouche {
    pub const TOUTES: [FonctionCouche; 6] = [Self::Structure, Self::Isolation, Self::Finition, Self::LameAir, Self::Membrane, Self::Autre];

    fn est_autre(&self) -> bool {
        *self == Self::Autre
    }

    pub fn libelle(self) -> &'static str {
        match self {
            Self::Structure => "Structure",
            Self::Isolation => "Isolation",
            Self::Finition => "Finition",
            Self::LameAir => "Lame d'air",
            Self::Membrane => "Membrane",
            Self::Autre => "Autre",
        }
    }
}

/// Motif d'un matériau, en coupe (poché) ou en surface : hachures nommées (définies dans
/// le projet ou le gabarit, éditables), aplat, ligne d'isolant ou rien.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MotifCoupe {
    /// Hachures « Diagonales ».
    #[default]
    Diagonales,
    /// Hachures « Croisées ».
    Croisees,
    /// Aplat de la couleur.
    Uni,
    /// Rien (premier plan seulement).
    Vide,
    /// Ligne d'isolant en boucles au milieu de la couche (coupe, premier plan).
    Isolation,
    /// Hachures nommées (`Projet::motifs`, gabarit).
    Perso(String),
}

impl MotifCoupe {
    #[allow(dead_code)] // réservé à un futur éditeur de matériaux
    pub const TOUS: [MotifCoupe; 5] = [Self::Diagonales, Self::Croisees, Self::Uni, Self::Vide, Self::Isolation];

    pub fn libelle(&self) -> &str {
        match self {
            Self::Diagonales => "Diagonales",
            Self::Croisees => "Croisées",
            Self::Uni => "Uni",
            Self::Vide => "Aucun",
            Self::Isolation => "Isolation",
            Self::Perso(n) => n,
        }
    }

    /// Nom de la définition de hachures, pour un motif de hachures.
    pub fn nom_hachures(&self) -> Option<&str> {
        match self {
            Self::Diagonales => Some("Diagonales"),
            Self::Croisees => Some("Croisées"),
            Self::Perso(n) => Some(n),
            _ => None,
        }
    }

    /// Motif de hachures d'après son nom (les deux de base gardent leur variante).
    pub fn hachures(nom: &str) -> MotifCoupe {
        match nom {
            "Diagonales" => Self::Diagonales,
            "Croisées" => Self::Croisees,
            n => Self::Perso(n.to_string()),
        }
    }
}

/// Famille de traits parallèles d'un motif de hachures, comme dans Revit : angle (degrés),
/// pas entre traits, glissement d'un trait au suivant, origine et tirets (longueurs
/// positives : traits, négatives : blancs ; vide : trait continu), en mm du papier.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct LigneMotif {
    pub angle: f64,
    pub pas: f64,
    #[serde(default, skip_serializing_if = "est_nul")]
    pub glissement: f64,
    #[serde(default, skip_serializing_if = "origine_nulle")]
    pub origine: [f64; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tirets: Vec<f64>,
}

fn est_nul(x: &f64) -> bool {
    *x == 0.0
}

fn origine_nulle(o: &[f64; 2]) -> bool {
    o[0] == 0.0 && o[1] == 0.0
}

fn origine_nulle_3d(o: &[f64; 3]) -> bool {
    o.iter().all(|x| *x == 0.0)
}

/// Phase des éléments du site (terrains, limites de propriété), créée par défaut.
pub const PHASE_EXISTANT: &str = "Existant";

/// Genre d'un motif de hachures, comme dans Revit : de dessin (mesures en mm du papier,
/// même densité à toute échelle ; seul admis en coupe) ou de modèle (mesures en mm réels :
/// carrelage, bardage, suit la taille de l'élément).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum GenreMotif {
    #[default]
    Dessin,
    Modele,
}

/// Motif de hachures nommé : familles de traits ; un motif dessiné garde aussi sa tuile
/// (dessin d'origine, réédité dans l'éditeur de hachures), dont `lignes` est déduit.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct DefinitionMotif {
    #[serde(default)]
    pub id: String,
    pub nom: String,
    /// Absent : de dessin.
    #[serde(default)]
    pub genre: GenreMotif,
    pub lignes: Vec<LigneMotif>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tuile: Option<motif_tuile::TuileMotif>,
}

impl DefinitionMotif {
    /// Motifs de base, toujours disponibles.
    pub fn base() -> Vec<DefinitionMotif> {
        let l = |angle: f64, pas: f64| LigneMotif { angle, pas, glissement: 0.0, origine: [0.0, 0.0], tirets: Vec::new() };
        vec![
            DefinitionMotif { id: noyau::uuid::uuid(), nom: "Diagonales".into(), genre: GenreMotif::Dessin, lignes: vec![l(45.0, 2.0)], tuile: None },
            DefinitionMotif { id: noyau::uuid::uuid(), nom: "Croisées".into(), genre: GenreMotif::Dessin, lignes: vec![l(45.0, 1.5), l(-45.0, 1.5)], tuile: None },
        ]
    }
}

/// Matériau nommé par les couches (`Couche::materiau`), comme les graphismes d'un
/// matériau Revit (sans ombrage à part) : motifs de surface et de coupe, chacun en
/// premier plan et en arrière-plan (motif et couleur). L'arrière-plan de surface, uni par
/// défaut, donne la couleur des faces.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Materiau {
    #[serde(default)]
    pub id: String,
    pub nom: String,
    /// Surface, arrière-plan : couleur (sRGB) ; aussi la couleur du style Réaliste.
    pub couleur: [u8; 3],
    /// Surface, arrière-plan : motif (None : uni ; uni ou hachures).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface_fond_motif: Option<MotifCoupe>,
    /// Surface, premier plan : motif (None : aucun) et couleur (None : gris foncé).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface_motif: Option<MotifCoupe>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface_couleur: Option<[u8; 3]>,
    /// Coupe, premier plan : motif et couleur (None : encre par défaut du motif).
    #[serde(default)]
    pub motif: MotifCoupe,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupe_couleur: Option<[u8; 3]>,
    /// Coupe, arrière-plan : couleur (None : blanc) et motif (None : uni ; uni ou
    /// hachures).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupe_fond: Option<[u8; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupe_fond_motif: Option<MotifCoupe>,
    /// Apparence de rendu (onglet Apparence) : réglages physiques et textures.
    #[serde(default, skip_serializing_if = "Apparence::est_defaut")]
    pub apparence: Apparence,
}

/// Cartes de texture d'une apparence, comme les ressources d'apparence Revit.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CarteTexture {
    Couleur,
    Rugosite,
    Metallique,
    Relief,
    Normale,
    Occlusion,
    Transparence,
    Decoupe,
    Emission,
}

impl CarteTexture {
    pub const TOUTES: [CarteTexture; 9] = [Self::Couleur, Self::Rugosite, Self::Metallique, Self::Relief, Self::Normale, Self::Occlusion, Self::Transparence, Self::Decoupe, Self::Emission];
    pub fn libelle(self) -> &'static str {
        match self {
            Self::Couleur => "Couleur (albédo)",
            Self::Rugosite => "Rugosité",
            Self::Metallique => "Métallique",
            Self::Relief => "Relief (hauteur)",
            Self::Normale => "Normales",
            Self::Occlusion => "Occlusion ambiante",
            Self::Transparence => "Transparence",
            Self::Decoupe => "Découpe",
            Self::Emission => "Émission",
        }
    }
}

/// Une texture : image et placement sur les faces (taille réelle en mm, décalage, rotation).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Texture {
    pub chemin: String,
    #[serde(default = "Texture::taille_defaut")]
    pub largeur: f64,
    #[serde(default = "Texture::taille_defaut")]
    pub hauteur: f64,
    #[serde(default)]
    pub decalage: [f64; 2],
    #[serde(default)]
    pub rotation: f64,
    /// Intensité de la carte (0 à 1).
    #[serde(default = "Texture::intensite_defaut")]
    pub intensite: f32,
    #[serde(default)]
    pub inverser: bool,
    /// Anti-répétition : deux échantillonnages tournés, mélangés selon un bruit à grande
    /// échelle (motif répété invisible au loin).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub anti_repetition: bool,
    /// Carte de relief : profondeur de la parallaxe (mm) pour toute la plage de gris.
    #[serde(default = "Texture::profondeur_defaut")]
    pub profondeur: f64,
}

impl Texture {
    fn taille_defaut() -> f64 { 1000.0 }
    fn intensite_defaut() -> f32 { 1.0 }
    fn profondeur_defaut() -> f64 { 10.0 }
    pub fn nouvelle(chemin: String) -> Self {
        Texture { chemin, largeur: 1000.0, hauteur: 1000.0, decalage: [0.0, 0.0], rotation: 0.0, intensite: 1.0, inverser: false, anti_repetition: false, profondeur: 10.0 }
    }
}

/// Apparence de rendu d'un matériau : réglages physiques et cartes de texture.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Apparence {
    /// Teinte multipliée à la carte de couleur (None : couleur du matériau).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teinte: Option<[u8; 3]>,
    #[serde(default = "Apparence::rugosite_defaut")]
    pub rugosite: f32,
    #[serde(default)]
    pub metallique: f32,
    /// Transparence globale (0 opaque, 1 invisible).
    #[serde(default)]
    pub transparence: f32,
    #[serde(default = "Apparence::refraction_defaut")]
    pub refraction: f32,
    /// Luminance propre (cd/m²).
    #[serde(default)]
    pub emission: f32,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub textures: std::collections::BTreeMap<CarteTexture, Texture>,
    /// Herbe en volume : hauteur des brins (mm), 0 : surface plate (style Réaliste).
    #[serde(default, skip_serializing_if = "est_nul_f32")]
    pub herbe: f32,
}

fn est_nul_f32(v: &f32) -> bool { *v == 0.0 }

impl Default for Apparence {
    fn default() -> Self {
        Apparence { teinte: None, rugosite: 0.5, metallique: 0.0, transparence: 0.0, refraction: 1.5, emission: 0.0, textures: Default::default(), herbe: 0.0 }
    }
}

impl Apparence {
    fn rugosite_defaut() -> f32 { 0.5 }
    fn refraction_defaut() -> f32 { 1.5 }
    pub fn est_defaut(&self) -> bool { *self == Self::default() }
}

/// Un arrière-plan est uni ou hachuré (ni vide ni isolant).
fn arriere_plan_valide(m: &MotifCoupe) -> bool {
    !matches!(m, MotifCoupe::Vide | MotifCoupe::Isolation)
}

impl Materiau {
    /// Encre du motif de coupe.
    pub fn encre_coupe(&self) -> [u8; 3] {
        self.coupe_couleur.unwrap_or(match &self.motif {
            MotifCoupe::Croisees => [110, 95, 40],
            MotifCoupe::Uni => self.couleur,
            _ => [70, 70, 70],
        })
    }

    /// Arrière-plan de coupe : motif (uni ou hachures) et couleur (blanc par défaut).
    pub fn fond_coupe(&self) -> (MotifCoupe, [u8; 3]) {
        let motif = self.coupe_fond_motif.clone().filter(arriere_plan_valide).unwrap_or(MotifCoupe::Uni);
        (motif, self.coupe_fond.unwrap_or([255, 255, 255]))
    }

    /// Arrière-plan de surface : motif (uni par défaut, ou hachures).
    pub fn fond_surface(&self) -> MotifCoupe {
        self.surface_fond_motif.clone().filter(arriere_plan_valide).unwrap_or(MotifCoupe::Uni)
    }

    /// Encre du motif de surface.
    pub fn encre_surface(&self) -> [u8; 3] {
        self.surface_couleur.unwrap_or([90, 90, 90])
    }
}

/// Mur composé dont chaque couche est un mur indépendant (son type monocouche, ses
/// contraintes de hauteur, sa phase, son sous-projet), regroupé pour être sélectionné,
/// tracé et hébergé ensemble. Une ouverture dont `mur` vaut l'identifiant de
/// l'assemblage traverse toutes ses couches.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Assemblage {
    pub id: String,
    pub nom: String,
    /// Type composé d'origine (couches de l'extérieur vers l'intérieur).
    pub type_mur: String,
    /// Murs des couches, de l'extérieur vers l'intérieur.
    pub couches: Vec<String>,
    pub origine: Option<Origine>,
}

/// Type de mur ou de dalle : ses couches.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TypeCompose {
    pub id: String,
    pub nom: String,
    pub couches: Vec<Couche>,
    /// Couches lues dans la source (false : une couche unique de l'épaisseur totale,
    /// détail non disponible).
    pub couches_detaillees: bool,
    /// Catégorie d'un type de mur (paramètre de type) ; absente : selon le nombre de
    /// couches. Sans objet pour les éléments horizontaux.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categorie: Option<CategorieMur>,
    pub origine: Option<Origine>,
    /// Sorte d'élément horizontal du type (`types_dalles` : dalle, sol, toiture, plafond,
    /// terre-plein), pour le ranger dans l'onglet de sa sorte ; absente : type d'un mur ou d'un
    /// terrain (un type d'élément horizontal sans sorte n'apparaît dans aucun onglet).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sorte: Option<SorteDalle>,
}

impl TypeCompose {
    pub fn epaisseur(&self) -> f64 {
        self.couches.iter().map(|c| c.epaisseur).sum()
    }

    /// Catégorie du type de mur : celle du paramètre de type, sinon mur composé s'il a
    /// plusieurs couches, mur sinon.
    pub fn categorie_mur(&self) -> CategorieMur {
        self.categorie.unwrap_or(if self.couches.len() > 1 { CategorieMur::Compose } else { CategorieMur::Mur })
    }
}

/// Catégorie d'un type de mur : mur, mur composé ou cloison.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CategorieMur {
    Mur,
    Compose,
    Cloison,
}

impl CategorieMur {
    pub const TOUTES: [CategorieMur; 3] = [Self::Mur, Self::Compose, Self::Cloison];

    pub fn nom(self) -> &'static str {
        match self {
            Self::Mur => "Mur",
            Self::Compose => "Mur composé",
            Self::Cloison => "Cloison",
        }
    }

    pub fn aide(self) -> &'static str {
        match self {
            Self::Mur => "Mur d'une seule matière : voile, maçonnerie",
            Self::Compose => "Mur à plusieurs couches (enduit, isolant, structure, finition)",
            Self::Cloison => "Cloison de distribution, non porteuse",
        }
    }
}

/// Axe d'un mur dans le plan (x, y en mm) : ligne médiane de son épaisseur.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(tag = "forme", rename_all = "snake_case")]
pub enum Axe {
    Droit { debut: [f64; 2], fin: [f64; 2] },
    /// Arc de `debut` à `fin` autour de `centre`, dans le sens trigonométrique si
    /// `direct`.
    Arc { debut: [f64; 2], fin: [f64; 2], centre: [f64; 2], direct: bool },
}

impl Axe {
    /// Rayon et angles (début, balayage signé) d'un arc.
    fn arc(&self) -> Option<(f64, f64, f64)> {
        let Axe::Arc { debut, fin, centre, direct } = *self else { return None };
        Some(Axe::parametres_arc(debut, fin, centre, direct))
    }

    /// Rayon et angles (début, balayage signé) de l'arc de `debut` à `fin` autour de `centre`.
    fn parametres_arc(debut: [f64; 2], fin: [f64; 2], centre: [f64; 2], direct: bool) -> (f64, f64, f64) {
        let r = ((debut[0] - centre[0]).powi(2) + (debut[1] - centre[1]).powi(2)).sqrt();
        let a0 = (debut[1] - centre[1]).atan2(debut[0] - centre[0]);
        let a1 = (fin[1] - centre[1]).atan2(fin[0] - centre[0]);
        let mut balayage = a1 - a0;
        let tour = std::f64::consts::TAU;
        if direct {
            balayage = balayage.rem_euclid(tour);
        } else {
            balayage = -(-balayage).rem_euclid(tour);
        }
        (r, a0, balayage)
    }

    pub fn longueur(&self) -> f64 {
        match *self {
            Axe::Droit { debut, fin } => ((fin[0] - debut[0]).powi(2) + (fin[1] - debut[1]).powi(2)).sqrt(),
            Axe::Arc { .. } => self.arc().map_or(0.0, |(r, _, b)| r * b.abs()),
        }
    }

    /// Abscisse curviligne de la projection de `p` sur l'axe (bornée à l'axe).
    pub fn abscisse(&self, p: [f64; 2]) -> f64 {
        match *self {
            Axe::Droit { debut, fin } => {
                let (dx, dy) = (fin[0] - debut[0], fin[1] - debut[1]);
                let l = (dx * dx + dy * dy).sqrt().max(1e-12);
                (((p[0] - debut[0]) * dx + (p[1] - debut[1]) * dy) / l).clamp(0.0, l)
            }
            Axe::Arc { centre, .. } => {
                let (r, a0, b) = self.arc().unwrap_or((0.0, 0.0, 0.0));
                let a = (p[1] - centre[1]).atan2(p[0] - centre[0]);
                let d = (a - a0) * b.signum();
                (d.rem_euclid(std::f64::consts::TAU) * r).min(self.longueur())
            }
        }
    }
}

/// Haut d'un mur : hauteur libre, ou attaché à un niveau (avec décalage).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "contrainte", rename_all = "snake_case")]
pub enum Haut {
    Libre { hauteur: f64 },
    Niveau { niveau: String, decalage: f64 },
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Mur {
    /// None : modèle principal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variante: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sous_projet: Option<String>,
    pub id: String,
    pub nom: String,
    pub type_mur: String,
    /// Assemblage dont ce mur est une couche ; None : mur indépendant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assemblage: Option<String>,
    /// Niveau de base et décalage de la base (mm).
    pub niveau: String,
    pub decalage_bas: f64,
    pub haut: Haut,
    pub axe: Axe,
    pub origine: Option<Origine>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GenreOuverture {
    Porte,
    Fenetre,
    /// Ouverture libre sans menuiserie.
    Libre,
}

/// Type de porte, de fenêtre ou d'ouverture libre : dimensions de la baie qu'il ouvre et
/// sa famille modélisée (obligatoire ; une ouverture libre est une famille d'un seul vide).
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TypeOuverture {
    pub id: String,
    pub nom: String,
    pub genre: GenreOuverture,
    pub largeur: f64,
    pub hauteur: f64,
    pub modele: famille::modelee::FamilleModelee,
    pub origine: Option<Origine>,
    /// Famille qui regroupe ce type dans l'arborescence ; absente : le nom du type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub famille_nom: Option<String>,
}

impl TypeOuverture {
    /// Nom de la famille du type (le nom du type à défaut).
    pub fn nom_famille(&self) -> &str {
        self.famille_nom.as_deref().filter(|n| !n.trim().is_empty()).unwrap_or(&self.nom)
    }
}

/// Ouverture hébergée par un mur : baie rectangulaire à travers toute son épaisseur.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Ouverture {
    pub id: String,
    pub nom: String,
    pub genre: GenreOuverture,
    pub mur: String,
    pub type_ouverture: Option<String>,
    /// Abscisse du milieu de la baie le long de l'axe du mur, depuis son début (mm).
    pub abscisse: f64,
    pub largeur: f64,
    pub hauteur: f64,
    /// Hauteur du bas de la baie au-dessus du niveau du mur (mm).
    pub allege: f64,
    /// Menuiserie telle que lue (affichage, en attendant des familles paramétriques).
    pub representation: Option<Maillage>,
    /// Valeurs des paramètres d'occurrence de sa famille (mm).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub valeurs: BTreeMap<String, f64>,
    /// Matériaux des paramètres matériau d'occurrence de sa famille.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub materiaux: BTreeMap<String, String>,
    /// Famille retournée : intérieur et extérieur échangés (sens d'ouverture).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retournee: bool,
    /// Famille inversée : gauche et droite échangées (main).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inversee: bool,
    pub origine: Option<Origine>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Dalle {
    /// None : modèle principal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variante: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sous_projet: Option<String>,
    pub id: String,
    pub nom: String,
    pub type_dalle: String,
    pub niveau: String,
    /// Dalle, sol, plafond ou toiture (même élément, nom et référence d'altitude
    /// différents).
    #[serde(default, skip_serializing_if = "SorteDalle::est_dalle")]
    pub sorte: SorteDalle,
    /// Altitude (mm) : dessus pour dalle/sol, sous-face pour plafond, égout pour toiture.
    pub decalage: f64,
    /// Contours dans le plan (mm) : extérieurs et trous, règle pair-impair.
    pub contours: Vec<Vec<[f64; 2]>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub croquis: Vec<elements::croquis_dalle::CroquisContour>,
    /// Pente (degrés) des arêtes qui la définissent, en regard des sommets de `contours` :
    /// `pentes[c][k]` pour l'arête du sommet k au suivant. Vide : élément plan.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pentes: Vec<Vec<Option<f64>>>,
    /// Terre-plein : les talus partent de l'arête du dessus (le remblai couvre la
    /// tranche) ; sinon de la sous-face.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub talus_dessus: bool,
    /// Terre-plein en déblai : arêtes dont la fouille talutée est remblayée jusqu'à
    /// l'arête (`remblais[c][k]`, en regard de `pentes`). Vide : aucune.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remblais: Vec<Vec<bool>>,
    /// Terre-plein : type de terrain de son remblai (None : type « remblai » par défaut).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_remblai: Option<String>,
    /// Terre-plein : terrain de référence, seul calé et creusé (None : tous les terrains).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terrain: Option<String>,
    pub origine: Option<Origine>,
}

/// Sorte d'élément horizontal.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum SorteDalle {
    #[default]
    Dalle,
    Sol,
    Plafond,
    Toiture,
    /// Plate-forme remblayée : ses arêtes portent un talus, le remblai descend jusqu'au
    /// terrain naturel (voir `elements::terre_plein`).
    TerrePlein,
}

impl SorteDalle {
    pub const TOUTES: [SorteDalle; 5] = [Self::Dalle, Self::Sol, Self::Plafond, Self::Toiture, Self::TerrePlein];

    pub fn est_dalle(&self) -> bool {
        *self == Self::Dalle
    }

    pub fn nom(self) -> &'static str {
        match self {
            Self::Dalle => "Dalle",
            Self::Sol => "Sol",
            Self::Plafond => "Plafond",
            Self::Toiture => "Toiture",
            Self::TerrePlein => "Terre-plein",
        }
    }

    /// Catégorie de l'arborescence (familles), comme dans Revit.
    pub fn categorie(self) -> &'static str {
        match self {
            Self::Dalle | Self::Sol => "Sols",
            Self::TerrePlein => "Terre-pleins",
            Self::Plafond => "Plafonds",
            Self::Toiture => "Toits",
        }
    }

    /// Le plafond se référence par sa sous-face. La toiture se référence par le dessus à l’égout.
    pub fn sous_face(self) -> bool {
        self == Self::Plafond
    }

    /// Les arêtes peuvent définir une pente (toiture, plafond rampant).
    pub fn pente_possible(self) -> bool {
        matches!(self, Self::Plafond | Self::Toiture)
    }

    /// Les arêtes peuvent porter un talus (terre-plein) : angle rangé dans `pentes`.
    pub fn talus(self) -> bool {
        self == Self::TerrePlein
    }

    /// Les arêtes portent une pente ou un talus, réglé arête par arête.
    pub fn aretes_reglables(self) -> bool {
        self.pente_possible() || self.talus()
    }
}

impl Dalle {
    /// Décalages (bas, haut) de l'épaisseur `e` par rapport à la surface de référence :
    /// sous-face (plafond, toiture) ou dessus (dalle, sol).
    pub fn decalages_couches(&self, e: f64) -> (f64, f64) {
        if self.sorte.sous_face() { (0.0, e) } else { (-e, 0.0) }
    }

    /// Pente de l'arête `k` du contour `c` (degrés), si elle en définit une.
    pub fn pente(&self, c: usize, k: usize) -> Option<f64> {
        self.pentes.get(c).and_then(|p| p.get(k)).copied().flatten()
    }

    /// Fixe la pente d'une arête (None : arête sans pente) ; vide `pentes` si plus
    /// aucune arête n'en porte.
    pub fn definir_pente(&mut self, c: usize, k: usize, pente: Option<f64>) {
        if self.pentes.len() < self.contours.len() {
            self.pentes.resize(self.contours.len(), Vec::new());
        }
        let n = self.contours.get(c).map_or(0, |x| x.len());
        if k >= n {
            return;
        }
        self.pentes[c].resize(n, None);
        self.pentes[c][k] = pente;
        if self.pentes.iter().flatten().all(|p| p.is_none()) {
            self.pentes.clear();
        }
    }

    /// La fouille de l'arête `k` du contour `c` est remblayée jusqu'à l'arête.
    pub fn remblaye(&self, c: usize, k: usize) -> bool {
        self.remblais.get(c).and_then(|r| r.get(k)).copied().unwrap_or(false)
    }

    /// Remblaie (ou non) la fouille d'une arête ; vide `remblais` si plus aucune ne l'est.
    pub fn definir_remblai(&mut self, c: usize, k: usize, oui: bool) {
        if self.remblais.len() < self.contours.len() {
            self.remblais.resize(self.contours.len(), Vec::new());
        }
        let n = self.contours.get(c).map_or(0, |x| x.len());
        if k >= n {
            return;
        }
        self.remblais[c].resize(n, false);
        self.remblais[c][k] = oui;
        if !self.remblais.iter().flatten().any(|r| *r) {
            self.remblais.clear();
        }
    }
}

/// Orientation enregistrée d'un plan : nom et angle du plan par rapport au nord du
/// modèle (degrés).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct PositionPlan {
    #[serde(default)]
    pub id: String,
    pub nom: String,
    pub angle: f64,
}

/// Vue du projet, comme dans l'arborescence de Revit.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Vue {
    pub id: String,
    pub nom: String,
    /// Type de vue (« Coupe de bâtiment », « Élévation extérieure »…), vide : aucun.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub type_vue: String,
    /// Dénominateur de l'échelle (100 : 1:100).
    pub echelle: f64,
    /// Rotation du plan en radians, indépendante des coordonnées des annotations.
    #[serde(default, skip_serializing_if = "est_zero")]
    pub orientation_plan: f64,
    /// État de la coupe dans la vue ; absent dans les anciens projets : active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupe_active: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poche_vue: Option<String>,
    /// Identifiants des éléments masqués uniquement dans cette vue.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elements_masques: Vec<String>,
    /// Périmètre de cadrage d'un plan, en coordonnées du modèle (mm).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contour_cadrage: Vec<[f64; 2]>,
    /// Autre vue en plan affichée en arrière-plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fond_plan: Option<String>,
    /// Limite haute relative à un niveau, pour les éléments en projection au-dessus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limite_haute_niveau: Option<String>,
    #[serde(default = "limite_haute_defaut")]
    pub limite_haute_decalage: f64,
    /// Niveau de détail : visibilité des éléments des familles (absent : moyen).
    #[serde(default, skip_serializing_if = "est_moyen")]
    pub niveau_detail: famille::modelee::NiveauDetail,
    #[serde(flatten)]
    pub genre: GenreVue,
}

fn est_zero(v: &f64) -> bool { *v == 0.0 }
fn est_moyen(d: &famille::modelee::NiveauDetail) -> bool { *d == famille::modelee::NiveauDetail::Moyen }
fn champ_camera_defaut() -> f64 { 50.0 }
fn limite_haute_defaut() -> f64 { 2800.0 }

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "genre", rename_all = "snake_case")]
pub enum GenreVue {
    /// Plan d'étage : coupe horizontale à `coupe` mm au-dessus du niveau (limite haute) ;
    /// limite basse : `bas_decalage` mm au-dessus du niveau `bas_niveau`. Les éléments
    /// qui se terminent à la limite basse ne sont pas montrés (sauf les éléments
    /// horizontaux, qui appartiennent au niveau).
    Plan { niveau: String, coupe: f64, bas_niveau: String, bas_decalage: f64 },
    /// Coupe verticale le long de la ligne `debut` → `fin` (mm, plan) ; on regarde vers
    /// la gauche de la ligne (comme une coupe Revit tracée de gauche à droite regarde
    /// vers le haut), sur `profondeur` mm, entre les deux bouts de la ligne. Une
    /// élévation est la même vue sans poché : rien n'est coupé, on voit depuis la ligne.
    Coupe {
        debut: [f64; 2],
        fin: [f64; 2],
        profondeur: f64,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        elevation: bool,
    },
    /// Vue caméra (vue 3D enregistrée, vue piéton) : œil, point visé (mm, repère du
    /// projet, z depuis le niveau 0) et champ de vision vertical (degrés).
    Camera {
        oeil: [f64; 3],
        cible: [f64; 3],
        #[serde(default = "champ_camera_defaut")]
        champ: f64,
    },
    /// Vue de dessin (détails, légendes) : dessin 2D sans le modèle, dans son propre plan
    /// (x, y en mm, comme un plan vu de dessus à l'altitude 0).
    Dessin {},
}

/// Élément non reconnu : géométrie figée, déplaçable mais pas modifiable dans sa forme.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ElementImporte {
    pub id: String,
    pub nom: String,
    pub categorie: String,
    pub niveau: Option<String>,
    pub maillage: Maillage,
    /// Pourquoi l'élément n'est pas paramétrique.
    pub raison: String,
    pub origine: Option<Origine>,
    #[serde(flatten)] pub donnees: importes::DonneesImportees,
}

/// Maillage indexé (mm).
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Maillage {
    pub sommets: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
}

impl Maillage {
    /// Maillage indexé d'une soupe de triangles (sommets fusionnés à 10⁻³ mm).
    pub fn depuis_triangles(tris: &[[glam::DVec3; 3]]) -> Maillage {
        let mut m = Maillage::default();
        let mut index: std::collections::HashMap<[i64; 3], u32> = std::collections::HashMap::new();
        for t in tris {
            let ids = t.map(|p| {
                let cle = [p.x, p.y, p.z].map(|c| (c * 1000.0).round() as i64);
                *index.entry(cle).or_insert_with(|| {
                    m.sommets.push([p.x, p.y, p.z]);
                    (m.sommets.len() - 1) as u32
                })
            });
            if ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2] {
                m.triangles.push(ids);
            }
        }
        m
    }
}

impl Projet {
    /// Les valeurs graphiques d'un projet partagé ne dépendent plus du poste lecteur.
    pub fn figer_references(&mut self) {
        if self.references_figees{return;}
        self.plumes=self.epaisseurs_plumes();
        for mut motif in DefinitionMotif::base() {
            if !self.motifs.iter().any(|m|m.nom==motif.nom){
                motif.id=identifiant("motif-fige",&format!("{}:{}",self.identite,motif.nom));self.motifs.push(motif);
            }
        }
        self.completer_materiaux();self.references_figees=true;
    }
    /// Projet vide : phases Existant et Projet (les nouveaux éléments vont dans la
    /// dernière), sous-projet A.
    pub fn nouveau(nom: &str) -> Projet {
        Projet { identite: noyau::uuid::uuid(), format: FORMAT.into(), version: VERSION, nom: nom.into(), phases: vec![PHASE_EXISTANT.into(), "Projet".into()], sous_projets: vec!["A".into()], ..Default::default() }
    }

    /// Cote NGF de l'origine du projet (mm).
    pub fn ngf(&self) -> f64 {
        self.coordonnees_origine[2]
    }

    /// Type d'un terrain : le sien, sinon le premier du projet, sinon le type par défaut.
    pub fn type_terrain(&self, t: &site::Terrain) -> site::TypeTerrain {
        let types = self.types_terrains_disponibles();
        t.type_terrain.as_ref().and_then(|id| types.iter().find(|x| &x.id == id)).or(types.first()).cloned().unwrap_or_else(site::TypeTerrain::defaut)
    }

    /// Type de terrain du remblai d'un terre-plein : le sien, sinon le type « remblai »
    /// des types proposés, sinon un type Remblai par défaut.
    pub fn type_remblai(&self, d: &Dalle) -> site::TypeTerrain {
        let types = self.types_terrains_disponibles();
        let voulu = d.type_remblai.as_deref().unwrap_or("remblai");
        types.into_iter().find(|t| t.id == voulu).unwrap_or_else(|| site::TypeTerrain { id: "remblai".into(), nom: "Remblai".into(), epaisseur: 1000.0, materiau: Some("Remblai".into()), couches: Vec::new() })
    }

    /// Types de terrain proposés : ceux du projet, sinon le type par défaut du code. Le
    /// gabarit n'est pas relu : il n'amorce que la création d'un projet (`depuis_gabarit`).
    pub fn types_terrains_disponibles(&self) -> Vec<site::TypeTerrain> {
        if !self.types_terrains.is_empty() {
            return self.types_terrains.clone();
        }
        vec![site::TypeTerrain::defaut()]
    }

    /// Un projet sans type de terrain reçoit le type par défaut du code avant qu'on en
    /// affecte ou en modifie un (jamais ceux du gabarit).
    pub fn fixer_types_terrains(&mut self) {
        if self.types_terrains.is_empty() {
            self.types_terrains = vec![site::TypeTerrain::defaut()];
        }
    }

    /// Range un élément du site nouvellement créé dans la phase Existant (créée au
    /// besoin, en premier), sauf s'il a déjà un contexte.
    pub fn ranger_existant(&mut self, id: &str) {
        if !self.phases.iter().any(|p| p == PHASE_EXISTANT) {
            if self.phases.is_empty() { self.phases.push("Projet".into()); }
            self.phases.insert(0, PHASE_EXISTANT.into());
        }
        self.contextes.entry(id.into()).or_insert_with(|| ContexteElement { phase: Some(PHASE_EXISTANT.into()), ..Default::default() });
    }

    /// Projet amorcé par le gabarit : niveaux, types, profils, plumes, motifs, familles de
    /// matériaux, types de vues. Le gabarit n'est plus lu ensuite (`docs/AGENTS.md`).
    pub fn depuis_gabarit(nom: &str, g: &crate::gabarit::Gabarit) -> Projet {
        let mut p = Projet::nouveau(nom);
        for n in &g.niveaux {
            p.niveaux.push(Niveau { id: identifiant("niveau", &format!("gabarit:{}", n.nom)), nom: n.nom.clone(), altitude: n.altitude, origine: None });
        }
        // chaque niveau du gabarit a son plan d'étage dès l'ouverture du fichier
        for id in p.niveaux.iter().map(|n| n.id.clone()).collect::<Vec<_>>() {
            let _ = p.ajouter_vue_plan(&id, 1200.0);
        }
        for t in &g.types_murs {
            p.types_murs.push(TypeCompose { sorte: None, id: identifiant("type-mur", &format!("gabarit:{}", t.nom)), nom: t.nom.clone(), couches: t.couches.clone(), categorie: t.categorie, couches_detaillees: true, origine: None });
        }
        // types d'éléments horizontaux : copiés une fois, avec leur sorte
        for t in &g.types_surfaces {
            p.types_dalles.push(TypeCompose { id: identifiant("type-dalle", &format!("gabarit:{:?}:{}", t.sorte, t.nom)), nom: t.nom.clone(), couches: t.couches.clone(), categorie: None, couches_detaillees: true, origine: None, sorte: Some(t.sorte) });
        }
        p.types_traits = g.types_traits.clone();
        p.profils = g.profils.iter().cloned().map(|mut p| { p.id = identifiant("profil", &format!("gabarit:{}", p.nom)); p }).collect();
        for t in &g.types_ouvertures {
            p.types_ouvertures.push(TypeOuverture { id: identifiant("type-ouverture", &format!("gabarit:{}", t.nom)), nom: t.nom.clone(), genre: t.famille.genre, largeur: t.largeur, hauteur: t.hauteur, modele: t.famille.clone(), origine: None, famille_nom: None });
        }
        p.types_terrains = g.types_terrains.clone();
        // types de poteaux et de poutres : profil désigné par son nom dans le gabarit
        let section = |t: &elements::poutre::TypeSection, sorte: &str| elements::poutre::TypeSection {
            id: identifiant(sorte, &format!("gabarit:{}", t.nom)),
            profil: t.profil.as_ref().map(|nom| identifiant("profil", &format!("gabarit:{nom}"))),
            ..t.clone()
        };
        p.types_poteaux = g.types_poteaux.iter().map(|t| section(t, "type-poteau")).collect();
        p.types_poutres = g.types_poutres.iter().map(|t| section(t, "type-poutre")).collect();
        p.plumes = g.plumes.clone();
        p.motifs = g.motifs.iter().cloned().map(|mut m| { m.id = identifiant("motif", &format!("gabarit:{}", m.nom)); m }).collect();
        p.familles_materiaux = g.materiaux.clone();
        p.styles_categories = g.styles_categories.clone();
        p.types_vues = g.types_vues.clone();
        p.completer_materiaux();
        p
    }

    pub fn niveau(&self, id: &str) -> Option<&Niveau> {
        self.niveaux.iter().find(|n| n.id == id)
    }

    pub fn type_mur(&self, id: &str) -> Option<&TypeCompose> {
        self.types_murs.iter().find(|t| t.id == id)
    }

    pub fn assemblage(&self, id: &str) -> Option<&Assemblage> {
        self.assemblages.iter().find(|a| a.id == id)
    }

    pub fn materiau(&self, nom: &str) -> Option<&Materiau> {
        self.materiaux.iter().find(|m| m.nom == nom)
    }

    /// Matériau d'un nom absent du projet : d'après les familles de matériaux du projet
    /// (copiées du gabarit à sa création), sinon défaut du code.
    pub fn materiau_par_defaut(&self, nom: &str) -> Materiau {
        crate::gabarit::materiau_d_apres(&self.familles_materiaux, nom)
    }

    /// Épaisseurs des plumes 1 à 12 (mm du papier) : du projet, sinon par défaut.
    pub fn epaisseurs_plumes(&self) -> Vec<f64> {
        let mut v = if !self.plumes.is_empty() { self.plumes.clone() } else { PLUMES.to_vec() };
        v.resize(12, 0.25);
        v
    }

    /// Épaisseur (mm du papier) du contour de coupe d'une couche.
    pub fn trait_couche(&self, c: &Couche) -> f64 {
        self.epaisseurs_plumes()[(c.plume().clamp(1, 12) - 1) as usize]
    }

    /// Définition d'un motif de hachures : celle du projet, sinon de base.
    pub fn definition_motif(&self, m: &MotifCoupe) -> Option<DefinitionMotif> {
        let nom = m.nom_hachures()?;
        self.motifs
            .iter()
            .find(|d| d.nom == nom)
            .cloned()
            .or_else(|| (!self.references_figees).then(||DefinitionMotif::base().into_iter().find(|d| d.nom == nom)).flatten())
    }

    /// Noms des motifs de hachures disponibles : base, projet, sans doublon.
    pub fn noms_motifs(&self) -> Vec<String> {
        let mut noms: Vec<String> = Vec::new();
        for d in DefinitionMotif::base().iter().chain(self.motifs.iter()) {
            if !noms.contains(&d.nom) {
                noms.push(d.nom.clone());
            }
        }
        noms
    }

    pub fn type_dalle(&self, id: &str) -> Option<&TypeCompose> {
        self.types_dalles.iter().find(|t| t.id == id)
    }

    /// Altitudes du bas et du haut d'un mur (mm).
    pub fn bas_haut(&self, m: &Mur) -> Option<(f64, f64)> {
        let bas = self.niveau(&m.niveau)?.altitude + m.decalage_bas;
        let haut = match &m.haut {
            Haut::Libre { hauteur } => bas + hauteur,
            Haut::Niveau { niveau, decalage } => self.niveau(niveau)?.altitude + decalage,
        };
        Some((bas, haut))
    }

    /// Volume réel du mur : raccords, intersections, ouvertures et attaches compris (mm³).
    pub fn volume_mur(&self, m: &Mur) -> Option<f64> {
        let coupes=jonctions::coupes(self);
        solides::mur(self,m,&coupes).ok().map(|tris|geometrie::volume(&tris))
    }

    /// Volume d'une dalle déduit de ses paramètres (mm³) : aire des contours × épaisseur
    /// du type, épaisseur normale aux versants si des arêtes définissent une pente.
    pub fn volume_dalle(&self, d: &Dalle) -> Option<f64> {
        let e = self.type_dalle(&d.type_dalle)?.epaisseur();
        if d.pentes.is_empty() || d.sorte.talus() {
            return Some(geometrie::aire_pair_impair(&d.contours) * e);
        }
        let (e0, e1) = d.decalages_couches(e);
        Some(pente::volume(&d.contours, &pente::plans(d), e0, e1))
    }

    /// Longueurs arrondies au micromètre (bruit des calculs en virgule flottante).
    pub fn arrondir(&mut self) {
        let r = |x: &mut f64| *x = (*x * 1000.0).round() / 1000.0 + 0.0;
        let r2 = |p: &mut [f64; 2]| p.iter_mut().for_each(r);
        let maillage = |m: &mut Maillage| m.sommets.iter_mut().flatten().for_each(r);
        self.niveaux.iter_mut().for_each(|n| r(&mut n.altitude));
        for t in self.types_murs.iter_mut().chain(self.types_dalles.iter_mut()) {
            t.couches.iter_mut().for_each(|c| r(&mut c.epaisseur));
        }
        for t in &mut self.types_ouvertures {
            r(&mut t.largeur);
            r(&mut t.hauteur);
        }
        for m in &mut self.murs {
            r(&mut m.decalage_bas);
            match &mut m.haut {
                Haut::Libre { hauteur } => r(hauteur),
                Haut::Niveau { decalage, .. } => r(decalage),
            }
            match &mut m.axe {
                Axe::Droit { debut, fin } => {
                    r2(debut);
                    r2(fin);
                }
                Axe::Arc { debut, fin, centre, .. } => {
                    r2(debut);
                    r2(fin);
                    r2(centre);
                }
            }
        }
        for o in &mut self.ouvertures {
            for x in [&mut o.abscisse, &mut o.largeur, &mut o.hauteur, &mut o.allege] {
                r(x);
            }
            if let Some(m) = &mut o.representation {
                maillage(m);
            }
        }
        for d in &mut self.dalles {
            r(&mut d.decalage);
            d.contours.iter_mut().flatten().for_each(r2);
            d.pentes.iter_mut().flatten().flatten().for_each(r);
        }
        self.importes.iter_mut().for_each(|i| maillage(&mut i.maillage));
    }

    pub fn json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| e.to_string())
    }

    pub fn lire_json(texte: &str) -> Result<Projet, String> {
        let mut p: Projet = serde_json::from_str(texte).map_err(|e| e.to_string())?;
        if p.format != FORMAT {
            return Err(format!("format inconnu : {}", p.format));
        }
        if p.version > VERSION {
            return Err(format!("version {} plus récente que celle prise en charge ({VERSION})", p.version));
        }
        if p.identite.is_empty() { p.identite = identifiant("projet-migration-v1", &noyau::hash::hash(&serde_json::from_str::<serde_json::Value>(texte).map_err(|e|e.to_string())?)); }
        p.version = VERSION;
        for m in &mut p.materiaux { if m.id.is_empty() { m.id = identifiant("materiau-migration-v1", &m.nom); } }
        for m in &mut p.motifs { if m.id.is_empty() { m.id = identifiant("motif-migration-v1", &m.nom); } }
        for m in &mut p.familles_cartouches { if m.id.is_empty() { m.id = identifiant("cartouche-migration-v1", &m.nom); } }
        for m in &mut p.positions_plan { if m.id.is_empty() { m.id = identifiant("position-migration-v1", &m.nom); } }
        Ok(p)
    }
}

/// Écart de volume relatif au-delà duquel un mur ou une dalle reconnu reste un élément
/// importé : ses paramètres ne reproduisent pas assez fidèlement la géométrie lue.
pub const ECART_MAX: f64 = 0.05;

/// Comparaison, pour un élément reconnu, du volume lu dans la source et de celui déduit
/// de ses paramètres.
#[derive(Debug, Clone)]
pub struct Mesure {
    pub categorie: &'static str,
    pub nom: String,
    /// Volumes en mm³.
    pub source: f64,
    pub parametres: f64,
    /// Gardé paramétrique (écart dans la tolérance).
    pub retenu: bool,
}

impl Mesure {
    pub fn ecart(&self) -> f64 {
        if self.source.abs() < 1e-9 { f64::INFINITY } else { (self.parametres - self.source) / self.source }
    }
}

/// Conversion en cours : le projet, et pour chaque élément reconnu sa géométrie lue
/// (volume et maillage), qui sert à le valider et à le garder en élément importé s'il
/// est écarté.
#[derive(Default)]
pub struct Conversion {
    pub projet: Projet,
    pub lu: std::collections::HashMap<String, (f64, Maillage, String)>,
    pub mesures: Vec<Mesure>,
    /// Murs à plusieurs couches dont le côté extérieur est vérifié : vrai si l'axe doit
    /// être retourné pour avoir l'extérieur à sa gauche (première couche).
    pub sens_couches: std::collections::HashMap<String, bool>,
    /// Couleurs des matériaux lues dans la source (nom → sRGB).
    pub couleurs: std::collections::HashMap<String, [u8; 3]>,
}

impl Conversion {
    /// Retient la géométrie lue d'un élément reconnu (catégorie pour un éventuel repli).
    pub fn lire(&mut self, id: &str, tris: &[[glam::DVec3; 3]], categorie: &str) {
        self.lu.insert(id.to_string(), (geometrie::volume(tris), Maillage::depuis_triangles(tris), categorie.to_string()));
    }

    /// Ajoute un élément importé ; identifiant stable tiré de son origine (IfcGUID, sinon
    /// fichier et identifiant source).
    pub fn importer(&mut self, nom: String, categorie: String, niveau: Option<String>, tris: &[[glam::DVec3; 3]], raison: &str, origine: Option<Origine>) {
        if tris.is_empty() {
            *self.projet.ignores.entry(format!("{categorie} (sans géométrie)")).or_default() += 1;
            return;
        }
        let fichier = self.projet.sources.first().map(|s| s.fichier.as_str()).unwrap_or_default();
        let cle = origine.as_ref().map(|o| o.guid.clone().unwrap_or_else(|| format!("{fichier}:{}", o.id))).unwrap_or_else(|| format!("{fichier}:{nom}"));
        let id = identifiant("importe", &cle);
        self.projet.importes.push(ElementImporte { id, nom, categorie, niveau, maillage: Maillage::depuis_triangles(tris), raison: raison.into(), origine, donnees: Default::default() });
    }

    /// Compare chaque mur et chaque dalle à sa géométrie lue ; au-delà de `ECART_MAX`,
    /// l'élément redevient un élément importé (un mur avec ses menuiseries), et les types
    /// qui ne servent plus sont retirés.
    pub fn valider(&mut self) {
        let p = &mut self.projet;
        let mut ecartes: Vec<(String, String)> = Vec::new();
        for m in &p.murs {
            let (Some(v), Some((src, _, _))) = (p.volume_mur(m), self.lu.get(&m.id)) else { continue };
            let mut x = Mesure { categorie: "Murs", nom: m.nom.clone(), source: *src, parametres: v, retenu: true };
            x.retenu = x.ecart().abs() <= ECART_MAX;
            if !x.retenu {
                ecartes.push((m.id.clone(), format!("écart de volume {:+.1} % entre les paramètres et la géométrie lue", 100.0 * x.ecart())));
            }
            self.mesures.push(x);
        }
        for d in &p.dalles {
            let (Some(v), Some((src, _, _))) = (p.volume_dalle(d), self.lu.get(&d.id)) else { continue };
            let mut x = Mesure { categorie: "Dalles", nom: d.nom.clone(), source: *src, parametres: v, retenu: true };
            x.retenu = x.ecart().abs() <= ECART_MAX;
            if !x.retenu {
                ecartes.push((d.id.clone(), format!("écart de volume {:+.1} % entre les paramètres et la géométrie lue", 100.0 * x.ecart())));
            }
            self.mesures.push(x);
        }
        for (id, raison) in ecartes {
            let Some((_, maillage, categorie)) = self.lu.remove(&id) else { continue };
            let (nom, niveau, origine) = if let Some(i) = p.murs.iter().position(|m| m.id == id) {
                let m = p.murs.remove(i);
                // menuiseries du mur : importées avec lui
                let (avec, sans): (Vec<Ouverture>, Vec<Ouverture>) = std::mem::take(&mut p.ouvertures).into_iter().partition(|o| o.mur == id);
                p.ouvertures = sans;
                for o in avec {
                    if let Some(r) = o.representation {
                        let cat = match o.genre {
                            GenreOuverture::Porte => "Portes",
                            GenreOuverture::Fenetre => "Fenêtres",
                            GenreOuverture::Libre => "Ouvertures libres",
                        };
                        p.importes.push(ElementImporte { id: o.id, nom: o.nom, categorie: cat.into(), niveau: Some(m.niveau.clone()), maillage: r, raison: "hébergée par un mur importé".into(), origine: o.origine, donnees: Default::default() });
                    }
                }
                (m.nom, Some(m.niveau), m.origine)
            } else if let Some(i) = p.dalles.iter().position(|d| d.id == id) {
                let d = p.dalles.remove(i);
                (d.nom, Some(d.niveau), d.origine)
            } else {
                continue;
            };
            p.importes.push(ElementImporte { id, nom, categorie, niveau, maillage, raison, origine, donnees: Default::default() });
        }
        let murs: std::collections::HashSet<&str> = p.murs.iter().map(|m| m.type_mur.as_str()).collect();
        p.types_murs.retain(|t| murs.contains(t.id.as_str()));
        let dalles: std::collections::HashSet<&str> = p.dalles.iter().map(|d| d.type_dalle.as_str()).collect();
        p.types_dalles.retain(|t| dalles.contains(t.id.as_str()));
        let ouv: std::collections::HashSet<&str> = p.ouvertures.iter().filter_map(|o| o.type_ouverture.as_deref()).collect();
        p.types_ouvertures.retain(|t| ouv.contains(t.id.as_str()));
        self.assembler();
        self.projet.arrondir();
    }

    /// Murs retenus à plusieurs couches dont le côté extérieur est vérifié : un mur par
    /// couche, en assemblage (même identifiant que le mur ; ses ouvertures traversent
    /// toutes les couches). Les autres gardent leur type composé.
    fn assembler(&mut self) {
        let p = &mut self.projet;
        let mut ids: Vec<(String, bool)> = self.sens_couches.iter().map(|(k, v)| (k.clone(), *v)).collect();
        ids.sort();
        for (id, inverser) in ids {
            let Some(m) = p.murs.iter_mut().find(|m| m.id == id) else { continue };
            let Axe::Droit { debut, fin } = m.axe else { continue };
            if inverser {
                // extérieur à gauche : axe retourné, abscisses des baies reprises depuis l'autre bout
                m.axe = Axe::Droit { debut: fin, fin: debut };
                let l = m.axe.longueur();
                for o in p.ouvertures.iter_mut().filter(|o| o.mur == id) {
                    o.abscisse = l - o.abscisse;
                }
            }
            let _ = p.eclater_mur(&id);
        }
        for m in &mut p.materiaux {
            if let Some(c) = self.couleurs.get(&m.nom) {
                m.couleur = *c;
            }
        }
    }
}

/// Identifiant stable d'un élément converti : même source, même élément → même
/// identifiant d'une conversion à l'autre (forme d'un UUID, deux hachages FNV-1a).
pub fn identifiant(espace: &str, cle: &str) -> String {
    let h = |graine: u64| {
        let mut x = graine;
        for b in espace.bytes().chain([0]).chain(cle.bytes()) {
            x ^= b as u64;
            x = x.wrapping_mul(0x100_0000_01b3);
        }
        x
    };
    let (a, b) = (h(0xcbf2_9ce4_8422_2325), h(0x6c62_272e_07bb_0142));
    format!("{:08x}-{:04x}-{:04x}-{:04x}-{:012x}", a >> 32, (a >> 16) & 0xffff, a & 0xffff, b >> 48, b & 0xffff_ffff_ffff)
}

/// Source décrite d'après le fichier.
pub fn source(id: &str, chemin: &std::path::Path, format: &str) -> Source {
    let meta = std::fs::metadata(chemin).ok();
    let modifie = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    Source {
        id: id.into(),
        fichier: chemin.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        format: format.into(),
        octets: meta.map_or(0, |m| m.len()),
        modifie,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plume_par_couche() {
        let mut p = Projet::nouveau("P");
        let mut c = Couche { materiau: None, epaisseur: 200.0, fonction: FonctionCouche::Structure, plume: None, retour: false, ossature: None };
        // structure : plume 5 du code (0,18 mm), le projet n'ayant pas de table
        assert_eq!(p.trait_couche(&c), PLUMES[4]);
        c.plume = Some(8);
        assert_eq!(p.trait_couche(&c), 0.50);
        // table du projet prioritaire, complétée à 12 plumes
        p.plumes = vec![0.1; 8];
        assert_eq!(p.epaisseurs_plumes().len(), 12);
        assert_eq!(p.trait_couche(&c), 0.1);
        // plume non définie : absente du fichier, relue None
        c.plume = None;
        let texte = serde_json::to_string(&c).unwrap();
        assert!(!texte.contains("plume"));
        assert_eq!(serde_json::from_str::<Couche>(&texte).unwrap().plume, None);
    }

    #[test]
    fn graphismes_materiau_comme_revit() {
        // ancien fond de coupe (couleur seule) : arrière-plan uni
        let m: Materiau = serde_json::from_str(r#"{"nom":"B","couleur":[1,2,3],"motif":"diagonales","coupe_fond":[9,9,9]}"#).unwrap();
        assert_eq!(m.fond_coupe(), (MotifCoupe::Uni, [9, 9, 9]));
        assert_eq!(m.fond_surface(), MotifCoupe::Uni);
        // sans fond : arrière-plan uni blanc
        let m: Materiau = serde_json::from_str(r#"{"nom":"B","couleur":[1,2,3]}"#).unwrap();
        assert_eq!(m.fond_coupe(), (MotifCoupe::Uni, [255, 255, 255]));
        let m = Materiau { coupe_fond_motif: Some(MotifCoupe::Perso("Brique".into())), coupe_fond: Some([5, 5, 5]), motif: MotifCoupe::Isolation, ..m };
        let texte = serde_json::to_string(&m).unwrap();
        assert!(texte.contains(r#""perso":"Brique""#) && texte.contains(r#""motif":"isolation""#), "{texte}");
        let relu: Materiau = serde_json::from_str(&texte).unwrap();
        assert_eq!(relu.fond_coupe(), (MotifCoupe::Perso("Brique".into()), [5, 5, 5]));
    }

    #[test]
    fn axes() {
        let d = Axe::Droit { debut: [0.0, 0.0], fin: [3000.0, 4000.0] };
        assert!((d.longueur() - 5000.0).abs() < 1e-9);
        assert!((d.abscisse([1500.0, 2000.0]) - 2500.0).abs() < 1e-9);
        // quart de cercle de rayon 1000, sens direct puis indirect
        let a = Axe::Arc { debut: [1000.0, 0.0], fin: [0.0, 1000.0], centre: [0.0, 0.0], direct: true };
        assert!((a.longueur() - std::f64::consts::FRAC_PI_2 * 1000.0).abs() < 1e-6);
        let p = [1000.0 * std::f64::consts::FRAC_1_SQRT_2; 2];
        assert!((a.abscisse(p) - a.longueur() / 2.0).abs() < 1e-6);
        let b = Axe::Arc { debut: [1000.0, 0.0], fin: [0.0, 1000.0], centre: [0.0, 0.0], direct: false };
        assert!((b.longueur() - 3.0 * std::f64::consts::FRAC_PI_2 * 1000.0).abs() < 1e-6);
    }

    #[test]
    fn identifiants_stables() {
        assert_eq!(identifiant("s1", "mur 12"), identifiant("s1", "mur 12"));
        assert_ne!(identifiant("s1", "mur 12"), identifiant("s1", "mur 13"));
        assert_eq!(identifiant("a", "b").len(), 36);
    }

    /// Mur de 5 m × 3 m × 200 mm percé d'une baie de 1 m × 1,2 m : 2,76 m³ ; aller-retour
    /// JSON.
    #[test]
    fn ouverture_libre_sans_ancien_alias() {
        assert_eq!(serde_json::to_string(&GenreOuverture::Libre).unwrap(), "\"libre\"");
        assert!(serde_json::from_str::<GenreOuverture>("\"baie\"").is_err());
        assert_eq!(Projet::nouveau("x").sous_projets, ["A"]);
    }
    #[test]
    fn volume_et_json() {
        let mut p = Projet::nouveau("essai");
        p.niveaux.push(Niveau { id: "n".into(), nom: "RDC".into(), altitude: 0.0, origine: None });
        p.types_murs.push(TypeCompose { sorte: None, id: "t".into(), nom: "200".into(), couches: vec![Couche { materiau: None, epaisseur: 200.0, ..Default::default() }], categorie: None, couches_detaillees: false, origine: None });
        p.murs.push(Mur { variante: None, phase: None, sous_projet: None, id: "m".into(), nom: "Mur".into(), type_mur: "t".into(), assemblage: None, niveau: "n".into(), decalage_bas: 0.0, haut: Haut::Libre { hauteur: 3000.0 }, axe: Axe::Droit { debut: [0.0, 0.0], fin: [5000.0, 0.0] }, origine: None });
        let type_ouverture = Some(p.type_ouverture_par_defaut(GenreOuverture::Libre, 1000.0, 1200.0));
        p.ouvertures.push(Ouverture { id: "o".into(), nom: String::new(), genre: GenreOuverture::Libre, mur: "m".into(), type_ouverture, abscisse: 1500.0, largeur: 1000.0, hauteur: 1200.0, allege: 900.0, representation: None, valeurs: BTreeMap::new(), materiaux: BTreeMap::new(), retournee: false, inversee: false, origine: None });
        assert!((p.volume_mur(&p.murs[0]).unwrap() - 2.76e9).abs() < 1.0);
        let q = Projet::lire_json(&p.json().unwrap()).unwrap();
        assert_eq!(q.murs[0].axe, p.murs[0].axe);
        assert_eq!(q.murs[0].haut, Haut::Libre { hauteur: 3000.0 });
    }
}
