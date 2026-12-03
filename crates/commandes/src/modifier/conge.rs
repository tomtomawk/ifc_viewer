use crate::socle::interne::*;
use modele::murs::assemblage::{Reference, decaler_axe};
use modele::volumes::solides::{hote, repere};
use noyau::conge::{Coin, tangent};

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

/// Retrouve un raccord de deux murs aux extrémités d'un arc, sur leur axe à mi-épaisseur.
pub fn appuis(p: &Projet, id: &str) -> Option<([String; 2], [bool; 2], Coin)> {
    let (axe, epaisseur, _) = hote(p, id).ok()?;
    let Axe::Arc {
        debut,
        fin,
        centre,
        direct,
    } = axe
    else {
        return None;
    };
    let [a, b, o] = [debut, fin, centre].map(DVec2::from_array);
    let z = p.trajectoire_justification(id)?.1;
    let sens = if direct { 1.0 } else { -1.0 };
    let type_mur = |id: &str| mur_et_type(p, id).ok().map(|(_, t)| t.id.as_str());
    let type_arc = p.assemblage(id).map(|a| a.type_mur.as_str()).or_else(|| {
        p.murs
            .iter()
            .find(|m| m.id == id && m.assemblage.is_none())
            .map(|m| m.type_mur.as_str())
    })?;
    let chercher =
        |bout: DVec2, cote: usize| {
            let mut vus = HashSet::new();
            let radial = (bout - o).normalize();
            let mut candidats =
                p.murs.iter().filter_map(|m| {
                    let Axe::Droit { debut, fin } = m.axe else {
                        return None;
                    };
                    let [a, b] = [debut, fin].map(DVec2::from_array);
                    // Les extrémités des couches sont dans le même plan de coupe que l'axe du mur.
                    let pres = |p: DVec2| {
                        let d = p - bout;
                        d.length() <= epaisseur / 2.0 + 0.004 && d.perp_dot(radial).abs() <= 0.004
                    };
                    if !pres(a) && !pres(b) {
                        return None;
                    }
                    let autre = m.assemblage.as_deref().unwrap_or(&m.id);
                    if autre == id
                        || !vus.insert(autre)
                        || type_mur(autre) != Some(type_arc)
                        || (p.altitude_ajustable(autre)? - z).abs() >= 0.001
                    {
                        return None;
                    }
                    let (Axe::Droit { debut, fin }, _, _) = hote(p, autre).ok()? else {
                        return None;
                    };
                    let [a, b] = [debut, fin].map(DVec2::from_array);
                    let cote_fin = b.distance(bout) <= 0.004;
                    let [fixe, contact] = if cote_fin { [a, b] } else { [b, a] };
                    let direction = if cote == 0 {
                        contact - fixe
                    } else {
                        fixe - contact
                    };
                    (contact.distance(bout) <= 0.004 && tangent(direction, bout - o, sens))
                        .then_some((autre, cote_fin, [fixe, contact]))
                });
            let appui = candidats.next()?;
            candidats.next().is_none().then_some(appui)
        };
    let (a_id, a_fin, a_points) = chercher(a, 0)?;
    let (b_id, b_fin, b_points) = chercher(b, 1)?;
    Some((
        [a_id.into(), b_id.into()],
        [a_fin, b_fin],
        Coin::nouveau(a_points, b_points).ok()?,
    ))
}

pub(super) fn redimensionner(p: &mut Projet, id: &str, rayon: f64) -> Result<Vec<String>, String> {
    let (murs, fins, _) = appuis(p, id).ok_or("Deux murs tangents au congé sont requis.")?;
    executer(p, murs, fins, rayon, Some(id))
}

pub(super) fn executer(
    p: &mut Projet,
    murs: [String; 2],
    fins: [bool; 2],
    rayon: f64,
    existant: Option<&str>,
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
    let noyau::conge::Conge {
        debut,
        fin,
        centre,
        balayage,
    } = Coin::nouveau(extremites[0], extremites[1])?.arc(rayon)?;
    let [debut, fin, centre] = [debut, fin, centre].map(|p| p.to_array());
    let direct = balayage > 0.0;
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
    if let Some(id) = existant {
        let dependances = p.dependances(&[id.into()])?;
        if p.ouvertures.iter().any(|o| dependances.contains(&o.id))
            || p.modenatures.iter().any(|m| dependances.contains(&m.id))
            || p.garde_corps.iter().any(|g| dependances.contains(&g.id))
        {
            return Err("Le congé héberge un élément : son rayon ne peut pas être modifié.".into());
        }
        let ancien = hote(p, id)?.0;
        if let (
            Axe::Arc {
                direct: ancien_sens,
                ..
            },
            Axe::Arc {
                debut,
                fin,
                centre,
                direct,
            },
        ) = (ancien, nouveau.axe)
            && ancien_sens != direct
        {
            nouveau.axe = Axe::Arc {
                debut: fin,
                fin: debut,
                centre,
                direct: !direct,
            };
        }
        let reference = p.implantations.get(id).copied().unwrap_or(Reference::Axe);
        let decalage = p
            .type_mur(&nouveau.type_mur)
            .ok_or("Type du mur absent.")?
            .decalage_reference(reference);
        let axe = decaler_axe(&nouveau.axe, decalage);
        let longueur = axe.longueur();
        let points = [0.0, longueur * 0.5, longueur].map(|s| repere(&axe, s).0.to_array());
        p.modifier_trajectoire_courbe(id, points)?;
        return Ok(murs.into_iter().chain([id.into()]).collect());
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
        assert!(appuis(&q, &ids[2]).is_some());
        assert!(
            q.executer(Commande::RayonCongeMur {
                id: ids[2].clone(),
                rayon: 900.
            })
            .is_ok()
        );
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

    #[test]
    fn redimensionner_deplace_le_centre_et_conserve_la_tangence() {
        let mut p = Projet::nouveau("Congé");
        let param = ParametresMur::default();
        let murs = [
            p.ajouter_mur([0., 0.], [4000., 0.], &param).unwrap(),
            p.ajouter_mur([4000., 0.], [4000., 3000.], &param).unwrap(),
        ];
        let (p, ids) = raccord(&p, &murs, 500.).unwrap();
        let id = ids[2].clone();
        let (q, _) = p
            .executer(Commande::RayonCongeMur {
                id: id.clone(),
                rayon: 800.,
            })
            .unwrap();
        assert_eq!(p.murs.len(), q.murs.len());
        assert_eq!(
            hote(&q, &id).unwrap().0,
            Axe::Arc {
                debut: [3200., 0.],
                fin: [4000., 800.],
                centre: [3200., 800.],
                direct: true,
            }
        );
        assert_eq!(
            hote(&q, &murs[0]).unwrap().0,
            Axe::Droit {
                debut: [0., 0.],
                fin: [3200., 0.]
            }
        );
        assert_eq!(
            hote(&q, &murs[1]).unwrap().0,
            Axe::Droit {
                debut: [4000., 800.],
                fin: [4000., 3000.]
            }
        );
        let (r, _) = q
            .executer(Commande::RayonCongeMur {
                id: id.clone(),
                rayon: 500.,
            })
            .unwrap();
        assert_eq!(hote(&r, &id).unwrap().0, hote(&p, &id).unwrap().0);
    }
}
