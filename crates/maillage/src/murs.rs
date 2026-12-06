//! Maillage des couches de mur et représentation détaillée des ossatures.

use crate::materiaux::{Tables, coupe_materiau, motif_surface, opacite, rendu_materiau};
use formats::ifc::geom::{Part, ProductGeom};
use glam::Vec4;
use modele::famille::modelee::VisibiliteElement;
use modele::identifiants::id_natif;
use modele::volumes::solides::Tri;
use modele::{CategorieMateriau as Cat, Mur, Projet, TypeCompose};
use scene::CoucheCoupe;

pub(crate) fn geometrie(
    projet: &Projet,
    m: &Mur,
    type_mur: &TypeCompose,
    solide: Vec<Tri>,
    tables: &mut Tables<'_>,
    bandes_ossatures: &mut Vec<(u64, Vec<CoucheCoupe>)>,
) -> ProductGeom {
    let id = id_natif("mur", &m.id);
    // matériau d'un mur monocouche (couche d'assemblage) : couleur et motif de coupe
    // (membranes, sans épaisseur, ignorées)
    let epaisses = type_mur.couches_epaisses();
    let materiau = match epaisses.as_slice() {
        [(c, _)] => projet.materiau_resolu(c.materiau.as_deref(), Cat::Murs),
        _ => None,
    };
    let couleur = materiau.as_ref().map_or([0.72, 0.72, 0.69, 1.0], |x| {
        let [r, g, b] = x.couleur.map(|c| c as f32 / 255.0);
        [r, g, b, 1.0]
    });
    let couleur = opacite(materiau.as_ref(), couleur);
    let mut detail = None;
    let neutre = Vec4::new(0.0, 0.0, 0.0, 1.0);
    if let Some(x) = &materiau {
        let mut bandes = coupe_materiau(
            projet,
            x,
            vec![neutre, neutre],
            projet.trait_coupe(epaisses.first().map(|c| c.0), Cat::Murs),
        );
        match m.axe {
            modele::Axe::Arc { centre, .. } => {
                for bande in &mut bandes {
                    bande.centre_isolation = Some([centre[0] * 0.001, centre[1] * 0.001]);
                }
            }
            // mur droit : axe et épaisseur de la couche, pour la ligne d'isolant en plan
            modele::Axe::Droit { debut, fin } => {
                let axe = (
                    [debut[0] * 0.001, debut[1] * 0.001],
                    [fin[0] * 0.001, fin[1] * 0.001],
                );
                for bande in &mut bandes {
                    bande.axe_isolation = Some(([axe.0, axe.1], type_mur.epaisseur() * 0.001));
                }
            }
        }
        let cases = modele::murs::ossature::bandes_mur(projet, m);
        if let (Some(o), false) = (
            modele::murs::ossature::ossature_mur(projet, m),
            cases.is_empty(),
        ) {
            let membrure = projet
                .materiau(o.materiau())
                .cloned()
                .unwrap_or_else(|| projet.materiau_par_defaut(o.materiau()));
            // membrures à la plume de la couche, remplissage à une plume plus fine
            let trait_mm = bandes[0].trait_mm;
            let trait_remplissage =
                projet.epaisseurs_plumes()[(o.plume_remplissage() - 1) as usize];
            let decoupees = cases
                .iter()
                .flat_map(|case| {
                    let plans: Vec<Vec4> = case
                        .plans
                        .iter()
                        .map(|q| {
                            Vec4::new(q[0] as f32, q[1] as f32, q[2] as f32, (q[3] * 0.001) as f32)
                        })
                        .collect();
                    if case.membrure {
                        coupe_materiau(projet, &membrure, plans, trait_mm)
                    } else {
                        bandes
                            .iter()
                            .cloned()
                            .map(|mut b| {
                                b.plans = plans.clone();
                                b.trait_mm = trait_remplissage;
                                b
                            })
                            .collect()
                    }
                })
                .collect();
            bandes_ossatures.push((id, decoupees));
            let (remplissage, membrures) = modele::murs::ossature::repartir(&solide, &cases);
            if !membrures.is_empty() && !remplissage.is_empty() {
                detail = Some((membrure, remplissage, membrures));
            }
        }
        tables.couches_coupe.push((id, bandes));
    } else if epaisses.len() == 1 {
        // mur sans matériau : poché et hachures par défaut, mais en bande de coupe, pour
        // que les jonctions entre murs identiques se lisent sans trait
        tables.couches_coupe.push((
            id,
            vec![CoucheCoupe {
                plans: vec![neutre, neutre],
                couleur: [184, 184, 176, 255],
                fond: [255, 255, 255, 255],
                motif_fond: None,
                motif: None,
                couleur_motif: [70, 70, 70, 255],
                hachure_defaut: true,
                isolation: false,
                centre_isolation: None,
                axe_isolation: None,
                trait_mm: projet.trait_coupe(epaisses.first().map(|c| c.0), Cat::Murs),
            }],
        ));
    }

    let en_m = |tris: Vec<Tri>| tris.into_iter().map(|t| t.map(|v| v * 0.001)).collect();
    let mut noms = vec![Some(materiau.as_ref().map_or_else(
        || format!("\0type-mur:{}", m.type_mur),
        |materiau| materiau.nom.clone(),
    ))];
    let rendu = materiau
        .as_ref()
        .map(|m| rendu_materiau(m, couleur, tables.apparences));
    let motif = materiau
        .as_ref()
        .and_then(|m| motif_surface(projet, m, tables.motifs));
    let mut objet = ProductGeom {
        id,
        parts: vec![Part {
            color: couleur,
            tris: en_m(solide),
        }],
        lignes: Vec::new(),
        rendu: vec![rendu],
        motifs: vec![motif],
        visibilite: Vec::new(),
    };
    if let Some((membrure, remplissage, membrures)) = detail {
        let [r, g, b] = membrure.couleur.map(|c| c as f32 / 255.0);
        let couleur_membrure = opacite(Some(&membrure), [r, g, b, 1.0]);
        let simplifie = VisibiliteElement {
            eleve: false,
            ..Default::default()
        }
        .masque();
        let eleve = VisibiliteElement {
            faible: false,
            moyen: false,
            ..Default::default()
        }
        .masque();

        objet.parts.extend([
            Part {
                color: couleur,
                tris: en_m(remplissage),
            },
            Part {
                color: couleur_membrure,
                tris: en_m(membrures),
            },
        ]);
        noms.extend([noms[0].clone(), Some(membrure.nom.clone())]);
        objet.rendu.extend([
            rendu,
            Some(rendu_materiau(
                &membrure,
                couleur_membrure,
                tables.apparences,
            )),
        ]);
        objet
            .motifs
            .extend([motif, motif_surface(projet, &membrure, tables.motifs)]);
        objet.visibilite = vec![simplifie, eleve, eleve];
    }
    tables.materiaux_parts.push(noms);
    objet
}
