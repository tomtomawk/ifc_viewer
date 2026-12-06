//! Géométrie native en millimètres, commune au rendu, aux quantités et aux exports.
use crate::*;
use glam::{DVec2, DVec3};
pub type Tri = [DVec3; 3];

/// Prisme rectangulaire vertical ou horizontal, dans le repère du projet.
pub fn barre(p: &Projet, b: &Barre) -> Result<Vec<Tri>, String> {
    if b.genre == GenreBarre::Poutre {
        return crate::elements::poutre::solide(p, b);
    }
    let z = p
        .niveau(&b.niveau)
        .ok_or("Niveau de la structure absent.")?
        .altitude;
    if b.debut.iter().chain(&b.fin).chain([&b.rotation]).any(|v| !v.is_finite()) {
        return Err("Dimensions de structure non valides.".into());
    }
    // poteau : vertical, section du type tournée de `rotation`
    let a = DVec2::new(b.debut[0], b.debut[1]);
    let f = DVec2::new(b.fin[0], b.fin[1]);
    if a.distance(f) > 1e-6 || b.fin[2] <= b.debut[2] {
        return Err("Le poteau doit être vertical et avoir une hauteur positive.".into());
    }
    let r = b.rotation.to_radians();
    let (u, v) = (DVec2::new(r.cos(), r.sin()), DVec2::new(-r.sin(), r.cos()));
    let (_, _, section) = crate::elements::poutre::section(p, b)?;
    let contour: Vec<[f64; 2]> = section.iter().map(|q| (a + u * q[0] + v * q[1]).to_array()).collect();
    Ok(prisme(&contour, z + b.debut[2], z + b.fin[2]))
}

pub fn maillage(m: &Maillage) -> Result<Vec<Tri>, String> {
    if m.sommets.iter().flatten().any(|v| !v.is_finite()) {
        return Err("Maillage : coordonnées non finies.".into());
    }
    m.triangles
        .iter()
        .map(|t| {
            let mut pts = [DVec3::ZERO; 3];
            for k in 0..3 {
                pts[k] = DVec3::from_array(
                    *m.sommets
                        .get(t[k] as usize)
                        .ok_or("Maillage : indice de sommet hors limites.")?,
                );
            }
            Ok(pts)
        })
        .collect()
}

