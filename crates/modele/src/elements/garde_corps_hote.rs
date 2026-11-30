//! Hôte d'un garde-corps : escalier, terrain, dalle ou mur.
//!
//! Le garde-corps reste un élément indépendant ; son hôte fixe l'altitude de sa base
//! (et, pour un escalier, son tracé en plan) :
//! - escalier : un côté (gauche ou droite du sens de montée) et un retrait depuis la
//!   rive ; le tracé est recalculé depuis l'escalier (`Projet::synchroniser_garde_corps`)
//!   et la base suit la ligne des nez de marche de cette rive, horizontale sur les
//!   paliers jusqu'à un giron du départ de la volée suivante ;
//! - terrain : terrain naturel sous chaque point ;
//! - dalle (dalle, sol, terre-plein) : dessus de la dalle ;
//! - mur : haut du mur (muret, acrotère).
//!
//! Le décalage du garde-corps s'ajoute à la base de l'hôte.
use super::escalier::{decaler_polyligne, Escalier, GardeCorps};
use crate::{Projet, SorteDalle};
use glam::DVec2;
use serde::{Deserialize, Serialize};

/// Côté d'un escalier, dans le sens de la montée.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CoteEscalier {
    Gauche,
    Droite,
}

impl CoteEscalier {
    pub const TOUS: [Self; 2] = [Self::Gauche, Self::Droite];
    pub fn nom(self) -> &'static str {
        match self {
            Self::Gauche => "Gauche",
            Self::Droite => "Droite",
        }
    }
    fn signe(self) -> f64 {
        match self {
            Self::Gauche => 1.0,
            Self::Droite => -1.0,
        }
    }
}

/// Hôte d'un garde-corps.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "genre", rename_all = "snake_case")]
pub enum HoteGardeCorps {
    /// Rive d'un escalier : tracé recalculé à `retrait` (mm) du bord.
    Escalier { id: String, cote: CoteEscalier, retrait: f64 },
    Terrain { id: String },
    /// Dalle, sol ou terre-plein.
    Dalle { id: String },
    Mur { id: String },
}

impl HoteGardeCorps {
    pub fn id(&self) -> &str {
        match self {
            Self::Escalier { id, .. } | Self::Terrain { id } | Self::Dalle { id } | Self::Mur { id } => id,
        }
    }

    pub fn id_mut(&mut self) -> &mut String {
        match self {
            Self::Escalier { id, .. } | Self::Terrain { id } | Self::Dalle { id } | Self::Mur { id } => id,
        }
    }

    pub fn genre(&self) -> &'static str {
        match self {
            Self::Escalier { .. } => "Escalier",
            Self::Terrain { .. } => "Terrain",
            Self::Dalle { .. } => "Dalle",
            Self::Mur { .. } => "Mur",
        }
    }

    /// Nom de l'élément hôte ; None s'il est absent du projet ou d'un genre refusé.
    pub fn nom_dans(&self, p: &Projet) -> Option<String> {
        match self {
            Self::Escalier { id, .. } => p.escaliers.iter().find(|e| &e.id == id).map(|e| e.nom.clone()),
            Self::Terrain { id } => p.terrains.iter().find(|t| &t.id == id).map(|t| t.nom.clone()),
            Self::Dalle { id } => p.dalles.iter().find(|d| &d.id == id && accepte_dalle(d.sorte)).map(|d| d.nom.clone()),
            Self::Mur { id } => p.murs.iter().find(|m| &m.id == id).map(|m| m.nom.clone()),
        }
    }
}

/// Genres d'hôte proposés à la création, dans l'ordre des choix.
pub const GENRES: [&str; 4] = ["Escalier", "Terrain", "Dalle", "Mur"];

