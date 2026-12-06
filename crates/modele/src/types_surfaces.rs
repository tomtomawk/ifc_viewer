//! Types d'éléments horizontaux (dalle, sol, plafond, toiture, terre-plein) du projet,
//! rangés par sorte. Le gabarit n'est lu qu'à la création d'un projet
//! (`Projet::depuis_gabarit`) ; une sorte sans type dans le projet propose le type par
//! défaut du code.
use crate::{Couche, FonctionCouche, Projet, SorteDalle, TypeCompose};

impl TypeCompose {
    /// Type par défaut d'une sorte, absent du projet : une couche de l'épaisseur usuelle,
    /// sans matériau. Il entre dans le projet à la création du premier élément.
    pub fn surface_par_defaut(sorte: SorteDalle) -> TypeCompose {
        let (epaisseur, fonction) = match sorte {
            SorteDalle::Dalle => (200.0, FonctionCouche::Structure),
            SorteDalle::Sol => (15.0, FonctionCouche::Finition),
            SorteDalle::Plafond => (25.0, FonctionCouche::Finition),
            SorteDalle::Toiture => (300.0, FonctionCouche::Structure),
            // terre-plein : surface sans épaisseur, le remblai fait le volume
            SorteDalle::TerrePlein => (0.0, FonctionCouche::Membrane),
        };
        TypeCompose {
            id: String::new(),
            nom: format!("{} générique", sorte.nom()),
            couches: vec![Couche { materiau: None, epaisseur, fonction, plume: None, retour: false, ossature: None }],
            couches_detaillees: true,
            categorie: None,
            origine: None,
            sorte: Some(sorte),
        }
    }

    /// Couches qui ont une épaisseur (hors membranes) et décalage du milieu de chacune
    /// (murs : un mur d'assemblage par couche).
    pub fn couches_epaisses(&self) -> Vec<(&Couche, f64)> {
        self.couches.iter().zip(self.decalages_couches()).filter(|(c, _)| c.fonction != FonctionCouche::Membrane).collect()
    }

    /// Couches valides : une au moins ; membrane de 0 mm, les autres d'épaisseur
    /// positive ; épaisseur totale positive sauf si `sans_epaisseur` (terre-plein).
    pub fn verifier_couches(&self, sans_epaisseur: bool) -> Result<(), String> {
        verifier_couches(&self.nom, &self.couches, sans_epaisseur)
    }
}

/// Règles des couches d'un type composé nommé `nom` (voir `TypeCompose::verifier_couches`).
pub fn verifier_couches(nom: &str, couches: &[Couche], sans_epaisseur: bool) -> Result<(), String> {
    if couches.is_empty() {
        return Err(format!("{nom} : aucune couche."));
    }
    for c in couches {
        let membrane = c.fonction == FonctionCouche::Membrane;
        if !c.epaisseur.is_finite() || (membrane && c.epaisseur != 0.0) || (!membrane && c.epaisseur <= 0.0) {
            return Err(format!("{nom} : épaisseur non valide (membrane : 0 mm ; autres couches : épaisseur positive)."));
        }
    }
    if !sans_epaisseur && couches.iter().map(|c| c.epaisseur).sum::<f64>() <= 0.0 {
        return Err(format!("{nom} : il faut au moins une couche d'épaisseur positive."));
    }
    Ok(())
}

impl Projet {
    /// Types du projet qui portent cette sorte. Aucun : le type par défaut du code.
    pub fn types_surface(&self, sorte: SorteDalle) -> Vec<TypeCompose> {
        let types: Vec<TypeCompose> = self.types_dalles.iter()
            .filter(|t| t.sorte == Some(sorte))
            .cloned()
            .collect();
        if types.is_empty() { vec![TypeCompose::surface_par_defaut(sorte)] } else { types }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sans type de sa sorte, une sorte propose le type par défaut ; un type rangé dans
    /// une sorte n'apparaît que dans celle-ci.
    #[test]
    fn types_par_sorte() {
        let mut p = Projet::nouveau("Surfaces");
        p.types_dalles.clear();
        assert_eq!(p.types_surface(SorteDalle::Sol)[0].nom, "Sol générique");
        let mut t = TypeCompose::surface_par_defaut(SorteDalle::Sol);
        (t.id, t.nom) = ("sol-carrelage".into(), "Carrelage".into());
        p.types_dalles.push(t);
        assert_eq!(p.types_surface(SorteDalle::Sol).len(), 1);
        assert_eq!(p.types_surface(SorteDalle::Sol)[0].nom, "Carrelage");
        assert_eq!(p.types_surface(SorteDalle::Dalle)[0].nom, "Dalle générique");
    }
}