pub fn prisme(contour: &[[f64; 2]], bas: f64, haut: f64) -> Vec<Tri> {
    if haut <= bas || contour.len() < 3 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let coords: Vec<f64> = contour.iter().flatten().copied().collect();
    let Some(indices) = noyau::geometrie::earcut(&coords, &[], 2) else {
        return out;
    };
    let p = |i: usize, z: f64| DVec3::new(contour[i][0], contour[i][1], z);
    let area: f64 = (0..contour.len())
        .map(|i| {
            let a = contour[i];
            let b = contour[(i + 1) % contour.len()];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    for t in indices.as_chunks::<3>().0 {
        let mut top = [p(t[0], haut), p(t[1], haut), p(t[2], haut)];
        if (top[1] - top[0]).cross(top[2] - top[0]).z < 0.0 {
            top.swap(1, 2);
        }
        out.push(top);
        out.push([top[2].with_z(bas), top[1].with_z(bas), top[0].with_z(bas)]);
    }
    for i in 0..contour.len() {
        let j = (i + 1) % contour.len();
        let mut ts = [
            [p(i, bas), p(j, bas), p(j, haut)],
            [p(i, bas), p(j, haut), p(i, haut)],
        ];
        if area < 0.0 {
            for t in &mut ts {
                t.swap(1, 2);
            }
        }
        out.extend(ts);
    }
    out
}

/// Position et tangente à une abscisse curviligne (mm).
pub fn repere(axe: &Axe, s: f64) -> (DVec2, DVec2) {
    match *axe {
        Axe::Droit { debut, fin } => {
            let a = DVec2::from_array(debut);
            let u = (DVec2::from_array(fin) - a).normalize_or_zero();
            (a + u * s, u)
        }
        Axe::Arc { debut, fin, centre, direct } => {
            let (r, a, b) = Axe::parametres_arc(debut, fin, centre, direct);
            let angle = a + b.signum() * s / r;
            let radial = DVec2::new(angle.cos(), angle.sin());
            (
                DVec2::from_array(centre) + radial * r,
                radial.perp() * b.signum(),
            )
        }
    }
}

/// Contour d'une portion de mur, avec une flèche maximale de 0,5 mm pour les arcs.
pub fn bande(axe: &Axe, debut: f64, fin: f64, epaisseur: f64) -> Result<Vec<[f64; 2]>, String> {
    if ![debut, fin, epaisseur, axe.longueur()]
        .iter()
        .all(|x| x.is_finite())
        || fin <= debut
        || epaisseur <= 0.0
    {
        return Err("Dimensions de mur non valides.".into());
    }
    let n = match axe {
        Axe::Droit { debut, fin } => {
            if debut.iter().chain(fin).any(|v| !v.is_finite()) {
                return Err("Axe non fini.".into());
            }
            1
        }
        Axe::Arc {
            debut: a,
            fin: b,
            centre,
            direct,
        } => {
            if a.iter().chain(b).chain(centre).any(|v| !v.is_finite()) {
                return Err("Arc non fini.".into());
            }
            let (r, _, _) = Axe::parametres_arc(*a, *b, *centre, *direct);
            let rb = (DVec2::from_array(*b) - DVec2::from_array(*centre)).length();
            if r <= epaisseur / 2.0 || (r - rb).abs() > 1.0 {
                return Err("Rayon du mur courbe non valide.".into());
            }
            let angle = (2.0 * (1.0 - 0.5 / (r + epaisseur / 2.0)).clamp(-1.0, 1.0).acos())
                .min(5.0_f64.to_radians())
                .max(1e-5);
            (((fin - debut) / r / angle).ceil() as usize).clamp(1, 4096)
        }
    };
    let mut c = Vec::with_capacity((n + 1) * 2);
    for k in 0..=n {
        let (p, u) = repere(axe, debut + (fin - debut) * k as f64 / n as f64);
        c.push((p - u.perp() * epaisseur / 2.0).to_array());
    }
    for k in (0..=n).rev() {
        let (p, u) = repere(axe, debut + (fin - debut) * k as f64 / n as f64);
        c.push((p + u.perp() * epaisseur / 2.0).to_array());
    }
    Ok(c)
}

/// Hôte d'une ouverture pour la découpe et la famille : murs parallèles jointifs
/// compris (voir `retours::hote_elargi`).
pub fn hote_ouverture(p: &Projet, o: &Ouverture) -> Result<(Axe, f64, String), String> {
    let h = crate::murs::retours::hote_elargi(p, o)?;
    Ok((h.axe, h.epaisseur, h.niveau))
}

/// Axe et épaisseur totale d'un hôte, indépendamment des décalages de ses couches.
pub fn hote(p: &Projet, id: &str) -> Result<(Axe, f64, String), String> {
    if let Some(a) = p.assemblage(id) {
        let m = p
            .couches_assemblage(id)
            .first()
            .copied()
            .ok_or("Assemblage vide.")?;
        let t = p.type_mur(&a.type_mur).ok_or("Type d'assemblage absent.")?;
        let d = t.decalages_couches().first().copied().unwrap_or(0.0);
        Ok((
            assemblage::decaler_axe(&m.axe, -d),
            t.epaisseur(),
            m.niveau.clone(),
        ))
    } else {
        let m = p
            .murs
            .iter()
            .find(|m| m.id == id)
            .ok_or("Hôte de l'ouverture introuvable.")?;
        Ok((
            m.axe,
            p.type_mur(&m.type_mur)
                .ok_or("Type de mur absent.")?
                .epaisseur(),
            m.niveau.clone(),
        ))
    }
}

fn mur_brut(
    p: &Projet,
    m: &Mur,
    jonctions: &crate::murs::jonctions::Coupes,
    percements: Option<&crate::murs::retours::Percements>,
) -> Result<Vec<Tri>, String> {
    // calcul groupé : opérations reprises de la mémoire quand leurs opérandes n'ont pas changé
    let booleen = if percements.is_some() { noyau::csg_memoire::boolean_memoire } else { noyau::csg::boolean };
    let e = p
        .type_mur(&m.type_mur)
        .ok_or("Type de mur introuvable.")?
        .epaisseur();
    let (bas, haut) = p.bas_haut(m).ok_or("Contrainte de hauteur non valide.")?;
    if ![bas, haut, e].iter().all(|v| v.is_finite()) || haut <= bas || m.axe.longueur() < 1.0 {
        return Err("Dimensions du mur non valides.".into());
    }
    let mut tris = crate::elements::modenature::creuser(p, m, super::attache_toiture::volume_mur(p, m, jonctions, (bas, haut), e, booleen)?, booleen)?;
    // ouvertures qui percent le mur, avec leur hôte élargi s'il est déjà calculé
    type Hote = Result<crate::murs::retours::HoteElargi, String>;
    type Resolue = Option<std::sync::Arc<FamilleResolue>>;
    let ouvertures: Vec<(&Ouverture, Option<&Hote>, Resolue)> = match percements {
        Some(x) => x.par_mur.get(&m.id).into_iter().flatten().map(|&k| (&p.ouvertures[k], Some(&x.hotes[k]), x.familles[k].clone())).collect(),
        None => p.ouvertures.iter().filter(|o| crate::murs::retours::perce(p, o, m)).map(|o| (o, None, None)).collect(),
    };
    // cas courant : aucune ouverture n'a de retour à recoller, les vides se coupent par lots
    if let Some(percee) = percer_par_lots(p, &m.id, &ouvertures, &tris, booleen)? {
        return Ok(percee);
    }
    for (o, hote, resolue) in ouvertures {
        let (axe, ep, niveau) = match hote {
            Some(Ok(h)) => (h.axe, h.epaisseur, h.niveau.clone()),
            Some(Err(e)) => return Err(e.clone()),
            None => hote_ouverture(p, o)?,
        };
        let z = p
            .niveau(&niveau)
            .ok_or("Niveau de l'ouverture introuvable.")?
            .altitude
            + o.allege;
        if ![o.abscisse, o.largeur, o.hauteur, z]
            .iter()
            .all(|v| v.is_finite())
            || o.largeur <= 0.0
            || o.hauteur <= 0.0
        {
            return Err("Dimensions d'ouverture non valides.".into());
        }
        // retours aux insertions : place laissée aux couches qui se retournent, puis
        // retour de cette couche
        let retours = crate::murs::retours::retours_avec(p, o, &m.id, hote, resolue.as_deref().map(|r| &r.resolution))?;
        for r in &retours.retirer {
            if tris.is_empty() { break; }
            tris = booleen(&tris, r, noyau::csg::Op::Difference, 1e-5)
                .ok_or("Calcul du retour trop complexe ; projet conservé.")?;
        }
        // famille modélisée : ses vides percent le mur
        if let Some(vides) = vides_places(p, o, &axe, &niveau, resolue.as_deref())? {
            for vide in vides {
                if tris.is_empty() {
                    break;
                }
                tris = booleen(&tris, &vide, noyau::csg::Op::Difference, 1e-5)
                    .ok_or("Calcul du percement trop complexe ; projet conservé.")?;
            }
            for a in &retours.ajouter {
                tris = booleen(&tris, a, noyau::csg::Op::Union, 1e-5)
                    .ok_or("Calcul du retour trop complexe ; projet conservé.")?;
            }
            continue;
        }
        // Marge transversale pour couper même les faces coplanaires d'une couche.
        let vide = prisme(
            &bande(
                &axe,
                o.abscisse - o.largeur / 2.0,
                o.abscisse + o.largeur / 2.0,
                ep + 2.0,
            )?,
            z,
            z + o.hauteur,
        );
        if tris.is_empty() {
            break;
        }
        tris = booleen(&tris, &vide, noyau::csg::Op::Difference, 1e-5)
            .ok_or("Calcul du percement trop complexe ; projet conservé.")?;
    }
    Ok(tris)
}

type Booleen = fn(&[Tri], &[Tri], noyau::csg::Op, f64) -> Option<Vec<Tri>>;

/// Boîte englobante d'un solide.
fn boite_solide(t: &[Tri]) -> (DVec3, DVec3) {
    t.iter().flatten().fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(a, b), q| (a.min(*q), b.max(*q)))
}

/// Percement d'un mur par lots : les solides à retirer de toutes ses ouvertures (vides
/// de la famille ou baie rectangulaire, place laissée aux retours des autres couches)
/// sont répartis en lots de solides deux à deux disjoints, et chaque lot se retire du mur
/// en une seule différence au lieu d'une par solide (chaque différence reprend tout le
/// maillage du mur, qui grossit à chaque ouverture) ; les retours de la couche se
/// recollent de même par lots d'unions. Les différences commutent ; les unions viennent
/// après toutes les différences, ce qui rend le même mur que le calcul séquentiel quand
/// les ouvertures à retours ont des emprises (vides et retours compris) deux à deux
/// disjointes. None (calcul séquentiel) : une seule ouverture, emprises à retours qui se
/// recouvrent, ou données à refuser.
fn percer_par_lots(p: &Projet, mur: &str, ouvertures: &[OuvertureHote], tris: &[Tri], booleen: Booleen) -> Result<Option<Vec<Tri>>, String> {
    if ouvertures.len() < 2 || tris.is_empty() {
        return Ok(None);
    }
    let mut retirer: Vec<Solide> = Vec::new();
    let mut ajouter: Vec<Solide> = Vec::new();
    // emprise de chaque ouverture (tous ses solides), pour le contrôle des recouvrements
    let mut emprises: Vec<(DVec3, DVec3)> = Vec::new();
    let mut avec_retours = false;
    for (o, hote, resolue) in ouvertures {
        // hôte déjà calculé (calcul groupé), sinon calculé ici : même résultat dans les deux cas
        let (axe, ep, niveau) = match hote {
            Some(Ok(h)) => (h.axe, h.epaisseur, h.niveau.clone()),
            Some(Err(_)) => return Ok(None),
            None => match hote_ouverture(p, o) { Ok(x) => x, Err(_) => return Ok(None) },
        };
        let Some(z) = p.niveau(&niveau).map(|n| n.altitude + o.allege) else { return Ok(None) };
        if ![o.abscisse, o.largeur, o.hauteur, z].iter().all(|v| v.is_finite()) || o.largeur <= 0.0 || o.hauteur <= 0.0 {
            return Ok(None);
        }
        let retours = crate::murs::retours::retours_avec(p, o, mur, *hote, resolue.as_deref().map(|r| &r.resolution))?;
        avec_retours |= !retours.retirer.is_empty() || !retours.ajouter.is_empty();
        let vides = match vides_places(p, o, &axe, &niveau, resolue.as_deref())? {
            Some(v) => v,
            // marge transversale pour couper même les faces coplanaires d'une couche
            None => vec![prisme(&bande(&axe, o.abscisse - o.largeur / 2.0, o.abscisse + o.largeur / 2.0, ep + 2.0)?, z, z + o.hauteur)],
        };
        let mut emprise = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
        let mut noter = |v: Vec<Tri>, liste: &mut Vec<Solide>| {
            let b = boite_solide(&v);
            emprise = (emprise.0.min(b.0), emprise.1.max(b.1));
            liste.push((v, b));
        };
        for v in retours.retirer.into_iter().chain(vides) { noter(v, &mut retirer); }
        for v in retours.ajouter { noter(v, &mut ajouter); }
        emprises.push(emprise);
    }
    // retours : les emprises doivent être disjointes pour que l'ordre des opérations n'importe pas
    if avec_retours {
        for (k, (a, b)) in emprises.iter().enumerate() {
            if emprises[..k].iter().any(|(c, d)| !disjointes((*a, *b), (*c, *d))) {
                return Ok(None);
            }
        }
    }
    let mut percee = tris.to_vec();
    for (lot, op, message) in en_lots(retirer).into_iter().map(|l| (l, noyau::csg::Op::Difference, "Calcul du percement trop complexe ; projet conservé."))
        .chain(en_lots(ajouter).into_iter().map(|l| (l, noyau::csg::Op::Union, "Calcul du retour trop complexe ; projet conservé.")))
    {
        if percee.is_empty() { break; }
        percee = booleen(&percee, &lot, op, 1e-5).ok_or(message)?;
    }
    Ok(Some(percee))
}

type HoteOuv = Result<crate::murs::retours::HoteElargi, String>;
/// Ouverture d'un mur : son hôte élargi et sa famille résolue, s'ils sont déjà calculés.
type OuvertureHote<'a> = (&'a Ouverture, Option<&'a HoteOuv>, Option<std::sync::Arc<FamilleResolue>>);
/// Lot de solides disjoints : triangles réunis et boîtes de chaque solide.
type LotSolides = (Vec<Tri>, Vec<(DVec3, DVec3)>);
/// Solide et sa boîte englobante.
type Solide = (Vec<Tri>, (DVec3, DVec3));

/// Vrai si deux boîtes, élargies de 1 mm, ne se recouvrent pas.
fn disjointes((a, b): (DVec3, DVec3), (c, d): (DVec3, DVec3)) -> bool {
    (a - 1.0).cmpgt(d).any() || (c - 1.0).cmpgt(b).any()
}

/// Répartit des solides en lots de solides deux à deux disjoints (boîtes élargies de
/// 1 mm), triangles réunis par lot, dans l'ordre d'apparition.
fn en_lots(solides: Vec<Solide>) -> Vec<Vec<Tri>> {
    let mut lots: Vec<LotSolides> = Vec::new();
    for (v, boite) in solides {
        match lots.iter_mut().find(|(_, boites)| boites.iter().all(|b| disjointes(boite, *b))) {
            Some((t, boites)) => { t.extend(v); boites.push(boite); }
            None => lots.push((v, vec![boite])),
        }
    }
    lots.into_iter().map(|(t, _)| t).collect()
}

/// Jonctions volumétriques : aux croisements et aux raccords courbes, la couche
/// prioritaire conserve son volume ; l'autre s'arrête sur ses faces. L'ordre est stable.
pub fn mur(
    p: &Projet,
    m: &Mur,
    jonctions: &crate::murs::jonctions::Coupes,
) -> Result<Vec<Tri>, String> {
    mur_avec(p, usize::MAX, m, &|_, autre| mur_brut(p, autre, jonctions, None).map(std::borrow::Cow::Owned), &|_, autre| std::borrow::Cow::Owned(Voisin::calculer(p, autre)), false)
}

/// Ce que la jonction d'un mur lit de chacun des autres : priorité, type et hauteurs
/// connus ou non, emprise en plan élargie de 1 mm.
#[derive(Clone)]
struct Voisin {
    priorite: (i32, String),
    epaisseur: bool,
    hauteurs: Option<(f64, f64)>,
    emprise: Result<(DVec2, DVec2), String>,
}

impl Voisin {
    fn priorite(p: &Projet, m: &Mur) -> (i32, String) {
        let defaut = p
            .type_mur(&m.type_mur)
            .and_then(|t| t.couches.first())
            .map_or(0, |c| match c.fonction {
                FonctionCouche::Structure => 30,
                FonctionCouche::Isolation => 20,
                FonctionCouche::Finition => 10,
                FonctionCouche::Autre | FonctionCouche::LameAir | FonctionCouche::Membrane => 0,
            });
        (
            p.priorites_jonction.get(&m.id).copied().unwrap_or(defaut),
            m.id.clone(),
        )
    }

    fn calculer(p: &Projet, m: &Mur) -> Self {
        let ep = p.type_mur(&m.type_mur).map(|t| t.epaisseur());
        let emprise = match ep {
            Some(ep) => bande(&m.axe, 0.0, m.axe.longueur(), ep + 2.0).map(|points| {
                points.iter().map(|p| DVec2::from_array(*p)).fold(
                    (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)),
                    |(a, b), v| (a.min(v), b.max(v)),
                )
            }),
            None => Err("Type absent".into()),
        };
        Self { priorite: Self::priorite(p, m), epaisseur: ep.is_some(), hauteurs: p.bas_haut(m), emprise }
    }
}