impl HoteGardeCorps {
    /// Hôte de genre `genre` sous le point `q` d'un tracé : rive d'escalier la plus proche
    /// (à moins de la demi-largeur, côté et retrait de 50 mm), terrain ou dalle qui
    /// contient le point (dalle du `niveau` d'abord), mur dont l'axe passe à moins de
    /// la demi-épaisseur plus 300 mm.
    pub fn trouver(p: &Projet, genre: &str, q: DVec2, niveau: Option<&str>) -> Result<Self, String> {
        let pt = |a: [f64; 2]| DVec2::from_array(a);
        let distance = |poly: &[[f64; 2]]| projection(&poly.iter().map(|a| pt(*a)).collect::<Vec<_>>(), q).1;
        let dans = |c: &[[f64; 2]]| crate::volumes::geometrie::dedans(q.to_array(), c);
        let trouve = match genre {
            "Escalier" => p.escaliers.iter()
                .flat_map(|e| CoteEscalier::TOUS.map(|cote| (distance(&e.trace_garde_corps(cote, 0.0)), e, cote)))
                .filter(|(d, e, _)| *d <= e.largeur / 2.0)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, e, cote)| Self::Escalier { id: e.id.clone(), cote, retrait: 50.0 }),
            "Terrain" => p.terrains.iter()
                .find(|t| dans(&t.contour.iter().map(|a| [a[0], a[1]]).collect::<Vec<_>>()))
                .map(|t| Self::Terrain { id: t.id.clone() }),
            "Dalle" => p.dalles.iter()
                .filter(|d| accepte_dalle(d.sorte) && d.contours.iter().filter(|c| dans(c)).count() % 2 == 1)
                .max_by_key(|d| Some(d.niveau.as_str()) == niveau)
                .map(|d| Self::Dalle { id: d.id.clone() }),
            "Mur" => p.murs.iter()
                .filter_map(|m| {
                    let d = match m.axe {
                        crate::Axe::Droit { debut, fin } => distance(&[debut, fin]),
                        crate::Axe::Arc { centre, debut, .. } => (q.distance(pt(centre)) - pt(debut).distance(pt(centre))).abs(),
                    };
                    let e = p.type_mur(&m.type_mur).map_or(200.0, |t| t.epaisseur());
                    (d <= e / 2.0 + 300.0).then_some((d, m))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, m)| Self::Mur { id: m.id.clone() }),
            _ => return Err(format!("Genre d'hôte inconnu : {genre}.")),
        };
        trouve.ok_or_else(|| format!("Aucun {} sous le début du tracé.", genre.to_lowercase()))
    }
}

/// Sortes d'éléments horizontaux qui peuvent porter un garde-corps (dessus plan).
pub fn accepte_dalle(s: SorteDalle) -> bool {
    matches!(s, SorteDalle::Dalle | SorteDalle::Sol | SorteDalle::TerrePlein)
}

