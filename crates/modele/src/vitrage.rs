//! Vitrage architectural à couche réfléchissante.
use crate::Apparence;

pub fn nom_revit(nom: &str) -> bool {
    nom.to_ascii_uppercase().contains("VERRE")
}

pub fn clair_reflechissant() -> Apparence {
    Apparence {
        teinte: Some([249, 249, 249]),
        rugosite: 0.015,
        transparence: 0.96,
        refraction: 2.65,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verre_dans_le_nom_du_materiau_revit() {
        for nom in ["VERRE", "Façade - Verre clair", "01_verre_feuilleté", "vErRe teinté"] {
            assert!(nom_revit(nom));
        }
        assert!(!nom_revit("Cadre aluminium"));
    }
}