/// Solides de tous les murs du projet, dans l'ordre de `p.murs`, identiques à `mur` appelé
/// mur par mur : chaque volume brut est calculé une seule fois (en parallèle) puis
/// réutilisé par les jonctions de ses voisins, et les murs sont découpés en parallèle.
/// Les ouvertures et les voisins de chaque mur viennent de tables calculées une fois ;
/// les découpes dont les opérandes n'ont pas changé depuis le calcul précédent sont
/// reprises de la mémoire (`csg_memoire`) : seuls les murs réellement touchés par une
/// modification sont recalculés.
pub fn murs(p: &Projet, jonctions: &crate::murs::jonctions::Coupes) -> Vec<Result<Vec<Tri>, String>> {
    use rayon::prelude::*;
    let mut t = web_time::Instant::now();
    let percements = crate::murs::retours::Percements::calculer(p);
    noyau::chrono::chrono("murs : table des ouvertures", &mut t);
    let voisins: Vec<Voisin> = p.murs.par_iter().map(|m| Voisin::calculer(p, m)).collect();
    noyau::chrono::chrono("murs : table des voisins", &mut t);
    let bruts: Vec<Result<Vec<Tri>, String>> = p.murs.par_iter().map(|m| mur_brut(p, m, jonctions, Some(&percements))).collect();
    noyau::chrono::chrono("murs : volumes percés", &mut t);
    // rangs dans `p.murs` : aucune recherche par identifiant dans la boucle des voisins
    let brut = |i: usize, _: &Mur| -> Result<std::borrow::Cow<'_, [Tri]>, String> {
        match &bruts[i] {
            Ok(t) => Ok(std::borrow::Cow::Borrowed(t.as_slice())),
            Err(e) => Err(e.clone()),
        }
    };
    let voisin = |i: usize, _: &Mur| -> std::borrow::Cow<'_, Voisin> { std::borrow::Cow::Borrowed(&voisins[i]) };
    let solides = p.murs.par_iter().enumerate().map(|(i, m)| mur_avec(p, i, m, &brut, &voisin, true)).collect();
    noyau::chrono::chrono("murs : jonctions entre couches", &mut t);
    noyau::csg_memoire::fin_de_calcul();
    solides
}

