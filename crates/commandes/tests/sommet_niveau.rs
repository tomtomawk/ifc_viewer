//! Contraintes hautes attachées à un niveau hors des murs : sommet des poteaux (recalé
//! après chaque commande) et arrivée des escaliers, comme le haut des murs.
#![allow(clippy::unwrap_used, reason = "tests d'intégration : les fonctions d'aide hors #[test] échouent par panique, comme les tests")]
use commandes::{Commande, Execution};
use modele::elements::poutre::SommetPoteau;
use modele::*;

/// Projet à trois niveaux (0, 3000, 6000) : identifiants des niveaux.
fn projet() -> (Projet, [String; 3]) {
    let mut p = Projet::depuis_gabarit("Sommets", &gabarit::Gabarit::defaut());
    p.niveaux.clear();
    p.vues.clear();
    for (nom, altitude) in [("RDC", 0.0), ("R+1", 3000.0), ("R+2", 6000.0)] {
        p = p.executer(Commande::Niveau { nom: nom.into(), altitude }).unwrap().0;
    }
    let n = |k: usize| p.niveaux[k].id.clone();
    let ids = [n(0), n(1), n(2)];
    (p, ids)
}

fn poteau(p: Projet, base: &str, sommet: Option<SommetPoteau>) -> (Projet, String) {
    let barre = Barre {
        id: String::new(),
        nom: "P1".into(),
        genre: GenreBarre::Poteau,
        niveau: base.into(),
        debut: [0.0, 0.0, 0.0],
        fin: [0.0, 0.0, 2500.0],
        type_barre: p.types_poteaux[0].id.clone(),
        rotation: 0.0,
        pose: Default::default(),
        sommet,
        origine: None,
    };
    let (p, ids) = p.executer(Commande::Barre { barre }).unwrap();
    (p, ids[0].clone())
}

fn barre<'a>(p: &'a Projet, id: &str) -> &'a Barre {
    p.barres.iter().find(|b| b.id == id).unwrap()
}

#[test]
fn le_sommet_du_poteau_suit_son_niveau() {
    let (p, [rdc, r1, _]) = projet();
    let (p, id) = poteau(p, &rdc, Some(SommetPoteau { niveau: r1.clone(), decalage: -200.0 }));
    // fin[2] recalé dès la création, quelle que soit la cote envoyée
    assert_eq!(barre(&p, &id).fin[2], 2800.0);
    // le niveau haut monte : le sommet suit
    let (p, _) = p.executer(Commande::ModifierNiveau { id: r1.clone(), nom: "R+1".into(), altitude: 3500.0 }).unwrap();
    assert_eq!(barre(&p, &id).fin[2], 3300.0);
    // le niveau de base monte : le sommet reste au niveau haut
    let (p, _) = p.executer(Commande::ModifierNiveau { id: rdc.clone(), nom: "RDC".into(), altitude: 500.0 }).unwrap();
    assert_eq!(barre(&p, &id).fin[2], 2800.0);
    // sommet libre : la hauteur n'est plus recalée
    let (libre, autre) = poteau(p.clone(), &rdc, None);
    let (libre, _) = libre.executer(Commande::ModifierNiveau { id: r1.clone(), nom: "R+1".into(), altitude: 4000.0 }).unwrap();
    assert_eq!(barre(&libre, &autre).fin[2], 2500.0);
    // le niveau du sommet ne peut pas être supprimé tant qu'il est utilisé
    assert!(p.executer(Commande::Supprimer { ids: vec![r1] }).is_err());
}

#[test]
fn deplacer_copier_et_refuser_un_sommet_invalide() {
    let (p, [rdc, r1, r2]) = projet();
    let (p, id) = poteau(p, &rdc, Some(SommetPoteau { niveau: r1.clone(), decalage: 0.0 }));
    // déplacé verticalement, comme un mur attaché : base et sommet montent ensemble
    let (q, _) = p.executer(Commande::Deplacer { ids: vec![id.clone()], delta: [0.0, 0.0, 100.0] }).unwrap();
    let b = barre(&q, &id);
    assert_eq!((b.debut[2], b.fin[2], b.sommet.as_ref().unwrap().decalage), (100.0, 3100.0, 100.0));
    // copié sur R+1 : le sommet passe au niveau situé à la même hauteur relative
    let (q, copies) = p.executer(Commande::CopierSurNiveau { ids: vec![id.clone()], niveau: r1.clone() }).unwrap();
    let c = barre(&q, &copies[0]);
    assert_eq!((c.niveau.as_str(), c.sommet.as_ref().unwrap().niveau.as_str(), c.fin[2]), (r1.as_str(), r2.as_str(), 3000.0));
    // sommet sur un niveau absent, ou sur une poutre : refusé
    let mut b = barre(&p, &id).clone();
    b.sommet = Some(SommetPoteau { niveau: "absent".into(), decalage: 0.0 });
    assert!(p.executer(Commande::Barre { barre: b }).is_err());
    // sommet sous la base : refusé
    let mut b = barre(&p, &id).clone();
    b.sommet = Some(SommetPoteau { niveau: rdc, decalage: -100.0 });
    assert!(p.executer(Commande::Barre { barre: b }).is_err());
    // JSON : le sommet est relu
    let relu = Projet::lire_json(&p.json().unwrap()).unwrap();
    assert_eq!(barre(&relu, &id).sommet, barre(&p, &id).sommet);
}

#[test]
fn escalier_attache_deplace_verticalement_comme_un_mur() {
    let (p, [rdc, r1, _]) = projet();
    let e = Escalier { id: String::new(), nom: "E".into(), niveau: rdc, niveau_haut: Some(r1), decalage_bas: 0.0, decalage_haut: 0.0, hauteur: 3000.0, trace: vec![[0.0, 0.0], [5000.0, 0.0]], largeur: 1000.0, hauteur_marche: 175.0, paillasse: 150.0, sous_face: Default::default(), balance: None, usage: Default::default() };
    let (p, ids) = p.executer(Commande::Escalier { escalier: e }).unwrap();
    let (p, _) = p.executer(Commande::Deplacer { ids: ids.clone(), delta: [0.0, 0.0, 200.0] }).unwrap();
    let e = p.escaliers.iter().find(|e| e.id == ids[0]).unwrap();
    assert_eq!((e.decalage_bas, e.decalage_haut), (200.0, 200.0));
}
