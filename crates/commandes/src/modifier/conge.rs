use crate::socle::interne::*;
use modele::murs::assemblage::{Reference, decaler_axe};
use modele::volumes::solides::hote;

fn mur_et_type<'a>(p: &'a Projet, id: &str) -> Result<(&'a Mur, &'a TypeCompose), String> {
    let (mur, type_mur) = if let Some(a) = p.assemblage(id) {
        let couches = p.couches_assemblage(id);
        let premier = couches.first().copied().ok_or("Assemblage vide.")?;
        let t = p.type_mur(&a.type_mur).ok_or("Type du mur absent.")?;
        if couches.len() != t.couches.len()
            || couches.iter().any(|m| {
                m.niveau != premier.niveau
                    || m.decalage_bas != premier.decalage_bas
                    || m.haut != premier.haut
                    || !matches!(m.axe, Axe::Droit { .. })
            })
        {
            return Err(
                "Le congé exige un assemblage complet de couches droites de même hauteur.".into(),
            );
        }
        (premier, t)
    } else {
        let m = p
            .murs
            .iter()
            .find(|m| m.id == id && m.assemblage.is_none())
            .ok_or("Le congé exige deux murs droits entiers.")?;
        (m, p.type_mur(&m.type_mur).ok_or("Type du mur absent.")?)
    };
    Ok((mur, type_mur))
}

/// Chaque droite est orientée de son extrémité fixe vers celle à modifier.
fn arc_tangent([a, b]: [DVec2; 2], [c, d]: [DVec2; 2], rayon: f64) -> Result<Axe, String> {
    let u = (a - b)
        .try_normalize()
        .ok_or("Premier mur de longueur nulle.")?;
    let v = (c - d)
        .try_normalize()
        .ok_or("Second mur de longueur nulle.")?;
    let croix = u.perp_dot(v);
    if croix.abs() < 1e-8 {
        return Err("Les murs parallèles ne forment pas de congé.".into());
    }
    let coin = a + u * ((c - a).perp_dot(v) / croix);
    // R / tan(demi-angle entre les deux parties conservées).
    let retrait = rayon * (1.0 + u.dot(v)) / croix.abs();
    let debut = coin + u * retrait;
    let fin = coin + v * retrait;
    let direct = croix < 0.0;
    let centre = debut + u.perp() * (rayon * croix.signum());
    let arc = Axe::Arc {
        debut: debut.to_array(),
        fin: fin.to_array(),
        centre: centre.to_array(),
        direct,
    };
    if !centre.is_finite()
        || (a - debut).dot(u) < 1.0
        || (c - fin).dot(v) < 1.0
        || !arc.longueur().is_finite()
        || arc.longueur() < 1.0
    {
        return Err("Ce rayon ne tient pas entre les deux extrémités conservées.".into());
    }
    Ok(arc)
}