/// Solide brut d'un mur (rang dans le projet, mur), calculé ou repris.
type SolideBrut<'a, 'f> = dyn Fn(usize, &Mur) -> Result<std::borrow::Cow<'a, [Tri]>, String> + Sync + 'f;

fn mur_avec<'a>(
    p: &Projet,
    rang: usize,
    m: &Mur,
    brut: &SolideBrut<'a, '_>,
    voisin: &(dyn Fn(usize, &Mur) -> std::borrow::Cow<'a, Voisin> + Sync),
    memoire: bool,
) -> Result<Vec<Tri>, String> {
    let booleen = if memoire { noyau::csg_memoire::boolean_memoire } else { noyau::csg::boolean };
    let mut tris = brut(rang, m)?.into_owned();
    let bbox = |tris: &[Tri]| {
        tris.iter().flatten().fold(
            (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY)),
            |(a, b), v| (a.min(*v), b.max(*v)),
        )
    };
    let (mn, mx) = bbox(&tris);
    let cle = Voisin::priorite(p, m);
    let sans_toiture = p.attaches_toitures.is_empty();
    for (i, autre) in p.murs.iter().enumerate() {
        if autre.id == m.id {
            continue;
        }
        let v = voisin(i, autre);
        if v.priorite <= cle || (m.assemblage.is_some() && m.assemblage == autre.assemblage) {
            continue;
        }
        if !v.epaisseur {
            return Err("Type absent".into());
        }
        let (z0, z1) = v.hauteurs.ok_or("Niveau absent")?;
        // Élargir le filtre vertical si le haut est piloté par une toiture.
        if sans_toiture && (z0 >= mx.z - 1e-5 || z1 <= mn.z + 1e-5) {
            continue;
        }
        let (lo, hi) = v.emprise.clone()?;
        if lo.x >= mx.x || hi.x <= mn.x || lo.y >= mx.y || hi.y <= mn.y {
            continue;
        }
        let coupe = brut(i, autre)?;
        let (a, b) = bbox(&coupe);
        if a.cmpge(mx - DVec3::splat(1e-5)).any() || b.cmple(mn + DVec3::splat(1e-5)).any() {
            continue;
        }
        tris = booleen(&tris, &coupe, noyau::csg::Op::Difference, 1e-5)
            .ok_or("Jonction trop complexe ; projet conservé.")?;
        if tris.is_empty() {
            break;
        }
    }
    Ok(tris)
}

