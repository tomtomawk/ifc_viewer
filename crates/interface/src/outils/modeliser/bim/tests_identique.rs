//! Tests de Créer à l'identique (CS).
use super::*;
use crate::zones::ruban::Outil;
use glam::DVec2;
use modele::elements::genre::GenreElement;
use modele::elements::modenature::{Modenature, TypeModenature};
use modele::elements::poutre::{Arase, Justification, PosePoutre};

fn projet() -> modele::Projet {
    let mut projet = modele::Projet::nouveau("Créer à l'identique");
    projet.niveaux.push(modele::Niveau {
        id: "rdc".into(),
        nom: "RDC".into(),
        altitude: 0.0,
        origine: None,
    });
    projet.ajouter_vue_plan("rdc", 1200.0).unwrap();
    projet
}

fn app(projet: modele::Projet, id: &str) -> (Application, egui::Context) {
    let ctx = egui::Context::default();
    let mut app = Application::new(&eframe::CreationContext::_new_kittest(ctx.clone()), None);
    app.options = Default::default();
    let chemin =
        std::env::temp_dir().join(format!("identique-{}.bem", noyau::uuid::uuid()));
    app.natif = Some((projet, chemin));
    app.bim.selection = vec![id.to_owned()];
    (app, ctx)
}

fn taper_cs(app: &mut Application, ctx: &egui::Context) {
    for lettre in ["c", "s"] {
        let mut sortie = ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::Text(lettre.into())],
                ..Default::default()
            },
            |ui| app.clavier_raccourcis(ui.ctx()),
        );
        // sans rendu, les textures ne sont pas appliquées : epaint refuse de les jeter en debug
        sortie.textures_delta.clear();
    }
}

/// Chaque genre d'élément du modèle est traité par CS (outil activé : l'élément absent
/// est signalé introuvable) ou refusé avec une raison. Ajouter un genre à
/// `GenreElement` impose de le classer dans `preparer_identique` (match sans joker) ;
/// un genre refusé doit figurer ici, avec sa raison montrée à l'utilisateur.
#[test]
fn cs_traite_ou_refuse_chaque_genre_avec_une_raison() {
    use GenreElement as G;
    let refuses = [G::Importe, G::Lien, G::Feuille, G::Nomenclature];
    let (mut app, _ctx) = app(projet(), "absent");
    for &genre in GenreElement::TOUS {
        let Err(erreur) = app.preparer_identique(genre, "absent") else { panic!("{genre:?} : élément absent accepté") };
        let refus = super::identique::hors_identique(genre, "");
        if refuses.contains(&genre) {
            let raison = erreur.strip_prefix(&refus).unwrap_or_else(|| panic!("{genre:?} : {erreur}"));
            assert!(raison.len() > 20, "{genre:?} : raison trop courte « {raison} »");
        } else {
            assert!(!erreur.starts_with(&refus), "{genre:?} refusé sans être déclaré : {erreur}");
        }
    }
    if let Some((_, chemin)) = &app.natif {
        echanges::enregistrement::effacer_recuperation(chemin);
    }
}

#[test]
fn cs_refuse_une_vue_en_plan_avec_un_message() {
    let projet = projet();
    let vue = projet.vues[0].id.clone();
    let (mut app, _ctx) = app(projet, &vue);
    let erreur = app.creer_identique().unwrap_err();
    assert!(erreur.contains("vues") && erreur.contains("Annoter > Vues"), "{erreur}");
    assert_eq!(app.ruban_edition.outil(), None);
}

#[test]
fn cs_d_un_niveau_demande_une_coupe() {
    let (mut app, _ctx) = app(projet(), "rdc");
    let erreur = app.creer_identique().unwrap_err();
    assert!(erreur.contains("coupe ou une élévation"), "{erreur}");
}

#[test]
fn cs_d_un_profile_reprend_type_face_hauteur_et_depuis_le_haut() {
    let mut projet = modele::Projet::depuis_gabarit("Profilés", &modele::gabarit::Gabarit::defaut());
    let rdc = projet.niveaux[0].id.clone();
    let prm = modele::creation::ParametresMur {
        hauteur: 3000.0,
        implantation: modele::creation::Implantation::Axe,
        niveau: Some(rdc),
        ..Default::default()
    };
    projet.ajouter_mur_axe(modele::Axe::Droit { debut: [0.0, 0.0], fin: [5000.0, 0.0] }, &prm).unwrap();
    projet.ajouter_mur_axe(modele::Axe::Droit { debut: [0.0, 4000.0], fin: [5000.0, 4000.0] }, &prm).unwrap();
    let hote = |p: &modele::Projet, y: f64| {
        let m = p.murs.iter().find(|m| matches!(m.axe, modele::Axe::Droit { debut, .. } if debut[1] == y)).unwrap();
        m.assemblage.clone().unwrap_or_else(|| m.id.clone())
    };
    let (premier, second) = (hote(&projet, 0.0), hote(&projet, 4000.0));
    projet.types_modenatures.push(TypeModenature { id: "corniche".into(), nom: "Corniche".into(), creux: false, profil: None, largeur: 80.0, hauteur: 250.0, materiau: None, decalage: 0.0, retrait: 0.0 });
    let source = Modenature { id: "profile".into(), nom: "Profilé".into(), mur: premier, type_modenature: "corniche".into(), interieur: true, hauteur: 300.0, depuis_haut: true, debut: None, fin: None };
    projet.modenatures.push(source.clone());
    let (mut app, ctx) = app(projet, &source.id);
    taper_cs(&mut app, &ctx);
    assert_eq!(app.ruban_edition.outil(), Some(Outil::Modenature), "{:?}", app.error);
    assert!(app.selection_bim().is_empty());
    let r = &app.bim.modenature;
    assert_eq!((r.type_id.as_deref(), r.hauteur, r.depuis_haut, r.interieur), (Some("corniche"), 300.0, true, Some(true)));
    // clic du côté extérieur du second mur, à la hauteur du profilé source : la face imposée l'emporte
    let p = &app.natif.as_ref().unwrap().0;
    let (_, _, _, haut) = p.face_modenature(&Modenature { mur: second.clone(), ..source.clone() }).unwrap();
    let resultat = app.poser_modenature(&second, glam::DVec3::new(2500.0, 4500.0, haut - source.hauteur));
    let (projet, chemin) = app.natif.as_ref().unwrap();
    echanges::enregistrement::effacer_recuperation(chemin);
    resultat.unwrap();
    assert_eq!(projet.modenatures.len(), 2);
    let nouveau = &projet.modenatures[1];
    assert_eq!(nouveau.mur, second);
    assert_eq!(
        (nouveau.type_modenature.as_str(), nouveau.interieur, nouveau.hauteur, nouveau.depuis_haut),
        ("corniche", true, 300.0, true)
    );
}

