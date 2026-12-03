//! Segments du dessin orthographique pour l'accrochage et l'alignement.
use crate::*;
use glam::DVec3;

pub(crate) struct SegmentVue {
    pub element: Option<Id>,
    pub role: noyau::trace2d::Role,
    pub points: [DVec3; 2],
}

pub(crate) fn segments_du_dessin(dessin: noyau::trace2d::Dessin) -> Vec<SegmentVue> {
    use noyau::trace2d::{Forme, Role};
    let mut segments = Vec::new();
    for primitive in dessin.primitives {
        if !matches!(primitive.role, Role::Coupe | Role::Vu | Role::Annotation) {
            continue;
        }
        let mut ajouter = |points| {
            segments.push(SegmentVue {
                element: primitive.element,
                role: primitive.role,
                points,
            })
        };
        match primitive.forme {
            Forme::Polyligne { points, fermee } => {
                for paire in points.windows(2) {
                    ajouter([paire[0], paire[1]]);
                }
                if fermee && points.len() > 2 {
                    ajouter([points[points.len() - 1], points[0]]);
                }
            }
            Forme::Segments(traits) => traits.into_iter().for_each(ajouter),
            _ => {}
        }
    }
    segments
}

impl Application {
    pub(crate) fn preparer_segments_accrochage(&mut self) {
        if self.dessin2d.segments_vue.is_none() && !self.vue_3d() && !self.vue_de_dessin() {
            self.dessin2d.segments_vue = self.dessin_vue().ok().map(segments_du_dessin);
        }
    }
}

/// Identifiants de scène d'une sélection déplacée ou d'un élément en cours d'édition.
pub(crate) fn ids_exclus(projet: &modele::Projet, exclure: impl Fn(&str) -> bool) -> HashSet<Id> {
    crate::socle::document_bim::elements_natifs(projet)
        .chain(projet.annotations.iter().map(|a| ("annotation", &a.id)))
        .chain(projet.quadrillages.iter().map(|g| ("quadrillage", &g.id)))
        .filter(|(_, id)| exclure(id))
        .map(|(genre, id)| modele::identifiants::id_natif(genre, id))
        .collect()
}
