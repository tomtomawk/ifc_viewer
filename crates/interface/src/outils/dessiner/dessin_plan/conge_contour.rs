use super::*;
use config::options::Dimensions;
use modele::elements::croquis_dalle::CroquisContour;
use noyau::conge::{Coin, tangent};

struct CoinContour {
    coin: Coin,
    rayon_actuel: Option<f64>,
}

fn coin_contour(
    points: &[[f64; 2]],
    k: &[f64],
    ferme: bool,
    i: usize,
    reprendre: bool,
) -> Option<CoinContour> {
    let n = points.len();
    if n < if reprendre { 4 } else { 3 }
        || i >= n
        || (!ferme && (i == 0 || i + 1 + usize::from(reprendre) >= n))
    {
        return None;
    }
    let precedent = (i + n - 1) % n;
    let fin = (i + usize::from(reprendre)) % n;
    if k[precedent] != 0.0 || k[fin] != 0.0 {
        return None;
    }
    let [a, debut, fin, b] =
        [precedent, i, fin, (fin + 1) % n].map(|i| DVec2::from_array(points[i]));
    let rayon_actuel = if reprendre {
        let (centre, rayon, _, balayage) = noyau::forme2d::arc_courbure(debut, fin, k[i])?;
        if !tangent(debut - a, debut - centre, balayage.signum())
            || !tangent(b - fin, fin - centre, balayage.signum())
        {
            return None;
        }
        Some(rayon)
    } else {
        None
    };
    let coin = Coin::nouveau([a, debut], [b, fin]).ok()?;
    Some(CoinContour { coin, rayon_actuel })
}

impl Application {
    pub(super) fn options_conge_contour(&mut self, ui: &mut egui::Ui, usage: Usage) {
        let Some(e) = self
            .dessin2d
            .edition_contour
            .as_ref()
            .filter(|e| !e.dessin && e.commande.is_none() && e.element.is_none())
        else {
            return;
        };
        let autorise = match usage {
            Usage::Annotation => e.annotation.is_some() || e.creation == Some(Usage::Annotation),
            Usage::Surface if e.creation.is_some() => self
                .ruban_edition
                .dalle_active()
                .is_some_and(|p| !p.sorte.talus() && p.pente.is_none()),
            Usage::Surface => self.natif.as_ref().is_some_and(|(p, _)| {
                p.dalles
                    .iter()
                    .any(|d| d.id == e.id && d.accepte_croquis_courbe())
            }),
            _ => false,
        };
        if !autorise {
            return;
        }
        let reprendre = e.sommet.is_none();
        let Some((c, i)) = e.sommet.or(e.segment) else {
            ui.separator();
            ui.add_enabled(false, egui::Button::new("Congé"))
                .on_disabled_hover_text("Sélectionner un sommet ou un congé du tracé");
            return;
        };
        let Some(points) = self.dessin2d.dalle.get(c) else {
            return;
        };
        let mut courbures = self.dessin2d.courbures_contour(c);
        let Some(CoinContour { coin, rayon_actuel }) =
            coin_contour(points, &courbures, e.fermee(c), i, reprendre)
        else {
            return;
        };
        let mut points = points.clone();
        let mut cle = ui.make_persistent_id(("rayon_conge_contour", &e.id, c, i, reprendre));
        if let Some(r) = rayon_actuel {
            cle = cle.with(r.to_bits());
        }
        let mut rayon = ui
            .ctx()
            .data_mut(|d| *d.get_temp_mut_or_insert_with(cle, || rayon_actuel.unwrap_or(500.0)));
        ui.separator();
        ui.label("Rayon");
        ui.add(
            egui::DragValue::new(&mut rayon)
                .speed(5.0)
                .range(1.0..=f64::INFINITY)
                .dimensions(),
        );
        ui.ctx().data_mut(|d| d.insert_temp(cle, rayon));
        let texte = if reprendre {
            "Redimensionner le congé"
        } else {
            "Créer le congé"
        };
        if !ui.button(texte).clicked() {
            return;
        }

        let arc = match coin.arc(rayon) {
            Ok(arc) => arc,
            Err(e) => {
                self.dessin2d.message = Some(e);
                return;
            }
        };
        let n = points.len();
        points[i] = arc.debut.to_array();
        courbures[i] = (arc.balayage / 4.0).tan();
        if reprendre {
            points[(i + 1) % n] = arc.fin.to_array();
        } else {
            points.insert(i + 1, arc.fin.to_array());
            courbures.insert(i + 1, 0.0);
        }
        if usage == Usage::Surface
            && let Err(e) = (CroquisContour {
                points: points.clone(),
                courbures: courbures.clone(),
            })
            .developper()
        {
            self.dessin2d.message = Some(e);
            return;
        }
        let Some(e) = self.dessin2d.edition_contour.as_mut() else {
            return;
        };
        if !reprendre
            && c == 0
            && let Some(AnnotationForme::Polyligne { traits, .. }) =
                e.annotation.as_mut().map(|a| &mut a.forme)
            && !traits.is_empty()
        {
            let entrant = traits.get((i + n - 1) % n).cloned().unwrap_or_default();
            traits.resize(traits.len().max(i), String::new());
            traits.insert(i, entrant);
        }
        e.sommet = None;
        e.segment = Some((c, i));
        self.dessin2d.dalle[c] = points;
        self.dessin2d.definir_courbures(c, courbures);
        self.dessin2d.geoms = None;
        self.dessin2d.message = None;
    }
}

/// Contours (mm) et croquis des contours courbes.
type ContoursEtCroquis = (Vec<Vec<[f64; 2]>>, Vec<CroquisContour>);

impl EtatDessin2D {
    pub(super) fn croquis_horizontaux(&self) -> Result<ContoursEtCroquis, String> {
        if !self.courbures.iter().flatten().any(|&k| k.abs() >= 1e-9) {
            return Ok((self.dalle.clone(), Vec::new()));
        }
        let croquis: Vec<_> = self
            .dalle
            .iter()
            .enumerate()
            .map(|(i, points)| CroquisContour {
                points: points.clone(),
                courbures: self.courbures_enregistrees(i, true),
            })
            .collect();
        let contours = croquis
            .iter()
            .map(CroquisContour::developper)
            .collect::<Result<_, _>>()?;
        Ok((contours, croquis))
    }
}
