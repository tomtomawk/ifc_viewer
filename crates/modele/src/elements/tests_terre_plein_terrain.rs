//! Terrain de référence d'un terre-plein : calage, terrains superposés, sortie du terrain.
use crate::elements::site::Terrain;
use crate::elements::terrain_couches::couches_terrain_naturel;
use crate::elements::terre_plein::{couches_terrain, remblai};
use crate::*;

fn terrain(id: &str, z: f64, demi: f64) -> Terrain {
    Terrain { id: id.into(), nom: id.to_uppercase(), contour: vec![[-demi, -demi, z], [demi, -demi, z], [demi, demi, z], [-demi, demi, z]], points: vec![], type_terrain: None }
}

/// Terre-plein 10 × 10 m sans talus, sous-face à 0 (dessus à +200, 200 mm d'épaisseur).
fn projet(terrains: Vec<Terrain>) -> Projet {
    let mut p = Projet::nouveau("TP");
    p.niveaux.push(Niveau { id: "n0".into(), nom: "RDC".into(), altitude: 0.0, origine: None });
    p.types_dalles.push(TypeCompose { sorte: Some(SorteDalle::TerrePlein), id: "tp".into(), nom: "Grave".into(), couches: vec![Couche { epaisseur: 200.0, ..Default::default() }], categorie: Default::default(), couches_detaillees: true, origine: None });
    p.terrains = terrains;
    p.dalles.push(Dalle { variante: None, phase: None, sous_projet: None, id: "d".into(), nom: "Terre-plein".into(), type_dalle: "tp".into(), niveau: "n0".into(), sorte: SorteDalle::TerrePlein, decalage: 200.0, contours: vec![vec![[-5000., -5000.], [5000., -5000.], [5000., 5000.], [-5000., 5000.]]], pentes: vec![], croquis: Vec::new(), talus_dessus: false, remblais: Vec::new(), type_remblai: None, terrain: None, origine: None });
    p
}

fn volume(p: &Projet) -> f64 {
    remblai(p, &p.dalles[0]).map_or(0.0, |r| r.volume / 1e9)
}

#[test]
fn terrains_superposes_le_plus_haut_ou_le_terrain_de_reference() {
    // terrain naturel à -1 m, terrain projeté à -0,5 m par-dessus
    let mut p = projet(vec![terrain("tn", -1000.0, 30_000.0), terrain("projete", -500.0, 30_000.0)]);
    // tous les terrains : le plus haut porte (0,5 m sur 100 m²), quel que soit l'ordre
    assert!((volume(&p) - 50.0).abs() < 0.5, "{}", volume(&p));
    p.terrains.reverse();
    assert!((volume(&p) - 50.0).abs() < 0.5, "{}", volume(&p));
    // terrain de référence : le terrain naturel seul (1 m)
    p.dalles[0].terrain = Some("tn".into());
    assert!((volume(&p) - 100.0).abs() < 0.5, "{}", volume(&p));
    p.verifier().unwrap();
}

#[test]
fn seul_le_terrain_de_reference_est_creuse() {
    // terre-plein enterré (dessus à -1,8 m) sous deux terrains superposés
    let mut p = projet(vec![terrain("tn", -1000.0, 30_000.0), terrain("projete", -500.0, 30_000.0)]);
    p.dalles[0].decalage = -1800.0;
    let creuse = |p: &Projet, k: usize| {
        let t = &p.terrains[k];
        couches_terrain(p, t).unwrap().tous() != couches_terrain_naturel(t, &p.type_terrain(t), p.ngf()).unwrap().tous()
    };
    assert!(creuse(&p, 0) && creuse(&p, 1));
    p.dalles[0].terrain = Some("tn".into());
    assert!(creuse(&p, 0) && !creuse(&p, 1));
}

#[test]
fn sortie_du_terrain_signalee() {
    // terrain plus grand que la plate-forme : rien à signaler
    let p = projet(vec![terrain("tn", -1000.0, 30_000.0)]);
    assert!(!remblai(&p, &p.dalles[0]).unwrap().hors_terrain);
    // terrain de 6 × 6 m sous une plate-forme de 10 × 10 m : signalé, volume partiel
    let p = projet(vec![terrain("tn", -1000.0, 3000.0)]);
    let r = remblai(&p, &p.dalles[0]).unwrap();
    assert!(r.hors_terrain && r.volume / 1e9 < 40.0, "{}", r.volume / 1e9);
}

#[test]
fn terrain_de_reference_absent_ou_hors_terre_plein_refuse() {
    let mut p = projet(vec![terrain("tn", -1000.0, 30_000.0)]);
    p.dalles[0].terrain = Some("absent".into());
    assert!(p.verifier().is_err());
    p.dalles[0].terrain = Some("tn".into());
    p.dalles[0].sorte = SorteDalle::Dalle;
    assert!(p.verifier().is_err());
    // relu depuis le JSON
    p.dalles[0].sorte = SorteDalle::TerrePlein;
    let relu = Projet::lire_json(&p.json().unwrap()).unwrap();
    assert_eq!(relu.dalles[0].terrain.as_deref(), Some("tn"));
}