#[test]
fn cs_reprend_les_reglages_utilises_par_le_trace_de_poutre() {
    let mut projet = projet();
    projet.types_poutres.push(modele::elements::poutre::TypeSection { id: "poutre-360".into(), nom: "Poutre 360 × 510".into(), profil: None, largeur: 360.0, hauteur: 510.0, materiau: None });
    projet.barres.push(modele::Barre {
        id: "poutre".into(),
        nom: "Poutre".into(),
        genre: modele::GenreBarre::Poutre,
        niveau: "rdc".into(),
        debut: [0.0, 0.0, 2450.0],
        fin: [4000.0, 0.0, 2450.0],
        type_barre: "poutre-360".into(),
        rotation: 0.0,
        sommet: None,
        origine: None,
        pose: PosePoutre {
            justification: Justification::Droite,
            arase: Arase::Inferieure,
        },
    });
    let (mut app, ctx) = app(projet, "poutre");
    taper_cs(&mut app, &ctx);
    assert_eq!(app.ruban_edition.outil(), Some(Outil::Poutre));
    assert!(app.selection_bim().is_empty());
    app.creer_poutres(&[noyau::forme2d::Forme2D::Ligne([
        DVec2::Y * 2000.0,
        DVec2::new(5000.0, 2000.0),
    ])]);
    let (projet, chemin) = app.natif.as_ref().unwrap();
    echanges::enregistrement::effacer_recuperation(chemin);
    let barres = &projet.barres;
    assert_eq!(barres.len(), 2, "{:?}", app.error);
    let (source, nouvelle) = (&barres[0], &barres[1]);
    assert_ne!(nouvelle.id, source.id);
    assert_eq!(nouvelle.debut, [0.0, 2000.0, 2450.0]);
    assert_eq!(nouvelle.type_barre, source.type_barre);
    assert_eq!(nouvelle.pose.justification, source.pose.justification);
    assert_eq!(nouvelle.pose.arase, source.pose.arase);
}

#[test]
fn cs_cree_un_escalier_parametrique_sans_symboles_en_plan() {
    let mut projet = projet();
    let source = modele::Escalier {
        id: "escalier".into(),
        nom: "Escalier".into(),
        niveau: "rdc".into(),
        niveau_haut: None,
        decalage_bas: 100.0,
        decalage_haut: 0.0,
        hauteur: 3000.0,
        trace: vec![[0.0, 0.0], [4500.0, 0.0]],
        largeur: 1350.0,
        hauteur_marche: 165.0,
        paillasse: 200.0,
        sous_face: modele::elements::escalier::SousFace::Lissee,
        balance: None,
        usage: modele::elements::escalier_usage::UsageEscalier::Erp,
    };
    projet.escaliers.push(source.clone());
    let (mut app, ctx) = app(projet, &source.id);
    taper_cs(&mut app, &ctx);
    assert_eq!(app.ruban_edition.outil(), Some(Outil::Escalier));
    let trace = vec![[0.0, 4000.0], [5000.0, 4000.0]];
    let resultat = app.creer_escalier(trace.clone());
    let (projet, chemin) = app.natif.as_ref().unwrap();
    echanges::enregistrement::effacer_recuperation(chemin);
    resultat.unwrap();
    assert_eq!(projet.escaliers.len(), 2);
    let nouveau = &projet.escaliers[1];
    assert_ne!(nouveau.id, source.id);
    assert_eq!(nouveau.trace, trace);
    assert_eq!(
        (nouveau.largeur, nouveau.hauteur_marche, nouveau.paillasse),
        (source.largeur, source.hauteur_marche, source.paillasse)
    );
    assert_eq!((nouveau.sous_face, nouveau.usage), (source.sous_face, source.usage));
    assert_eq!(
        (nouveau.decalage_bas, nouveau.hauteur),
        (source.decalage_bas, source.hauteur)
    );
    assert!(modele::documentation::annotations(projet, &projet.vues[0]).is_empty());
}
