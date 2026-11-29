use glam::Vec3;
use modele::famille::modelee::{Affichage, NiveauDetail, TypeVue};
use moteur2d::{Poche, coupe};
use noyau::trace2d::{Forme, Role};

#[test]
fn ossature_coupee_en_plan_montants_et_travees() {
    use modele::creation::ParametresMur;
    use modele::murs::ossature::Ossature;
    use modele::{Axe, Couche, FonctionCouche, Materiau, Projet, TypeCompose};
    let mut projet = Projet::nouveau("Ossature");
    let couche = Couche {
        materiau: Some("Laine".into()),
        epaisseur: 145.0,
        fonction: FonctionCouche::Structure,
        ossature: Some(Ossature {
            materiau: Some("Sapin".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    projet.types_murs.push(TypeCompose {
        sorte: None,
        id: "mob".into(),
        nom: "MOB".into(),
        couches: vec![couche],
        categorie: None,
        couches_detaillees: true,
        origine: None,
    });
    projet.materiaux.push(Materiau {
        nom: "Sapin".into(),
        couleur: [200, 150, 90],
        ..Default::default()
    });
    projet.materiaux.push(Materiau {
        nom: "Laine".into(),
        couleur: [250, 230, 120],
        motif: modele::MotifCoupe::Isolation,
        ..Default::default()
    });
    let options = ParametresMur {
        type_mur: Some("mob".into()),
        ..Default::default()
    };
    projet
        .ajouter_mur([0.0, 0.0], [3000.0, 0.0], &options)
        .unwrap();
    projet
        .ajouter_mur_axe(
            Axe::Arc {
                debut: [17000.0, -8000.0],
                fin: [12000.0, -3000.0],
                centre: [12000.0, -8000.0],
                direct: true,
            },
            &options,
        )
        .unwrap();
    let scene = maillage::depuis_natif(&projet, std::path::Path::new("test.bem")).unwrap();
    let plan = Vec3::NEG_Z.extend((1.0 - scene.origin.z) as f32);
    let eleve = Affichage {
        detail: NiveauDetail::Eleve,
        vue: TypeVue::Plan,
    };
    let visible = vec![true; scene.objects.len()];
    let bois = [200, 150, 90, 255];
    let laine = [250, 230, 120, 255];
    for detail in NiveauDetail::TOUS {
        let vue_3d = Affichage {
            detail,
            vue: TypeVue::Vue3d,
        };
        for objet in &scene.objects {
            let couleurs: std::collections::HashSet<_> = [objet.opaque, objet.transparent]
                .into_iter()
                .flat_map(|r| scene.primitives_montrees(r, 3, vue_3d))
                .map(|triangle| triangle[0].color)
                .collect();
            assert!(couleurs.contains(&laine), "{detail:?}");
            assert_eq!(couleurs.contains(&bois), detail == NiveauDetail::Eleve);
        }
        if detail == NiveauDetail::Eleve {
            continue;
        }
        let dessin = coupe(
            &scene,
            &visible,
            Affichage { detail, ..eleve },
            plan,
            100.0,
            Poche::Materiau,
        );
        let surfaces: Vec<_> = dessin.iter().filter(|p| p.role == Role::Poche).collect();
        assert_eq!(surfaces.len(), scene.objects.len(), "{detail:?}");
        assert!(
            surfaces.iter().all(|p| p.style.couleur == laine),
            "{detail:?}"
        );
    }
    let primitives = coupe(
        &scene,
        &vec![true; scene.objects.len()],
        eleve,
        plan,
        100.0,
        Poche::Materiau,
    );
    let aire = |couleur: [u8; 4], droit: bool| -> f64 {
        primitives
            .iter()
            .filter(|p| p.role == Role::Poche && p.style.couleur == couleur)
            .flat_map(|p| match &p.forme {
                Forme::Triangles(t) => t.clone(),
                _ => Vec::new(),
            })
            .filter(|t| ((t[0].y + scene.origin.y).abs() < 0.5) == droit)
            .map(|t| (t[1] - t[0]).cross(t[2] - t[0]).length() / 2.0)
            .sum()
    };
    // mur droit de 3 m : 6 montants de 45 × 145, le reste en remplissage
    let (bois, laine) = (
        aire([200, 150, 90, 255], true),
        aire([250, 230, 120, 255], true),
    );
    assert!((bois - 6.0 * 0.045 * 0.145).abs() < 1e-6, "{bois}");
    assert!((bois + laine - 3.0 * 0.145).abs() < 1e-6, "{laine}");
    // la ligne d'isolant de chaque travée reste dans l'épaisseur du mur droit
    let hachures = coupe(
        &scene,
        &vec![true; scene.objects.len()],
        eleve,
        plan,
        100.0,
        Poche::Hachure,
    );
    let isolant: Vec<_> = hachures
        .iter()
        .filter(|p| p.role == Role::Hachure)
        .flat_map(|p| match &p.forme {
            Forme::Segments(s) => s.clone(),
            _ => Vec::new(),
        })
        .filter(|s| (s[0].y + scene.origin.y).abs() < 0.5)
        .collect();
    assert!(isolant.len() > 100);
    assert!(
        isolant
            .iter()
            .flatten()
            .all(|q| (q.y + scene.origin.y).abs() < 0.08
                && (-0.001..3.001).contains(&(q.x + scene.origin.x))),
        "ligne d'isolant hors du mur : {:?}",
        isolant
            .iter()
            .flatten()
            .filter(|q| !((q.y + scene.origin.y).abs() < 0.08
                && (-0.001..3.001).contains(&(q.x + scene.origin.x))))
            .map(|q| (
                ((q.x + scene.origin.x) * 1e4).round() / 1e4,
                ((q.y + scene.origin.y) * 1e4).round() / 1e4
            ))
            .take(12)
            .collect::<Vec<_>>()
    );
    // mur courbe (quart de cercle de 5 m de rayon) : 14 montants, sans doublon en face
    let (bois, laine) = (
        aire([200, 150, 90, 255], false),
        aire([250, 230, 120, 255], false),
    );
    let total = std::f64::consts::FRAC_PI_2 * 5.0 * 0.145;
    assert!(
        (bois + laine - total).abs() < 1e-3,
        "{bois} + {laine} / {total}"
    );
    assert!((bois - 14.0 * 0.045 * 0.145).abs() < 2e-3, "{bois}");
}
