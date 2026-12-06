//! Couches membranes (0 mm, matériau seul) : règles des types composés, murs composés
//! (pas de mur d'assemblage pour la membrane), terre-plein sans épaisseur (surface).
use modele::creation::ParametresMur;
use modele::elements::site::Terrain;
use modele::{Couche, Dalle, FonctionCouche, Projet, SorteDalle, TypeCompose};

fn couche(materiau: &str, epaisseur: f64, fonction: FonctionCouche) -> Couche {
    Couche { materiau: Some(materiau.into()), epaisseur, fonction, ..Default::default() }
}

fn type_compose(id: &str, sorte: Option<SorteDalle>, couches: Vec<Couche>) -> TypeCompose {
    TypeCompose { id: id.into(), nom: id.into(), couches, couches_detaillees: true, categorie: None, origine: None, sorte }
}

#[test]
fn regles_des_membranes() {
    let membrane = couche("Film", 0.0, FonctionCouche::Membrane);
    let beton = couche("Béton", 200.0, FonctionCouche::Structure);
    // membrane de 0 mm avec une couche épaisse : valide partout
    assert!(type_compose("a", None, vec![beton.clone(), membrane.clone()]).verifier_couches(false).is_ok());
    // membrane épaisse, ou couche ordinaire de 0 mm : refusées
    assert!(type_compose("b", None, vec![beton.clone(), Couche { epaisseur: 5.0, ..membrane.clone() }]).verifier_couches(false).is_err());
    assert!(type_compose("c", None, vec![Couche { epaisseur: 0.0, ..beton.clone() }]).verifier_couches(true).is_err());
    // membrane seule : terre-plein seulement
    assert!(type_compose("d", None, vec![membrane.clone()]).verifier_couches(false).is_err());
    assert!(type_compose("e", Some(SorteDalle::TerrePlein), vec![membrane]).verifier_couches(true).is_ok());
}

#[test]
fn mur_compose_sans_mur_pour_la_membrane() {
    let mut p = Projet::nouveau("Membrane");
    p.types_murs.push(type_compose("t", None, vec![
        couche("Enduit", 20.0, FonctionCouche::Finition),
        couche("Pare-pluie", 0.0, FonctionCouche::Membrane),
        couche("Béton", 200.0, FonctionCouche::Structure),
    ]));
    let id = p.ajouter_mur([0.0, 0.0], [4000.0, 0.0], &ParametresMur { type_mur: Some("t".into()), ..Default::default() }).unwrap();
    p.completer_materiaux();
    p.verifier().unwrap();
    let couches = p.couches_assemblage(&id);
    assert_eq!(couches.len(), 2, "un mur par couche épaisse");
    let epaisseurs: Vec<f64> = couches.iter().map(|m| p.type_mur(&m.type_mur).unwrap().epaisseur()).collect();
    assert_eq!(epaisseurs, vec![20.0, 200.0]);
    maillage::depuis_natif(&p, std::path::Path::new("m.bem")).unwrap();
}

#[test]
fn terre_plein_sans_epaisseur() {
    let mut p = Projet::nouveau("TP");
    p.niveaux.push(modele::Niveau { id: "n0".into(), nom: "RDC".into(), altitude: 0.0, origine: None });
    p.types_dalles.push(type_compose("tp", Some(SorteDalle::TerrePlein), vec![couche("Grave non traitée", 0.0, FonctionCouche::Membrane)]));
    p.terrains.push(Terrain { id: "t".into(), nom: "TN".into(), contour: vec![[-30_000., -30_000., -1000.], [30_000., -30_000., -1000.], [30_000., 30_000., -1000.], [-30_000., 30_000., -1000.]], points: vec![], type_terrain: None });
    let mut d = Dalle { variante: None, phase: None, sous_projet: None, id: "d".into(), nom: "Terre-plein".into(), type_dalle: "tp".into(), niveau: "n0".into(), sorte: SorteDalle::TerrePlein, decalage: 200.0, contours: vec![vec![[0., 0.], [10_000., 0.], [10_000., 10_000.], [0., 10_000.]]], pentes: vec![], croquis: Vec::new(), talus_dessus: true, remblais: Vec::new(), type_remblai: None, terrain: None, origine: None };
    for k in 0..4 { d.definir_pente(0, k, Some(45.0)); }
    p.dalles.push(d.clone());
    p.completer_materiaux();
    p.verifier().unwrap();
    // remblai jusqu'au dessus : 1,2 m sous 100 m², plus les talus
    let r = modele::elements::terre_plein::remblai(&p, &d).unwrap();
    assert!(r.volume / 1e9 > 120.0, "{}", r.volume / 1e9);
    assert_eq!(p.volume_dalle(&d), Some(0.0));
    // scène : la surface du dessus seule, à +0,2 m, et le remblai
    let s = maillage::depuis_natif(&p, std::path::Path::new("tp.bem")).unwrap();
    let sommets = |o: &scene::SceneObject| s.vertices[o.opaque.start as usize..(o.opaque.start + o.opaque.count) as usize].to_vec();
    let surface = s.objects.iter().find(|o| { let v = sommets(o); !v.is_empty() && v.iter().all(|x| (x.pos[2] - 0.2).abs() < 1e-4) });
    assert!(surface.is_some(), "surface du terre-plein à +0,2 m");
    assert!(s.objects.len() >= 3, "terrain, terre-plein, remblai");
    // un élément autre qu'un terre-plein ne peut pas prendre un type sans épaisseur
    let mut q = p.clone();
    q.dalles[0].sorte = SorteDalle::Dalle;
    assert!(q.verifier().is_err());
}