pub fn ouverture(p: &Projet, o: &Ouverture) -> Result<Vec<Tri>, String> {
    Ok(ouverture_parts(p, o)?.into_iter().flat_map(|(_, _, _, t)| t).collect())
}

/// Famille modélisée du type de l'ouverture (absente : ouverture importée représentée
/// par son maillage).
fn famille_modelee<'a>(p: &'a Projet, o: &Ouverture) -> Option<&'a crate::famille::modelee::FamilleModelee> {
    let t = o.type_ouverture.as_ref().and_then(|t| p.types_ouvertures.iter().find(|x| &x.id == t))?;
    o.representation.is_none().then_some(&t.modele)
}

/// Solides résolus d'une famille modélisée placée, dans le projet : valeurs
/// d'occurrence de l'ouverture et paramètres partagés du projet appliqués.
fn solides_famille(p: &Projet, o: &Ouverture, f: &crate::famille::modelee::FamilleModelee) -> Result<Vec<crate::famille::modelee::SolideFamille>, String> {
    let (axe, e, niveau) = hote_ouverture(p, o)?;
    let resolue = resoudre_famille(p, o, f, e);
    placer_solides(p, o, &axe, &niveau, &resolue.solides)
}

/// Famille d'une ouverture résolue pour ses cotes et l'épaisseur de son hôte : valeurs
/// des paramètres et solides dans le repère de la famille (avant placement dans le mur).
pub struct FamilleResolue {
    pub resolution: crate::famille::modelee::Resolution,
    pub solides: Vec<crate::famille::modelee::SolideFamille>,
}

fn resoudre_famille(p: &Projet, o: &Ouverture, f: &crate::famille::modelee::FamilleModelee, e: f64) -> FamilleResolue {
    let resolution = f.resoudre_occurrence(o.largeur, o.hauteur, e, &p.surcharges(o), &o.materiaux);
    let solides = f.solides(&resolution);
    FamilleResolue { resolution, solides }
}

/// Solides résolus placés dans le mur : axe de l'hôte, niveau, abscisse, retournement.
fn placer_solides(p: &Projet, o: &Ouverture, axe: &Axe, niveau: &str, locaux: &[crate::famille::modelee::SolideFamille]) -> Result<Vec<crate::famille::modelee::SolideFamille>, String> {
    let z = p.niveau(niveau).ok_or("Niveau introuvable.")?.altitude + o.allege;
    let (c, u) = repere(axe, o.abscisse);
    let n = u.perp();
    let monde = |q: DVec3| placer(o, c, u, n, z, q);
    // un seul miroir retourne l'orientation des faces
    let impair = o.retournee != o.inversee;
    Ok(locaux
        .iter()
        .cloned()
        .map(|mut s| {
            s.tris = s.tris.into_iter().map(|t| { let m = t.map(monde); if impair { [m[0], m[2], m[1]] } else { m } }).collect();
            s
        })
        .collect())
}

/// Familles résolues de toutes les ouvertures (None : sans famille ou hôte en erreur),
/// dans l'ordre de `p.ouvertures`. Les ouvertures de même type, mêmes cotes, même
/// épaisseur d'hôte et mêmes valeurs partagent une seule résolution ; seul le
/// placement dans le mur est propre à chacune.
pub(crate) fn familles_resolues(p: &Projet, hotes: &[Result<crate::murs::retours::HoteElargi, String>]) -> Vec<Option<std::sync::Arc<FamilleResolue>>> {
    use rayon::prelude::*;
    use std::collections::HashMap;
    use std::sync::Arc;
    let cles: Vec<Option<String>> = p.ouvertures.iter().zip(hotes).map(|(o, h)| match (famille_modelee(p, o), h) {
        (Some(_), Ok(h)) => Some(format!("{:?}|{}|{}|{}|{:?}|{:?}", o.type_ouverture, o.largeur.to_bits(), o.hauteur.to_bits(), h.epaisseur.to_bits(), p.surcharges(o), o.materiaux)),
        _ => None,
    }).collect();
    let mut premiers: HashMap<&str, usize> = HashMap::new();
    for (k, c) in cles.iter().enumerate() {
        if let Some(c) = c { premiers.entry(c.as_str()).or_insert(k); }
    }
    let resolues: HashMap<&str, Arc<FamilleResolue>> = premiers.par_iter().filter_map(|(c, &k)| {
        let (o, h) = (&p.ouvertures[k], hotes[k].as_ref().ok()?);
        Some((*c, Arc::new(resoudre_famille(p, o, famille_modelee(p, o)?, h.epaisseur))))
    }).collect();
    cles.iter().map(|c| c.as_ref().and_then(|c| resolues.get(c.as_str()).cloned())).collect()
}

