//! Poignées d'extrémité de l'élément linéaire sélectionné (mur droit, poutre, profilé
//! de mur sur une face droite) :
//! application du glissement ou de la longueur tapée, en une seule étape d'annulation.
use crate::*;

impl Application {
    /// Déplace l'extrémité `fin` (sinon le début) de la ligne de l'élément `id` au point
    /// `p` (mm, plan). Mur : ligne d'implantation, menuiseries recalées. Poutre :
    /// `Commande::Barre`, hauteurs des extrémités gardées. Profilé : début ou fin le long
    /// de sa face. Rend « du mur », « de la poutre » ou « du profilé » pour le message.
    pub(crate) fn deplacer_extremite_selection(&mut self, id: &str, fin: bool, p: [f64; 2]) -> Result<&'static str, String> {
        let projet = &self.natif.as_ref().ok_or("Aucun projet natif.")?.0;
        if let Some(b) = projet.barres.iter().find(|b| b.id == id && b.genre == modele::GenreBarre::Poutre) {
            let barre = b.avec_extremite(fin, p)?;
            self.executer_bim(commandes::Commande::Barre { barre })?;
            return Ok("de la poutre");
        }
        if projet.modenatures.iter().any(|m| m.id == id) {
            let modenature = projet.modenature_avec_extremite(id, fin, p)?;
            self.executer_bim(commandes::Commande::Modenature { modenature })?;
            return Ok("du profilé");
        }
        let mut copie = projet.clone();
        copie.deplacer_extremite_justification(id, fin, p)?;
        copie.recaler_menuiseries(projet)?;
        copie.verifier()?;
        self.appliquer_projet(copie)?;
        Ok("du mur")
    }

    /// Vrai si `id` est un profilé de mur : poignées de début et de fin seulement (ni
    /// déplacement, ni inversion, ni cotes des murs parallèles).
    pub(crate) fn est_profile(&self, id: &str) -> bool {
        self.natif.as_ref().is_some_and(|(p, _)| p.modenatures.iter().any(|m| m.id == id))
    }

    /// Vrai si `id` est une poutre du projet natif (pas de flèches d'inversion).
    pub(crate) fn est_poutre(&self, id: &str) -> bool {
        self.natif.as_ref().is_some_and(|(p, _)| p.barres.iter().any(|b| b.id == id && b.genre == modele::GenreBarre::Poutre))
    }
}
