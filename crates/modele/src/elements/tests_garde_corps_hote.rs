use super::*;
use crate::elements::escalier::Remplissage;
use crate::{Niveau, Projet};

fn projet() -> Projet {
    let mut p = Projet::nouveau("GC");
    p.niveaux = vec![Niveau { id: "rdc".into(), nom: "RDC".into(), altitude: 0.0, origine: None }, Niveau { id: "r1".into(), nom: "R+1".into(), altitude: 2800.0, origine: None }];
    p
}

fn escalier(trace: Vec<[f64; 2]>) -> Escalier {
    Escalier { id: "e".into(), nom: "E".into(), niveau: "rdc".into(), niveau_haut: Some("r1".into()), decalage_bas: 0.0, decalage_haut: 0.0, hauteur: 2800.0, trace, largeur: 1000.0, hauteur_marche: 175.0, paillasse: 150.0, sous_face: Default::default(), balance: None, usage: Default::default() }
}

fn garde_corps(hote: Option<HoteGardeCorps>, trace: Vec<[f64; 2]>) -> GardeCorps {
    GardeCorps { id: "g".into(), nom: "GC".into(), niveau: "rdc".into(), decalage: 0.0, trace, hauteur: 1000.0, remplissage: Remplissage::Barreaudage, type_garde_corps: None, hote }
}

/// Quart tournant à palier, côté extérieur (droite) : la base passe par les nez de
/// marche, monte sans jamais redescendre, reste horizontale sur le palier jusqu'à un
/// giron avant la volée suivante et arrive au plancher haut.
#[test]
fn base_sur_escalier_a_palier() {
    let mut p = projet();
    p.escaliers.push(escalier(vec![[0.0, 0.0], [2500.0, 0.0], [2500.0, 2500.0]]));
    let hote = HoteGardeCorps::Escalier { id: "e".into(), cote: CoteEscalier::Droite, retrait: 50.0 };
    let mut g = garde_corps(Some(hote), Vec::new());
    p.garde_corps.push(g.clone());
    p.synchroniser_garde_corps();
    g = p.garde_corps[0].clone();
    assert_eq!(g.trace, p.escaliers[0].trace_garde_corps(CoteEscalier::Droite, 50.0));
    let alt = g.altimetrie(&p).unwrap();
    let trace: Vec<DVec2> = g.trace.iter().map(|q| DVec2::from_array(*q)).collect();
    let longueur: f64 = trace.windows(2).map(|w| w[0].distance(w[1])).sum();
    let point = |s: f64| {
        let mut reste = s;
        for w in trace.windows(2) {
            let l = w[0].distance(w[1]);
            if reste <= l { return w[0].lerp(w[1], reste / l); }
            reste -= l;
        }
        *trace.last().unwrap()
    };
    let z: Vec<f64> = (0..=200).map(|k| alt.z(point(longueur * k as f64 / 200.0)).unwrap()).collect();
    assert!(z.windows(2).all(|w| w[1] >= w[0] - 1e-6), "{z:?}");
    assert!((z[0] - 175.0).abs() < 1e-6 && (z[200] - 2800.0).abs() < 1e-6, "{} {}", z[0], z[200]);
    // palier (altitude 8 × 175 = 1400) : horizontal autour de l'angle extérieur
    let coin = DVec2::new(2950.0, -450.0);
    assert!((alt.z(coin).unwrap() - 1400.0).abs() < 1e-6, "{}", alt.z(coin).unwrap());
    assert!(g.solides(&p).is_ok());
}

/// Le tracé suit l'escalier : largeur et déplacement.
#[test]
fn trace_resynchronise() {
    let mut p = projet();
    p.escaliers.push(escalier(vec![[0.0, 0.0], [4000.0, 0.0]]));
    p.garde_corps.push(garde_corps(Some(HoteGardeCorps::Escalier { id: "e".into(), cote: CoteEscalier::Gauche, retrait: 50.0 }), Vec::new()));
    p.synchroniser_garde_corps();
    assert_eq!(p.garde_corps[0].trace, vec![[0.0, 450.0], [4000.0, 450.0]]);
    p.escaliers[0].largeur = 1200.0;
    p.escaliers[0].trace = vec![[1000.0, 0.0], [5000.0, 0.0]];
    p.synchroniser_garde_corps();
    assert_eq!(p.garde_corps[0].trace, vec![[1000.0, 550.0], [5000.0, 550.0]]);
}