/// Vides placés de la famille d'une ouverture, depuis sa résolution déjà calculée si
/// elle l'est (None : percement rectangulaire).
fn vides_places(p: &Projet, o: &Ouverture, axe: &Axe, niveau: &str, resolue: Option<&FamilleResolue>) -> Result<Option<Vec<Vec<Tri>>>, String> {
    let Some(r) = resolue else { return vides_famille(p, o) };
    Ok(Some(placer_solides(p, o, axe, niveau, &r.solides)?.into_iter().filter(|s| s.vide && s.visible).map(|s| s.tris).collect()))
}

/// Vides de la famille modélisée de l'ouverture (None : percement rectangulaire).
pub(crate) fn vides_famille(p: &Projet, o: &Ouverture) -> Result<Option<Vec<Vec<Tri>>>, String> {
    let Some(f) = famille_modelee(p, o) else { return Ok(None) };
    Ok(Some(solides_famille(p, o, f)?.into_iter().filter(|s| s.vide && s.visible).map(|s| s.tris).collect()))
}

/// Point (h, v) d'une vue d'esquisse, mm.
type PointVue = (f64, f64);
/// Famille résolue d'une ouverture et placement d'un point de ses vues d'esquisse.
type VueOuverture<'a, F> = (&'a crate::famille::modelee::FamilleModelee, crate::famille::modelee::Resolution, F);

/// Famille, résolution et placement d'une ouverture dans le projet : point de la vue
/// d'esquisse `vue` (h, v) vers le projet (mm ; plan : à l'altitude du bas de la baie ;
/// élévation : dans le plan de l'axe du mur).
fn vue_ouverture<'a>(p: &'a Projet, o: &Ouverture) -> Option<VueOuverture<'a, impl Fn(crate::famille::modelee::VueEsquisse, PointVue) -> DVec3>> {
    let f = famille_modelee(p, o)?;
    let (axe, e, niveau) = hote_ouverture(p, o).ok()?;
    let z = p.niveau(&niveau)?.altitude + o.allege;
    let (c, u) = repere(&axe, o.abscisse);
    let n = u.perp();
    let r = f.resoudre_avec(o.largeur, o.hauteur, e, &p.surcharges(o));
    let (inversee, retournee) = (o.inversee, o.retournee);
    Some((f, r, move |vue: crate::famille::modelee::VueEsquisse, (h, v): (f64, f64)| {
        let q = vue.point(h, v, 0.0);
        let (x, y) = (if inversee { -q.x } else { q.x }, if retournee { -q.y } else { q.y });
        (c + u * x + n * y).extend(z + q.z)
    }))
}

/// Traits 2D de la famille de l'ouverture dans le projet (mm), typés (tirets à l'échelle `echelle`).
pub fn symboles_ouverture(p: &Projet, o: &Ouverture, vue: crate::famille::modelee::VueEsquisse, detail: crate::famille::modelee::NiveauDetail, echelle: f64) -> Vec<noyau::trace2d::Primitive> {
    let Some((f, r, placer)) = vue_ouverture(p, o) else { return Vec::new() }; let pt = |q: glam::DVec2| placer(vue, (q.x, q.y));
    f.traits_2d_affiches(&r, vue, detail).iter().flat_map(|forme| crate::documentation::primitives_dessin(p, forme, echelle, &pt)).collect()
}

/// Textes de la vue de famille, placés dans le repère du projet (mm).
pub fn textes_ouverture(p: &Projet, o: &Ouverture, vue: crate::famille::modelee::VueEsquisse, detail: crate::famille::modelee::NiveauDetail) -> Vec<(DVec3, String, f64)> {
    let Some((f, r, placer)) = vue_ouverture(p, o) else { return Vec::new() };
    f.textes_resolus(&r, vue, detail).into_iter().map(|(q, t, h)| (placer(vue, q), t, h)).collect()
}

/// Régions 2D remplies de la famille de l'ouverture dans le projet (mm).
pub fn regions_ouverture(p: &Projet, o: &Ouverture, vue: crate::famille::modelee::VueEsquisse, detail: crate::famille::modelee::NiveauDetail) -> Vec<(Vec<DVec3>, crate::documentation::RemplissageContour)> {
    let Some((f, r, placer)) = vue_ouverture(p, o) else { return Vec::new() };
    f.regions_resolues(&r, vue, detail).into_iter().map(|(l, m)| (l.into_iter().map(|q| placer(vue, q)).collect(), m)).collect()
}

/// Valeurs affichées des paramètres de la famille modélisée d'une ouverture (type,
/// occurrence, partagés) : longueurs en mm, oui/non, noms de matériaux.
pub fn parametres_ouverture(p: &Projet, o: &Ouverture) -> BTreeMap<String, String> {
    use crate::famille::modelee::GenreParametre;
    let Some(f) = famille_modelee(p, o) else { return BTreeMap::new() };
    let e = hote_ouverture(p, o).map_or(200.0, |h| h.1);
    let surcharges = p.surcharges(o);
    let r = f.resoudre_occurrence(o.largeur, o.hauteur, e, &surcharges, &o.materiaux);
    f.parametres
        .iter()
        .map(|x| {
            let v = match x.genre {
                GenreParametre::Materiau => r.materiaux.get(&x.nom).cloned().unwrap_or_default(),
                GenreParametre::OuiNon => r.valeurs.get(&x.nom).map_or(String::new(), |v| if v.abs() > 1e-9 { "oui".into() } else { "non".into() }),
                GenreParametre::Longueur => r.valeurs.get(&x.nom).map_or(String::new(), |v| format!("{v:.0}")),
                GenreParametre::Texte => x.formule.trim().to_string(),
            };
            (x.nom.clone(), v)
        })
        .collect()
}