/// Abscisse curviligne de la projection de `q` sur la polyligne, et distance.
fn projection(poly: &[DVec2], q: DVec2) -> (f64, f64) {
    let (mut meilleur, mut s0) = ((f64::INFINITY, 0.0), 0.0);
    for w in poly.windows(2) {
        let ab = w[1] - w[0];
        let l2 = ab.length_squared();
        let t = if l2 > 0.0 { ((q - w[0]).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let d = q.distance(w[0] + ab * t);
        if d < meilleur.0 {
            meilleur = (d, s0 + l2.sqrt() * t);
        }
        s0 += l2.sqrt();
    }
    (meilleur.1, meilleur.0)
}

/// Interpolation linéaire d'un profil (abscisse, altitude) trié ; constant au-delà.
fn interpoler(profil: &[(f64, f64)], s: f64) -> f64 {
    let i = profil.iter().position(|(x, _)| *x >= s).unwrap_or(profil.len() - 1);
    if i == 0 {
        return profil[0].1;
    }
    let ((x0, z0), (x1, z1)) = (profil[i - 1], profil[i]);
    if x1 - x0 > 1e-9 { z0 + (z1 - z0) * (s - x0) / (x1 - x0) } else { z1 }
}

impl Escalier {
    /// Tracé d'un garde-corps sur un côté, à `retrait` du bord.
    pub fn trace_garde_corps(&self, cote: CoteEscalier, retrait: f64) -> Vec<[f64; 2]> {
        decaler_polyligne(&self.trace, cote.signe() * (self.largeur / 2.0 - retrait))
    }

    /// Ligne des nez de marche d'une rive, en abscisse le long de `trace` : un point au
    /// nez de chaque marche ; sur un palier, horizontal jusqu'à un giron avant la volée
    /// suivante ; l'arrivée au niveau haut.
    fn profil_rive(&self, p: &Projet, trace: &[DVec2], cote: CoteEscalier) -> Result<Vec<(f64, f64)>, String> {
        let (c, marches) = self.marches_calculees(p)?;
        let rive: Vec<DVec2> = decaler_polyligne(&self.trace, cote.signe() * self.largeur / 2.0).into_iter().map(DVec2::from_array).collect();
        // étendue de chaque marche sur la rive, en abscisse le long du tracé
        let etendues: Vec<Option<(f64, f64)>> = marches.iter().map(|(contour, _, _)| {
            let u: Vec<f64> = contour.iter().filter(|q| projection(&rive, **q).1 < 1.0).map(|q| projection(trace, *q).0).collect();
            (u.len() >= 2).then(|| (u.iter().copied().fold(f64::INFINITY, f64::min), u.iter().copied().fold(f64::NEG_INFINITY, f64::max)))
        }).collect();
        let mut profil = Vec::new();
        for (k, ((_, z, palier), etendue)) in marches.iter().zip(&etendues).enumerate() {
            let Some((u0, u1)) = *etendue else { continue };
            profil.push((u0, *z));
            if *palier {
                let giron = etendues.get(k + 1).copied().flatten().map_or(c.giron, |(a, b)| b - a);
                profil.push(((u1 - giron).max(u0), *z));
            }
        }
        let fin = etendues.iter().rev().find_map(|e| *e).map(|(_, u1)| u1).ok_or("Escalier : aucune marche sur la rive du garde-corps.")?;
        profil.push((fin, c.base + c.hauteur));
        profil.sort_by(|a, b| a.0.total_cmp(&b.0));
        Ok(profil)
    }
}

/// Altitude de la base d'un garde-corps, préparée une fois pour tous ses points.
pub(super) enum Altimetrie {
    Plate(f64),
    Profil { trace: Vec<DVec2>, profil: Vec<(f64, f64)>, decalage: f64 },
    Triangles { tris: Vec<[glam::DVec3; 3]>, decalage: f64 },
}

impl Altimetrie {
    pub(super) fn z(&self, q: DVec2) -> Result<f64, String> {
        match self {
            Self::Plate(z) => Ok(*z),
            Self::Profil { trace, profil, decalage } => Ok(interpoler(profil, projection(trace, q).0) + decalage),
            Self::Triangles { tris, decalage } => {
                for [a, b, c] in tris {
                    let (a2, b2, c2) = (a.truncate(), b.truncate(), c.truncate());
                    let det = (b2 - a2).perp_dot(c2 - a2);
                    if det.abs() < 1e-9 {
                        continue;
                    }
                    let u = (q - a2).perp_dot(c2 - a2) / det;
                    let v = (b2 - a2).perp_dot(q - a2) / det;
                    if u >= -1e-7 && v >= -1e-7 && u + v <= 1.0 + 1e-7 {
                        return Ok(a.z + (b.z - a.z) * u + (c.z - a.z) * v + decalage);
                    }
                }
                Err("Garde-corps : un point du tracé sort du terrain hôte.".into())
            }
        }
    }
}

impl GardeCorps {
    /// Altimétrie de la base : niveau et décalage sans hôte, sinon hôte et décalage.
    pub(super) fn altimetrie(&self, p: &Projet) -> Result<Altimetrie, String> {
        let niveau = |id: &str| p.niveau(id).map(|n| n.altitude).ok_or_else(|| "Niveau du garde-corps absent.".to_string());
        let absent = || format!("Garde-corps « {} » : hôte absent.", self.nom);
        Ok(match &self.hote {
            None => Altimetrie::Plate(niveau(&self.niveau)? + self.decalage),
            Some(HoteGardeCorps::Escalier { id, cote, .. }) => {
                let e = p.escaliers.iter().find(|e| &e.id == id).ok_or_else(absent)?;
                let trace: Vec<DVec2> = self.trace.iter().map(|q| DVec2::from_array(*q)).collect();
                Altimetrie::Profil { profil: e.profil_rive(p, &trace, *cote)?, trace, decalage: self.decalage }
            }
            Some(HoteGardeCorps::Terrain { id }) => {
                let t = p.terrains.iter().find(|t| &t.id == id).ok_or_else(absent)?;
                Altimetrie::Triangles { tris: t.triangles()?, decalage: self.decalage - p.ngf() }
            }
            Some(HoteGardeCorps::Dalle { id }) => {
                let d = p.dalles.iter().find(|d| &d.id == id && accepte_dalle(d.sorte)).ok_or_else(absent)?;
                Altimetrie::Plate(niveau(&d.niveau)? + d.decalage + self.decalage)
            }
            Some(HoteGardeCorps::Mur { id }) => {
                let m = p.murs.iter().find(|m| &m.id == id).ok_or_else(absent)?;
                Altimetrie::Plate(p.bas_haut(m).ok_or_else(absent)?.1 + self.decalage)
            }
        })
    }
}

impl Projet {
    /// Recalcule le tracé des garde-corps posés sur un escalier (côté et retrait) : ils
    /// suivent sa largeur, son tracé et ses déplacements.
    pub fn synchroniser_garde_corps(&mut self) {
        for g in &mut self.garde_corps {
            if let Some(HoteGardeCorps::Escalier { id, cote, retrait }) = &g.hote
                && let Some(e) = self.escaliers.iter().find(|e| &e.id == id)
            {
                g.trace = e.trace_garde_corps(*cote, *retrait);
                g.niveau = e.niveau.clone();
            }
        }
    }
}

#[cfg(test)]
#[path = "tests_garde_corps_hote.rs"]
mod tests;