/// Terrain incliné (NGF), dalle, mur : la base suit l'hôte, décalage compris ; hors du
/// terrain, refus.
#[test]
fn base_sur_terrain_dalle_et_mur() {
    let mut p = projet();
    p.coordonnees_origine[2] = 50_000.0;
    p.terrains.push(serde_json::from_value(serde_json::json!({
        "id": "t", "nom": "T",
        "contour": [[0.0, 0.0, 50_000.0], [10_000.0, 0.0, 51_000.0], [10_000.0, 10_000.0, 51_000.0], [0.0, 10_000.0, 50_000.0]]
    })).unwrap());
    p.dalles.push(serde_json::from_value(serde_json::json!({
        "id": "d", "nom": "D", "type_dalle": "td", "niveau": "r1", "sorte": "dalle", "decalage": 20.0,
        "contours": [[[0.0, 0.0], [5000.0, 0.0], [5000.0, 5000.0], [0.0, 5000.0]]]
    })).unwrap());
    p.murs.push(serde_json::from_value(serde_json::json!({
        "id": "m", "nom": "M", "type_mur": "tm", "niveau": "rdc", "decalage_bas": 0.0,
        "haut": {"contrainte": "libre", "hauteur": 1100.0}, "axe": {"forme": "droit", "debut": [0.0, 0.0], "fin": [5000.0, 0.0]}
    })).unwrap());
    let mut g = garde_corps(Some(HoteGardeCorps::Terrain { id: "t".into() }), vec![[1000.0, 5000.0], [6000.0, 5000.0]]);
    g.decalage = 100.0;
    let alt = g.altimetrie(&p).unwrap();
    assert!((alt.z(DVec2::new(5000.0, 5000.0)).unwrap() - 600.0).abs() < 1e-6);
    assert!(alt.z(DVec2::new(-10.0, 5000.0)).is_err());
    g.hote = Some(HoteGardeCorps::Dalle { id: "d".into() });
    assert!((g.altimetrie(&p).unwrap().z(DVec2::ZERO).unwrap() - 2920.0).abs() < 1e-6);
    g.hote = Some(HoteGardeCorps::Mur { id: "m".into() });
    assert!((g.altimetrie(&p).unwrap().z(DVec2::ZERO).unwrap() - 1200.0).abs() < 1e-6);
    // hôte trouvé sous le tracé
    let q = DVec2::new(1000.0, 1000.0);
    assert_eq!(HoteGardeCorps::trouver(&p, "Terrain", q, None).unwrap(), HoteGardeCorps::Terrain { id: "t".into() });
    assert_eq!(HoteGardeCorps::trouver(&p, "Dalle", q, None).unwrap(), HoteGardeCorps::Dalle { id: "d".into() });
    assert_eq!(HoteGardeCorps::trouver(&p, "Mur", DVec2::new(1000.0, 150.0), None).unwrap(), HoteGardeCorps::Mur { id: "m".into() });
    assert!(HoteGardeCorps::trouver(&p, "Mur", q, None).is_err());
    p.escaliers.push(escalier(vec![[20_000.0, 0.0], [24_000.0, 0.0]]));
    assert_eq!(HoteGardeCorps::trouver(&p, "Escalier", DVec2::new(21_000.0, -420.0), None).unwrap(),
        HoteGardeCorps::Escalier { id: "e".into(), cote: CoteEscalier::Droite, retrait: 50.0 });
    // plafond : refusé comme hôte
    p.dalles[0].sorte = SorteDalle::Plafond;
    g.hote = Some(HoteGardeCorps::Dalle { id: "d".into() });
    assert!(g.altimetrie(&p).is_err() && g.hote.as_ref().unwrap().nom_dans(&p).is_none());
}

/// Format : l'hôte s'écrit `{"genre": …, "id": …}` et se relit.
#[test]
fn hote_en_json() {
    let g = garde_corps(Some(HoteGardeCorps::Escalier { id: "e".into(), cote: CoteEscalier::Droite, retrait: 50.0 }), vec![[0.0, 0.0], [1.0, 0.0]]);
    let v = serde_json::to_value(&g).unwrap();
    assert_eq!(v["hote"], serde_json::json!({"genre": "escalier", "id": "e", "cote": "droite", "retrait": 50.0}));
    assert_eq!(serde_json::from_value::<GardeCorps>(v).unwrap(), g);
    let v = serde_json::to_value(garde_corps(Some(HoteGardeCorps::Terrain { id: "t".into() }), Vec::new())).unwrap();
    assert_eq!(v["hote"], serde_json::json!({"genre": "terrain", "id": "t"}));
}