/// Point de la famille placé dans le projet : retournement et inversion de
/// l'ouverture, puis repère de la baie (milieu `c`, direction `u`, extérieur `n`, bas
/// de baie `z`).
fn placer(o: &Ouverture, c: DVec2, u: DVec2, n: DVec2, z: f64, q: DVec3) -> DVec3 {
    let x = if o.inversee { -q.x } else { q.x };
    let y = if o.retournee { -q.y } else { q.y };
    (c + u * x + n * y).extend(z + q.z)
}

/// Part de menuiserie : rôle, matériau du projet (famille modélisée pilotée par un
/// paramètre matériau), masque de visibilité par niveau de détail et type de vue
/// (`VisibiliteElement::masque`) et triangles.
pub type PartMenuiserie = (crate::famille::Role, Option<String>, u8, Vec<Tri>);

/// Parts de la menuiserie, une par rôle, matériau et visibilité.
pub fn ouverture_parts(p: &Projet, o: &Ouverture) -> Result<Vec<PartMenuiserie>, String> {
    use crate::famille::Role;
    use crate::famille::modelee::PARTOUT;
    if let Some(f) = famille_modelee(p, o) {
        let mut parts: Vec<PartMenuiserie> = Vec::new();
        for s in solides_famille(p, o, f)?.into_iter().filter(|s| !s.vide && s.visible) {
            let (role, mat, masque, tris) = (s.materiau.role(), s.materiau_nom, s.visibilite.masque(), s.tris);
            match parts.iter_mut().find(|(r, m, k, _)| *r == role && *m == mat && *k == masque) {
                Some((_, _, _, t)) => t.extend(tris),
                None => parts.push((role, mat, masque, tris)),
            }
        }
        return Ok(parts);
    }
    // ouverture importée sans famille : sa représentation lue dans la source
    let m = o.representation.as_ref().ok_or_else(|| format!("{} : ouverture sans famille.", o.nom))?;
    Ok(vec![(Role::Dormant, None, PARTOUT, maillage(m)?)])
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    pub fn exemple() -> Projet {
        let mut p = Projet::nouveau("Essai");
        p.niveaux.push(Niveau {
            id: "n".into(),
            nom: "RDC".into(),
            altitude: 0.0,
            origine: None,
        });
        p.types_murs.push(TypeCompose { sorte: None,
            id: "t".into(),
            nom: "Mur".into(),
            couches: vec![Couche {
                epaisseur: 200.0,
                ..Default::default()
            }],
            categorie: None, couches_detaillees: true,
            origine: None,
        });
        p.murs.push(Mur {
            id: "m".into(),
            nom: "Mur".into(),
            type_mur: "t".into(),
            niveau: "n".into(),
            decalage_bas: 0.0,
            haut: Haut::Libre { hauteur: 3000.0 },
            axe: Axe::Droit {
                debut: [0.0, 0.0],
                fin: [4000.0, 0.0],
            },
            assemblage: None,
            phase: None,
            sous_projet: None,
            variante: None,
            origine: None,
        });
        p
    }
    fn baie(p: &mut Projet) {
        let type_ouverture = Some(p.type_ouverture_par_defaut(GenreOuverture::Libre, 900.0, 2100.0));
        p.ouvertures.push(Ouverture {
            id: "o".into(),
            nom: "Porte".into(),
            genre: GenreOuverture::Libre,
            mur: "m".into(),
            type_ouverture,
            abscisse: 2000.0,
            largeur: 900.0,
            hauteur: 2100.0,
            allege: 0.0,
            representation: None,
            valeurs: Default::default(),
            materiaux: Default::default(),
                    retournee: false,
                    inversee: false,
            origine: None,
        });
    }
    #[test]
    fn mur_perce_volume_et_traversee_assemblage() {
        let mut p = exemple();
        baie(&mut p);
        let v = geometrie::volume(&mur(&p, &p.murs[0], &jonctions::coupes(&p)).unwrap());
        assert!((v - 2_022_000_000.0).abs() < 1.0, "{v}");
        p.types_murs[0].couches = vec![
            Couche {
                epaisseur: 100.0,
                ..Default::default()
            },
            Couche {
                epaisseur: 100.0,
                ..Default::default()
            },
        ];
        p.eclater_mur("m").unwrap();
        p.verifier().unwrap();
        let v: f64 = p
            .murs
            .iter()
            .map(|m| geometrie::volume(&mur(&p, m, &jonctions::coupes(&p)).unwrap()))
            .sum();
        assert!((v - 2_022_000_000.0).abs() < 1.0, "{v}");
    }
    /// Percement par lots : volume exact d'un mur à ouvertures disjointes (libres) et à
    /// ouvertures qui se recouvrent (lots séparés), sans retour ni famille complexe.
    #[test]
    fn percement_par_lots_volume_exact() {
        let mut p = exemple();
        let ouvrir = |p: &mut Projet, id: &str, abscisse: f64| {
            let type_ouverture = Some(p.type_ouverture_par_defaut(GenreOuverture::Libre, 900.0, 2100.0));
            p.ouvertures.push(Ouverture { id: id.into(), nom: id.into(), genre: GenreOuverture::Libre, mur: "m".into(), type_ouverture, abscisse, largeur: 900.0, hauteur: 2100.0, allege: 0.0, representation: None, valeurs: Default::default(), materiaux: Default::default(), retournee: false, inversee: false, origine: None });
        };
        let volume = |p: &Projet| geometrie::volume(&mur(p, &p.murs[0], &jonctions::coupes(p)).unwrap());
        let plein = 4000.0 * 200.0 * 3000.0;
        // trois baies disjointes
        for (k, x) in [700.0, 2000.0, 3300.0].into_iter().enumerate() { ouvrir(&mut p, &format!("o{k}"), x); }
        assert!((volume(&p) - (plein - 3.0 * 900.0 * 2100.0 * 200.0)).abs() < 1.0, "{}", volume(&p));
        // une quatrième recouvre la deuxième : 1550..2450 et 1900..2800 → 1550..2800
        ouvrir(&mut p, "o3", 2350.0);
        let recouvrement = 900.0 * 2100.0 * 200.0 * 2.0 + (2800.0 - 1550.0) * 2100.0 * 200.0;
        assert!((volume(&p) - (plein - recouvrement)).abs() < 1.0, "{}", volume(&p));
        // le calcul groupé rend les mêmes triangles
        let j = jonctions::coupes(&p);
        assert!(murs(&p, &j)[0] == mur(&p, &p.murs[0], &j));
    }
    #[test]
    fn mur_courbe_deux_sens_et_grandes_coordonnees() {
        for direct in [true, false] {
            let mut p = exemple();
            p.murs[0].axe = Axe::Arc {
                debut: [1e8 + 4000.0, 2e8],
                fin: [1e8, 2e8 + if direct { 4000.0 } else { -4000.0 }],
                centre: [1e8, 2e8],
                direct,
            };
            let tris = mur(&p, &p.murs[0], &jonctions::coupes(&p)).unwrap();
            let v = geometrie::volume(&tris);
            let attendu = std::f64::consts::FRAC_PI_2 * 4000.0 * 200.0 * 3000.0;
            assert!((v / attendu - 1.0).abs() < 0.001, "{v} {attendu}");
        }
    }
}