pub(super) fn executer(
    p: &mut Projet,
    murs: [String; 2],
    fins: [bool; 2],
    rayon: f64,
) -> Result<Vec<String>, String> {
    let [a, b] = murs.each_ref();
    if a == b {
        return Err("Choisissez deux murs distincts.".into());
    }
    let (ma, ta) = mur_et_type(p, a)?;
    let (mb, tb) = mur_et_type(p, b)?;
    if ta.id != tb.id
        || ma.niveau != mb.niveau
        || ma.decalage_bas != mb.decalage_bas
        || ma.haut != mb.haut
    {
        return Err(
            "Choisissez deux murs de même type, avec les mêmes limites basse et haute.".into(),
        );
    }
    let demolition = p.demolitions.get(a).cloned();
    if ma.phase != mb.phase
        || ma.variante != mb.variante
        || ma.sous_projet != mb.sous_projet
        || demolition.as_ref() != p.demolitions.get(b)
    {
        return Err("Les deux murs doivent appartenir au même contexte de projet.".into());
    }
    if fins[0] == fins[1] && !ta.couches.iter().eq(ta.couches.iter().rev()) {
        return Err("Inversez le sens de l’un des murs pour raccorder leurs couches.".into());
    }
    if !rayon.is_finite() || rayon - ta.epaisseur() / 2.0 < 1.0 {
        return Err("Le rayon doit dépasser la demi-épaisseur du mur d’au moins 1 mm.".into());
    }

    let mut nouveau = ma.clone();
    nouveau.type_mur = ta.id.clone();
    let mut extremites = [[DVec2::ZERO; 2]; 2];
    for (i, id) in murs.iter().enumerate() {
        let Axe::Droit { debut, fin } = hote(p, id)?.0 else {
            return Err("Le congé exige deux murs droits.".into());
        };
        extremites[i] = if fins[i] { [debut, fin] } else { [fin, debut] }.map(DVec2::from_array);
    }
    let Axe::Arc {
        debut,
        fin,
        centre,
        direct,
    } = arc_tangent(extremites[0], extremites[1], rayon)?
    else {
        unreachable!("Le raccord est un arc");
    };
    let epaisseur = ta.epaisseur();
    let implantations = murs.each_ref().map(|id| {
        ta.decalage_reference(p.implantations.get(id).copied().unwrap_or(Reference::Axe))
    });
    for (i, (id, tangence)) in murs.iter().zip([debut, fin]).enumerate() {
        let couches = p
            .assemblages
            .iter()
            .find(|a| a.id == *id)
            .map(|a| a.couches.as_slice())
            .unwrap_or_default();
        let concerne = |x: &str| x == id || couches.iter().any(|c| c == x);
        if p.profils_murs.keys().any(|x| concerne(x))
            || p.attaches_toitures.keys().any(|x| concerne(x))
            || p.modenatures.iter().any(|m| concerne(&m.mur))
            || p.garde_corps
                .iter()
                .any(|g| g.hote.as_ref().is_some_and(|h| concerne(h.id())))
        {
            return Err("Le congé exige des murs sans profil modifié, attache à une toiture, profilé ou garde-corps hébergé.".into());
        }
        let [fixe, ancien] = extremites[i];
        let tangence = DVec2::from_array(tangence);
        let direction = (ancien - fixe).normalize();
        let longueur = (tangence - fixe).dot(direction);
        let decalage_debut = if fins[i] {
            0.0
        } else {
            fixe.distance(ancien) - longueur
        };
        for o in p.ouvertures.iter_mut().filter(|o| concerne(&o.mur)) {
            let abscisse = o.abscisse - decalage_debut;
            if abscisse - o.largeur / 2.0 < -1e-6 || abscisse + o.largeur / 2.0 > longueur + 1e-6 {
                return Err(format!("Le congé couperait l’ouverture « {} ».", o.nom));
            }
            o.abscisse = abscisse;
        }
        let normale = if fins[i] {
            direction.perp()
        } else {
            -direction.perp()
        };
        let point = tangence + normale * implantations[i];
        p.deplacer_extremite_justification(id, fins[i], point.to_array())?;
    }

    // Le premier mur fixe le sens des couches le long de l’arc.
    nouveau.axe = if fins[0] {
        Axe::Arc {
            debut,
            fin,
            centre,
            direct,
        }
    } else {
        Axe::Arc {
            debut: fin,
            fin: debut,
            centre,
            direct: !direct,
        }
    };
    let rayon_interieur = decaler_axe(
        &nouveau.axe,
        if direct == fins[0] {
            epaisseur / 2.0
        } else {
            -epaisseur / 2.0
        },
    );
    if rayon_interieur.longueur() < 1.0 {
        return Err("La face intérieure du congé doit mesurer au moins 1 mm.".into());
    }
    nouveau.id = crate::socle::execution::identite(p, "mur");
    nouveau.nom = "Congé".into();
    nouveau.assemblage = None;
    nouveau.origine = None;
    let id = nouveau.id.clone();
    p.murs.push(nouveau);
    p.eclater_mur(&id)?;
    if let Some(phase) = demolition {
        p.demolitions.insert(id.clone(), phase);
    }
    p.arrondir();
    Ok(murs.into_iter().chain([id]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use modele::creation::{Implantation, ParametresMur};
    use modele::volumes::solides::repere;

    fn raccord(
        p: &Projet,
        murs: &[String; 2],
        rayon: f64,
    ) -> Result<(Projet, Vec<String>), String> {
        p.executer(Commande::CongeMurs {
            murs: murs.clone(),
            fins: [true, false],
            rayon,
        })
    }

    #[test]
    fn faces_tangentes_aux_murs_composes_implantes_sur_une_face() {
        let mut p = Projet::depuis_gabarit("Congé", &modele::gabarit::Gabarit::defaut());
        let t = p
            .types_murs
            .iter()
            .find(|t| t.couches.len() > 1)
            .unwrap()
            .clone();
        let param = ParametresMur {
            type_mur: Some(t.id),
            implantation: Implantation::Exterieure,
            ..ParametresMur::default()
        };
        let murs = [
            p.ajouter_mur([0., 0.], [4000., 0.], &param).unwrap(),
            p.ajouter_mur([4000., 0.], [5200., 3000.], &param).unwrap(),
        ];
        let (q, ids) = raccord(&p, &murs, 600.).unwrap();
        let couches = q.couches_assemblage(&ids[2]);
        assert_eq!(couches.len(), t.couches.len());
        let (axe, _, _) = hote(&q, &ids[2]).unwrap();
        let Axe::Arc { debut, centre, .. } = axe else {
            panic!("Arc attendu")
        };
        assert!(
            (DVec2::from_array(debut).distance(DVec2::from_array(centre)) - 600.).abs() < 0.001
        );
        for ((courbe, avant), apres) in couches
            .into_iter()
            .zip(q.couches_assemblage(&murs[0]))
            .zip(q.couches_assemblage(&murs[1]))
        {
            for (axe, s, t) in [
                (avant.axe, avant.axe.longueur(), 0.0),
                (apres.axe, 0.0, courbe.axe.longueur()),
            ] {
                let (p, u) = repere(&axe, s);
                let (q, v) = repere(&courbe.axe, t);
                assert!(p.distance(q) < 0.002);
                assert!(u.dot(v) > 0.999999);
            }
        }
    }

    #[test]
    fn rayon_invalide_ou_baie_coupee_refuses_et_baie_conservee_en_place() {
        let mut p = Projet::nouveau("Congé");
        let param = ParametresMur::default();
        let murs = [
            p.ajouter_mur([0., 0.], [4000., 0.], &param).unwrap(),
            p.ajouter_mur([4000., 0.], [4000., 3000.], &param).unwrap(),
        ];
        p = p
            .executer(Commande::Ouverture {
                mur: murs[1].clone(),
                genre: modele::GenreOuverture::Porte,
                type_ouverture: None,
                abscisse: 1600.,
                largeur: 800.,
                hauteur: 2100.,
                allege: 0.,
            })
            .unwrap()
            .0;
        assert!(raccord(&p, &murs, 120.).is_err());
        assert!(raccord(&p, &murs, 3500.).is_err());
        assert!(raccord(&p, &murs, 1500.).unwrap_err().contains("ouverture"));
        let (q, ids) = raccord(&p, &murs, 600.).unwrap();
        assert_eq!(q.ouvertures[0].abscisse, 1000.0);
        assert_eq!(p.ouvertures[0].abscisse, 1600.0);
        let arc = hote(&q, &ids[2]).unwrap().0;
        assert_eq!(
            arc,
            Axe::Arc {
                debut: [3400., 0.],
                fin: [4000., 600.],
                centre: [3400., 600.],
                direct: true
            }
        );
    }
}
