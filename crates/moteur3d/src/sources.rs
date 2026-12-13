//! Sources ponctuelles, en mètres et candelas RVB linéaires.
//! On borne le travail par pixel, même dans une maquette riche en luminaires.
use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub position: Vec3,
    pub intensite: Vec3,
}

pub(super) fn proches(sources: &[Source], oeil: Vec3) -> [[f32; 4]; 16] {
    let mut choix = [(f32::NEG_INFINITY, 0usize); 8];
    let mut sortie = [[0.; 4]; 16];
    for (i, s) in sources.iter().enumerate() {
        let d2 = s.position.distance_squared(oeil);
        let cd = s.intensite.max_element();
        if !d2.is_finite() || !s.intensite.is_finite() || cd <= 0. {
            continue;
        }
        let score = cd / (1. + d2);
        let j = choix.partition_point(|(v, _)| *v >= score);
        if j < choix.len() {
            choix[j..].rotate_right(1);
            choix[j] = (score, i);
        }
    }
    for (k, (score, i)) in choix.into_iter().enumerate() {
        if score < 0. { break; }
        let s = sources[i];
        // Extinction progressive jusqu'à 1 lux, portée maximale de 25 mètres.
        sortie[2*k] = s.position.extend(s.intensite.max_element().min(625.)).to_array();
        sortie[2*k+1] = s.intensite.extend(0.).to_array();
    }
    sortie
}

#[test]
fn budget_et_priorite() {
    let mut s: Vec<_> = (0..20).rev().map(|x| Source { position: Vec3::X * x as f32, intensite: Vec3::ONE }).collect();
    s.push(Source { position: Vec3::NAN, intensite: Vec3::ONE });
    assert_eq!(proches(&s, Vec3::ZERO)[14][0], 7.);
    assert_eq!(proches(&[], Vec3::ZERO)[0][3], 0.);
}