impl Projet {
    /// Recale une menuiserie figée quand son hôte, son niveau ou son abscisse change.
    /// Une géométrie explicitement remplacée/transformée par la commande reste intacte.
    pub fn recaler_menuiseries(&mut self, avant: &Projet) -> Result<(), String> {
        for k in 0..self.ouvertures.len() {
            let o = &self.ouvertures[k];
            let Some(old) = avant.ouvertures.iter().find(|a| a.id == o.id) else {
                continue;
            };
            let (Some(m), Some(ancien)) = (&o.representation, &old.representation) else {
                continue;
            };
            if m.sommets != ancien.sommets || m.triangles != ancien.triangles {
                continue;
            }
            let (a, _, n) = hote(avant, &old.mur)?;
            let (b, _, nn) = hote(self, &o.mur)?;
            let (pa, ua) = repere(&a, old.abscisse);
            let (pb, ub) = repere(&b, o.abscisse);
            let za = avant.niveau(&n).ok_or("Niveau absent")?.altitude + old.allege;
            let zb = self.niveau(&nn).ok_or("Niveau absent")?.altitude + o.allege;
            if pa == pb && ua == ub && za == zb {
                continue;
            }
            let mut mesh = ancien.clone();
            for p in &mut mesh.sommets {
                let d = DVec2::new(p[0], p[1]) - pa;
                let q = pb + ub * d.dot(ua) + ub.perp() * d.dot(ua.perp());
                *p = [q.x, q.y, p[2] + zb - za];
            }
            self.ouvertures[k].representation = Some(mesh);
        }
        self.recaler_profils_murs(avant);
        Ok(())
    }
}

#[cfg(test)]
mod tests_jonctions {
    use super::*;
    /// Le calcul groupé (volumes bruts partagés, parallèle) rend exactement les solides du
    /// calcul mur par mur, erreurs comprises.
    #[test]
    fn calcul_groupe_identique_au_calcul_unitaire() {
        for f in [concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/ilot_demo/ilot_demo.bem"), concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/maison_native.bem")] {
            let p = Projet::lire_json(&std::fs::read_to_string(f).unwrap()).unwrap();
            let j = crate::murs::jonctions::coupes(&p);
            assert!(!p.murs.is_empty(), "{f}");
            for (m, g) in p.murs.iter().zip(murs(&p, &j)) {
                assert!(g == mur(&p, m, &j), "{f} : {}", m.id);
            }
        }
    }
    #[test]
    fn croisement_x_sans_double_volume_et_priorite() {
        let mut p = super::tests::exemple();
        let mut m = p.murs[0].clone();
        m.id = "traverse".into();
        m.axe = Axe::Droit {
            debut: [2000.0, -2000.0],
            fin: [2000.0, 2000.0],
        };
        p.murs.push(m);
        p.priorites_jonction.insert("m".into(), 100);
        let coupes = jonctions::coupes(&p);
        let v1 = geometrie::volume(&mur(&p, &p.murs[0], &coupes).unwrap());
        let v2 = geometrie::volume(&mur(&p, &p.murs[1], &coupes).unwrap());
        assert!((v1 - 2.4e9).abs() < 1.0);
        assert!((v1 + v2 - (4.8e9 - 0.12e9)).abs() < 1.0);
    }
    #[test]
    fn mur_attache_suit_la_toiture_et_se_detache() {
        let mut p = super::tests::exemple();
        let t = TypeCompose { sorte: None,
            id: "toit".into(),
            nom: "Toiture".into(),
            couches: vec![Couche {
                epaisseur: 200.0,
                ..Default::default()
            }],
            categorie: None, couches_detaillees: true,
            origine: None,
        };
        let prm = creation::ParametresDalle {
            sorte: SorteDalle::Toiture,
            type_dalle: t,
            pente: Some(35.0),
            niveau: Some("n".into()),
            decalage: 3000.0,
            phase: None,
            sous_projet: None,
            variante: None,
        };
        let id = p
            .ajouter_dalle(
                &[
                    [-500., -1500.],
                    [4500., -1500.],
                    [4500., 1500.],
                    [-500., 1500.],
                ],
                &prm,
            )
            .unwrap();
        p.attaches_toitures.insert("m".into(), [id].into());
        let coupes = jonctions::coupes(&p);
        let v = geometrie::volume(&mur(&p, &p.murs[0], &coupes).unwrap());
        assert!(v > 2.4e9);
        p.dalles[0].decalage += 1000.0;
        let nv = geometrie::volume(&mur(&p, &p.murs[0], &coupes).unwrap());
        assert!((nv - v - 800e6).abs() < 10.0, "{v} {nv}");
        p.attaches_toitures.clear();
        assert!((geometrie::volume(&mur(&p, &p.murs[0], &coupes).unwrap()) - 2.4e9).abs() < 1.0);
    }
}
