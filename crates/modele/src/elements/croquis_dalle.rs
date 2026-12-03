use crate::{Dalle, creation::contour_valide};
use glam::DVec2;
use serde::{Deserialize, Serialize};

/// Tracé éditable associé à un contour développé de l'élément horizontal.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CroquisContour {
    pub points: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub courbures: Vec<f64>,
}

impl CroquisContour {
    pub fn developper(&self) -> Result<Vec<[f64; 2]>, String> {
        if self.points.len() < 3
            || self.points.iter().flatten().any(|x| !x.is_finite())
            || self.courbures.len() > self.points.len()
            || self.courbures.iter().any(|k| !k.is_finite())
        {
            return Err("Croquis de contour invalide.".into());
        }
        let points: Vec<_> = self.points.iter().copied().map(DVec2::from_array).collect();
        let points: Vec<_> = noyau::forme2d::developper(&points, true, &self.courbures)
            .into_iter()
            .map(|p| p.to_array())
            .collect();
        contour_valide(&points)
    }
}

impl Dalle {
    pub fn verifier_croquis(&self) -> Result<(), String> {
        if self.croquis.is_empty() {
            return Ok(());
        }
        if !self.accepte_croquis_courbe() || self.croquis.len() != self.contours.len() {
            return Err(
                "Le croquis courbe exige des contours d'un élément horizontal plan.".into(),
            );
        }
        for (c, contour) in self.croquis.iter().zip(&self.contours) {
            let points = c.developper()?;
            let proche = |p: [f64; 2], q: [f64; 2]| {
                DVec2::from_array(p).distance(DVec2::from_array(q)) < 0.003
            };
            let identique = points.len() == contour.len()
                && contour
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| proche(points[0], **p))
                    .any(|(i, _)| {
                        points
                            .iter()
                            .zip(contour.iter().cycle().skip(i))
                            .all(|(&p, &q)| proche(p, q))
                    });
            if !identique {
                return Err("Le croquis courbe ne correspond pas au contour développé.".into());
            }
        }
        Ok(())
    }

    pub fn accepte_croquis_courbe(&self) -> bool {
        !self.sorte.talus() && !self.pentes.iter().flatten().any(Option::is_some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn croquis_conserve_apres_lecture_du_projet() {
        let croquis = CroquisContour {
            points: vec![
                [0., 0.],
                [4500., 0.],
                [5000., 500.],
                [5000., 4000.],
                [0., 4000.],
            ],
            courbures: vec![0.0, std::f64::consts::FRAC_PI_8.tan()],
        };
        let mut p = crate::Projet::depuis_gabarit("Congé", &crate::gabarit::Gabarit::defaut());
        let param = crate::creation::ParametresDalle {
            sorte: crate::SorteDalle::Dalle,
            type_dalle: p.types_dalles[0].clone(),
            pente: None,
            niveau: None,
            decalage: 0.,
            phase: None,
            sous_projet: None,
            variante: None,
        };
        p.ajouter_dalle(&croquis.developper().unwrap(), &param)
            .unwrap();
        p.dalles[0].croquis.push(croquis);
        let p = crate::Projet::lire_json(&p.json().unwrap()).unwrap();
        p.verifier().unwrap();
        let mut d = p.dalles[0].clone();
        assert_eq!(d.croquis[0].points.len(), 5);
        d.croquis[0].courbures[1] = 0.0;
        assert!(d.verifier_croquis().is_err());
    }
}
