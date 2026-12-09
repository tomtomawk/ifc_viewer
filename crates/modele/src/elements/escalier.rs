//! Escaliers et garde-corps natifs.
//!
//! Un escalier suit sa ligne de foulée en plan (polyligne, du départ à l'arrivée) :
//! volées droites, palier carré (de la largeur de l'escalier) à chaque sommet
//! intermédiaire, d'où les formes droite, quart tournant ou demi-tournant. La hauteur à
//! franchir va de la base (niveau et décalage) au niveau supérieur, ou vaut la hauteur
//! libre. Le nombre de contremarches découle de la hauteur de marche visée ; un palier
//! compte comme une marche ; le giron partage la longueur des volées entre les marches
//! restantes (la dernière contremarche arrive au plancher haut). Paillasse en
//! béton sous les marches.
//!
//! Un garde-corps suit un tracé en plan : main courante, lisse basse, montants (aux
//! sommets et tous les 1,5 m au plus) et remplissage (barreaudage, panneau plein ou
//! vitré). Hébergé par un escalier, sa base suit la hauteur des marches.
use crate::*;
use glam::{DVec2, DVec3};
use super::escalier_usage::UsageEscalier;

pub type Tri = [DVec3; 3];

#[path = "escalier_sous_face.rs"]
mod sous_face;
use sous_face::Marche;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SousFace {
    #[default]
    Crantee,
    Lissee,
}

/// Nombre de marches, ligne de foulée, rives gauche et droite.
type FouleeEtRives = (usize, Vec<DVec2>, Vec<DVec2>, Vec<DVec2>);
/// Contour d'une marche, altitude, palier.
type MarcheCalculee = (Vec<DVec2>, f64, bool);

impl SousFace {
    pub const CHOIX: [Self; 2] = [Self::Crantee, Self::Lissee];

    pub fn nom(self) -> &'static str {
        match self {
            Self::Crantee => "Crantée",
            Self::Lissee => "Lissée",
        }
    }

    fn est_crantee(&self) -> bool { *self == Self::Crantee }
}


#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Escalier {
    pub id: String,
    pub nom: String,
    pub niveau: String,
    /// Niveau d'arrivée ; None : hauteur libre `hauteur`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub niveau_haut: Option<String>,
    #[serde(default)]
    pub decalage_bas: f64,
    /// Décalage de l'arrivée par rapport au niveau d'arrivée (mm).
    #[serde(default, skip_serializing_if = "est_nul")]
    pub decalage_haut: f64,
    /// Hauteur à franchir sans niveau d'arrivée (mm).
    pub hauteur: f64,
    /// Axe en plan (milieu de l'emmarchement, mm), du départ à l'arrivée ; la ligne de
    /// foulée s'en déduit selon l'usage (`ligne_de_foulee`).
    pub trace: Vec<[f64; 2]>,
    /// Emmarchement (mm).
    pub largeur: f64,
    /// Hauteur de marche visée (mm).
    pub hauteur_marche: f64,
    /// Épaisseur de la paillasse (mm).
    pub paillasse: f64,
    #[serde(default, skip_serializing_if = "SousFace::est_crantee")]
    pub sous_face: SousFace,
    /// Escalier balancé : marches tournantes à chaque sommet intermédiaire, balancées
    /// sur ce nombre de marches de part et d'autre du tournant ; None : paliers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub balance: Option<u8>,
    /// Usage : position de la ligne de foulée et limites contrôlées.
    #[serde(default, skip_serializing_if = "UsageEscalier::est_logement_prive")]
    pub usage: UsageEscalier,
}

/// Remplissage d'un garde-corps.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Remplissage {
    Barreaudage,
    Plein,
    Vitre,
}

impl Remplissage {
    pub const TOUS: [Remplissage; 3] = [Self::Barreaudage, Self::Plein, Self::Vitre];
    pub fn nom(self) -> &'static str {
        match self {
            Self::Barreaudage => "Barreaudage",
            Self::Plein => "Panneau plein",
            Self::Vitre => "Vitrage",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct GardeCorps {
    pub id: String,
    pub nom: String,
    pub niveau: String,
    /// Base au-dessus du niveau (mm), sans escalier hôte.
    #[serde(default)]
    pub decalage: f64,
    pub trace: Vec<[f64; 2]>,
    pub hauteur: f64,
    pub remplissage: Remplissage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_garde_corps: Option<String>,
    /// Hôte (escalier, terrain, dalle, mur) : la base le suit ; sur un escalier, le
    /// tracé aussi (`garde_corps_hote`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hote: Option<super::garde_corps_hote::HoteGardeCorps>,
}

/// Caractéristiques calculées d'un escalier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalculEscalier {
    /// Altitude du départ (mm).
    pub base: f64,
    pub hauteur: f64,
    pub contremarches: usize,
    /// Hauteur de marche réelle (mm).
    pub h: f64,
    pub giron: f64,
    /// Formule de Blondel : 2h + g (600 à 640 mm confortable).
    pub blondel: f64,
    pub paliers: usize,
    /// Longueur des volées (sans paliers), mesurée sur la ligne de foulée.
    pub volees: f64,
    /// Marches de la plus longue volée droite (0 : escalier balancé tournant).
    pub marches_volee_max: usize,
    pub usage: UsageEscalier,
}

fn pt(p: [f64; 2]) -> DVec2 {
    DVec2::from_array(p)
}

/// Hexaèdre (bas : 4 sommets, haut : 4 sommets, même ordre) en triangles orientés vers
/// l'extérieur.
pub fn hexaedre(mut c: [DVec3; 8]) -> Vec<Tri> {
    // bas dans le sens trigonométrique vu de dessus
    let aire: f64 = (0..4).map(|i| { let (a, b) = (c[i], c[(i + 1) % 4]); a.x * b.y - b.x * a.y }).sum();
    if aire < 0.0 {
        c.swap(1, 3);
        c.swap(5, 7);
    }
    let mut t = vec![[c[0], c[2], c[1]], [c[0], c[3], c[2]], [c[4], c[5], c[6]], [c[4], c[6], c[7]]];
    for i in 0..4 {
        let j = (i + 1) % 4;
        t.push([c[i], c[j], c[j + 4]]);
        t.push([c[i], c[j + 4], c[i + 4]]);
    }
    t
}

/// Barre de section `largeur` (horizontale, perpendiculaire) × `epaisseur` (verticale)
/// de `a` à `b` (axe au centre de la section) ; verticale si `a` et `b` sont superposés.
pub fn barre_3d(a: DVec3, b: DVec3, largeur: f64, epaisseur: f64) -> Vec<Tri> {
    let d = DVec2::new(b.x - a.x, b.y - a.y);
    if d.length() < 1e-6 {
        // montant vertical : section carrée en plan
        let (u, v) = (DVec2::X * largeur / 2.0, DVec2::Y * epaisseur / 2.0);
        let q = DVec2::new(a.x, a.y);
        let coins = [q - u - v, q + u - v, q + u + v, q - u + v];
        let (z0, z1) = (a.z.min(b.z), a.z.max(b.z));
        return hexaedre([coins[0].extend(z0), coins[1].extend(z0), coins[2].extend(z0), coins[3].extend(z0), coins[0].extend(z1), coins[1].extend(z1), coins[2].extend(z1), coins[3].extend(z1)]);
    }
    let n = d.normalize().perp() * largeur / 2.0;
    let e = epaisseur / 2.0;
    let p = |q: DVec3, s: f64, dz: f64| DVec3::new(q.x + n.x * s, q.y + n.y * s, q.z + dz);
    hexaedre([p(a, -1.0, -e), p(b, -1.0, -e), p(b, 1.0, -e), p(a, 1.0, -e), p(a, -1.0, e), p(b, -1.0, e), p(b, 1.0, e), p(a, 1.0, e)])
}

/// Marches et paliers, et profil de la ligne de foulée (point, altitude du nez de marche).
type MarchesEtProfil = (Vec<Marche>, Vec<(DVec2, f64)>);

impl Escalier {
    /// Hauteur à franchir et caractéristiques.
    pub fn calcul(&self, p: &Projet) -> Result<CalculEscalier, String> {
        let n0 = p.niveau(&self.niveau).ok_or("Niveau de l'escalier absent.")?;
        let base = n0.altitude + self.decalage_bas;
        let hauteur = match &self.niveau_haut {
            Some(id) => p.niveau(id).ok_or("Niveau d'arrivée de l'escalier absent.")?.altitude + self.decalage_haut - base,
            None => self.hauteur,
        };
        if !(hauteur > 0.0 && hauteur.is_finite()) {
            return Err("L'escalier doit monter : niveau d'arrivée au-dessus du départ.".into());
        }
        if self.trace.len() < 2 || !self.trace.iter().flatten().all(|x| x.is_finite()) {
            return Err("Ligne de foulée : au moins deux points.".into());
        }
        if !(self.largeur > 0.0 && self.hauteur_marche > 50.0 && self.paillasse > 0.0) {
            return Err("Largeur, hauteur de marche et paillasse doivent être positives.".into());
        }
        let contremarches = ((hauteur / self.hauteur_marche).round() as usize).max(2);
        let h = hauteur / contremarches as f64;
        if self.balance.is_some() {
            // marches tournantes : pas de palier, giron constant sur toute la foulée
            let volees = self.longueur_foulee();
            let giron = volees / (contremarches - 1) as f64;
            // tournant balancé : sans palier ; sans tournant : une volée droite
            let marches_volee_max = if self.trace.len() > 2 { 0 } else { contremarches - 1 };
            return Ok(CalculEscalier { base, hauteur, contremarches, h, giron, blondel: 2.0 * h + giron, paliers: 0, volees, marches_volee_max, usage: self.usage });
        }
        let paliers = self.trace.len() - 2;
        let volees = self.volees().iter().map(|(a, b)| a.distance(*b)).sum::<f64>();
        let marches = contremarches as i64 - 1 - paliers as i64;
        if marches < 1 {
            return Err("Trop de paliers pour la hauteur à franchir.".into());
        }
        if self.volees().iter().any(|(a, b)| a.distance(*b) < 1.0) {
            return Err("Volée trop courte : allonger la ligne de foulée ou réduire la largeur.".into());
        }
        let giron = volees / marches as f64;
        let marches_volee_max = self.volees().iter().map(|(a, b)| (a.distance(*b) / giron).round() as usize).max().unwrap_or(0);
        Ok(CalculEscalier { base, hauteur, contremarches, h, giron, blondel: 2.0 * h + giron, paliers, volees, marches_volee_max, usage: self.usage })
    }

    /// Volées en plan : segments de la ligne de foulée, raccourcis de la demi-largeur
    /// du palier à chaque sommet intermédiaire.
    pub fn volees(&self) -> Vec<(DVec2, DVec2)> {
        let n = self.trace.len();
        (0..n.saturating_sub(1))
            .map(|i| {
                let (a, b) = (pt(self.trace[i]), pt(self.trace[i + 1]));
                let d = (b - a).normalize_or_zero();
                let a = if i > 0 { a + d * self.largeur / 2.0 } else { a };
                let b = if i + 2 < n { b - d * self.largeur / 2.0 } else { b };
                (a, b)
            })
            .collect()
    }

    /// Marches et paliers : contour en plan, altitude du dessus ; et le profil de la
    /// ligne de foulée (abscisse curviligne, altitude du nez de marche).
    fn marches(&self, c: &CalculEscalier) -> Result<MarchesEtProfil, String> {
        if self.balance.is_some() {
            return self.marches_balancees(c);
        }
        let Some(&arrivee) = self.trace.last() else { return Err("Escalier sans tracé.".into()) };
        let w = self.largeur / 2.0;
        let volees = self.volees();
        let total: f64 = volees.iter().map(|(a, b)| a.distance(*b)).sum();
        let marches = c.contremarches - 1 - c.paliers;
        let mut out = Vec::new();
        let mut profil = vec![(pt(self.trace[0]), c.base)];
        let mut k = 0usize; // marches et paliers posés
        let mut cumul = 0.0;
        let mut faites = 0usize; // marches de volée posées
        for (i, (a, b)) in volees.iter().enumerate() {
            let d = (*b - *a).normalize_or_zero();
            let nrm = d.perp() * w;
            if i > 0 {
                // palier au sommet, dans l'axe de la volée qui arrive
                let s = pt(self.trace[i]);
                let din = (s - pt(self.trace[i - 1])).normalize_or_zero();
                let nin = din.perp() * w;
                let z = c.base + (k + 1) as f64 * c.h;
                out.push(Marche { contour: vec![s - din * w - nin, s + din * w - nin, s + din * w + nin, s - din * w + nin], z, arrivee: None });
                profil.push((s, z));
                k += 1;
            }
            cumul += a.distance(*b);
            // marches de cette volée : partage au prorata de la longueur cumulée
            let jusqua = ((cumul / total) * marches as f64).round() as usize;
            let m = jusqua.saturating_sub(faites).max(if i + 1 == volees.len() { marches - faites } else { 0 });
            let g = a.distance(*b) / m.max(1) as f64;
            for j in 0..m {
                let (p0, p1) = (*a + d * (j as f64 * g), *a + d * ((j + 1) as f64 * g));
                let z = c.base + (k + 1) as f64 * c.h;
                out.push(Marche { contour: vec![p0 - nrm, p1 - nrm, p1 + nrm, p0 + nrm], z, arrivee: Some(1) });
                profil.push((p0, z));
                k += 1;
            }
            faites += m;
        }
        profil.push((pt(arrivee), c.base + c.hauteur));
        Ok((out, profil))
    }

    /// Contours des marches balancées pour les caractéristiques de cet escalier.
    pub fn contours_marches_balancees(&self, c: &CalculEscalier) -> Result<Vec<Vec<DVec2>>, String> {
        Ok(self.contours_balancees_avec_arrivees(c)?.into_iter().map(|(contour, _)| contour).collect())
    }

    /// Contours des marches balancées au giron `giron` imposé, posées depuis le départ
    /// tant qu'elles tiennent sur le tracé (au plus `max`) : aperçu du tracé en cours.
    pub fn contours_marches_balancees_au_giron(&self, giron: f64, max: usize) -> Result<Vec<Vec<DVec2>>, String> {
        let (balance, trace, gauche, droite) = self.foulee_et_rives()?;
        super::escalier_balance::marches_au_giron(&trace, &gauche, &droite, giron, max, balance)
    }

    fn contours_balancees_avec_arrivees(&self, c: &CalculEscalier) -> Result<Vec<(Vec<DVec2>, usize)>, String> {
        let (balance, trace, gauche, droite) = self.foulee_et_rives()?;
        super::escalier_balance::marches_avec_arrivees(&trace, &gauche, &droite, c.contremarches.saturating_sub(1), balance)
    }

    /// Marches balancées de part et d'autre des tournants, ligne de foulée, rives gauche et droite.
    fn foulee_et_rives(&self) -> Result<FouleeEtRives, String> {
        let balance = self.balance.ok_or("L'escalier n'est pas balancé.")?;
        let trace: Vec<DVec2> = self.ligne_de_foulee().into_iter().map(pt).collect();
        let rive = |s: f64| decaler_polyligne(&self.trace, s * self.largeur / 2.0).into_iter().map(pt).collect::<Vec<_>>();
        Ok((balance as usize, trace, rive(1.0), rive(-1.0)))
    }

    /// Marches tournantes balancées et profil de la foulée.
    fn marches_balancees(&self, c: &CalculEscalier) -> Result<MarchesEtProfil, String> {
        let trace: Vec<DVec2> = self.ligne_de_foulee().into_iter().map(pt).collect();
        let Some(&arrivee) = trace.last() else { return Err("Escalier sans tracé.".into()) };
        let n = c.contremarches - 1;
        let contours = self.contours_balancees_avec_arrivees(c)?;
        let mut profil = vec![(trace[0], c.base)];
        let mut out = Vec::new();
        let mut s = 0.0;
        let total = c.volees;
        let point = |s: f64| {
            let mut reste = s;
            for w in trace.windows(2) {
                let l = w[0].distance(w[1]);
                if reste <= l { return w[0].lerp(w[1], reste / l.max(1e-12)); }
                reste -= l;
            }
            arrivee
        };
        for (k, (contour, arrivee)) in contours.into_iter().enumerate() {
            let z = c.base + (k + 1) as f64 * c.h;
            profil.push((point(s), z));
            out.push(Marche { contour, z, arrivee: Some(arrivee) });
            s += total / n as f64;
        }
        profil.push((arrivee, c.base + c.hauteur));
        Ok((out, profil))
    }

    /// Solide de l'escalier : marches pleines sur paillasse crantée ou lissée.
    pub fn solide(&self, p: &Projet) -> Result<Vec<Tri>, String> {
        let c = self.calcul(p)?;
        let (marches, _) = self.marches(&c)?;
        let mut t = Vec::new();
        if self.sous_face == SousFace::Lissee {
            return sous_face::lisser(&marches, c.base, self.paillasse);
        }
        for Marche { contour: q, z, .. } in marches {
            let bas = (z - c.h - self.paillasse).max(c.base - self.paillasse);
            if let [a, b, cc, d] = q[..] {
                t.extend(hexaedre([a.extend(bas), b.extend(bas), cc.extend(bas), d.extend(bas), a.extend(z), b.extend(z), cc.extend(z), d.extend(z)]));
            } else {
                // marche tournante à plus de quatre sommets (coin de rive)
                let mut contour: Vec<[f64; 2]> = q.iter().map(|p| p.to_array()).collect();
                let aire: f64 = (0..contour.len()).map(|i| { let (p, r) = (contour[i], contour[(i + 1) % contour.len()]); p[0] * r[1] - r[0] * p[1] }).sum();
                if aire < 0.0 { contour.reverse(); }
                t.extend(crate::volumes::solides::prisme(&contour, bas, z));
            }
        }
        Ok(t)
    }

    /// Altitude des marches au droit d'un point en plan : projection sur la ligne de
    /// foulée, interpolée entre nez de marche.
    pub fn altitude_en(&self, p: &Projet, q: DVec2) -> Result<f64, String> {
        let c = self.calcul(p)?;
        let (_, profil) = self.marches(&c)?;
        let foulee = self.ligne_de_foulee();
        // abscisse curviligne de la projection sur la ligne de foulée
        let mut meilleur = (f64::INFINITY, 0.0);
        let mut s0 = 0.0;
        for w in foulee.windows(2) {
            let (a, b) = (pt(w[0]), pt(w[1]));
            let ab = b - a;
            let t = if ab.length_squared() > 0.0 { ((q - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
            let d = q.distance(a + ab * t);
            if d < meilleur.0 {
                meilleur = (d, s0 + ab.length() * t);
            }
            s0 += ab.length();
        }
        let s = meilleur.1;
        // abscisses du profil
        let mut acc = Vec::new();
        let mut s1 = 0.0;
        let mut seg = 0;
        for (pp, z) in &profil {
            while seg + 1 < foulee.len() {
                let (a, b) = (pt(foulee[seg]), pt(foulee[seg + 1]));
                let ab = b - a;
                let t = (*pp - a).dot(ab) / ab.length_squared().max(1e-12);
                if t <= 1.0 + 1e-9 {
                    acc.push((s1 + ab.length() * t.clamp(0.0, 1.0), *z));
                    break;
                }
                s1 += ab.length();
                seg += 1;
            }
        }
        acc.sort_by(|a, b| a.0.total_cmp(&b.0));
        let i = acc.iter().position(|(x, _)| *x >= s).unwrap_or(acc.len() - 1);
        if i == 0 {
            return Ok(acc[0].1);
        }
        let ((x0, z0), (x1, z1)) = (acc[i - 1], acc[i]);
        Ok(if x1 - x0 > 1e-9 { z0 + (z1 - z0) * (s - x0) / (x1 - x0) } else { z1 })
    }

    /// Caractéristiques et marches : contour, altitude du dessus, palier.
    pub(super) fn marches_calculees(&self, p: &Projet) -> Result<(CalculEscalier, Vec<MarcheCalculee>), String> {
        let c = self.calcul(p)?;
        let (marches, _) = self.marches(&c)?;
        Ok((c, marches.into_iter().map(|m| (m.contour, m.z, m.arrivee.is_none())).collect()))
    }
}

/// Polyligne décalée de `d` vers sa gauche (onglets aux sommets).
pub fn decaler_polyligne(points: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let p: Vec<DVec2> = points.iter().map(|x| pt(*x)).collect();
    let n = p.len();
    (0..n)
        .map(|i| {
            let avant = (i > 0).then(|| (p[i] - p[i - 1]).normalize_or_zero().perp());
            let apres = (i + 1 < n).then(|| (p[i + 1] - p[i]).normalize_or_zero().perp());
            let q = match (avant, apres) {
                (Some(a), Some(b)) => {
                    let m = (a + b).normalize_or_zero();
                    let c = m.dot(a).max(0.2);
                    p[i] + m * d / c
                }
                (Some(a), None) | (None, Some(a)) => p[i] + a * d,
                (None, None) => p[i],
            };
            q.to_array()
        })
        .collect()
}

impl GardeCorps {
    /// Solides : (vitrage, triangles) ; main courante, lisse basse, montants,
    /// remplissage.
    pub fn solides(&self, p: &Projet) -> Result<Vec<super::garde_corps::SolideGardeCorps>, String> {
        if self.trace.len() < 2 || !self.trace.iter().flatten().all(|x| x.is_finite()) {
            return Err("Garde-corps : au moins deux points.".into());
        }
        if let Some(id) = &self.type_garde_corps {
            return p.types_garde_corps.iter().find(|t| &t.id == id)
                .ok_or("Type de garde-corps absent.")?.solides(p, self);
        }
        if !(self.hauteur > 200.0 && self.hauteur.is_finite()) {
            return Err("Garde-corps : hauteur non valide.".into());
        }
        let h = self.hauteur;
        let base = self.altimetrie(p)?;
        // échantillons le long du tracé : sommets, tous les 250 mm (pente des marches)
        let mut ech: Vec<(DVec2, bool)> = Vec::new();
        for (i, w) in self.trace.windows(2).enumerate() {
            let (a, b) = (pt(w[0]), pt(w[1]));
            let n = ((a.distance(b) / 250.0).ceil() as usize).max(1);
            for k in 0..n {
                ech.push((a.lerp(b, k as f64 / n as f64), k == 0));
            }
            if i + 2 == self.trace.len() {
                ech.push((b, true));
            }
        }
        let z: Vec<f64> = ech.iter().map(|(q, _)| base.z(*q)).collect::<Result<_, _>>()?;
        let point = |i: usize, dz: f64| ech[i].0.extend(z[i] + dz);
        let mut metal = Vec::new();
        let mut verre = Vec::new();
        for i in 0..ech.len() - 1 {
            metal.extend(barre_3d(point(i, h - 25.0), point(i + 1, h - 25.0), 50.0, 50.0));
            metal.extend(barre_3d(point(i, 120.0), point(i + 1, 120.0), 40.0, 40.0));
            match self.remplissage {
                Remplissage::Barreaudage => {}
                r => {
                    // panneau de 20 mm entre lisse et main courante
                    let (a, b) = (ech[i].0, ech[i + 1].0);
                    let n = (b - a).normalize_or_zero().perp() * 10.0;
                    let (za, zb) = (z[i], z[i + 1]);
                    let c = [
                        (a - n).extend(za + 140.0), (b - n).extend(zb + 140.0), (b + n).extend(zb + 140.0), (a + n).extend(za + 140.0),
                        (a - n).extend(za + h - 50.0), (b - n).extend(zb + h - 50.0), (b + n).extend(zb + h - 50.0), (a + n).extend(za + h - 50.0),
                    ];
                    if r == Remplissage::Vitre { verre.extend(hexaedre(c)) } else { metal.extend(hexaedre(c)) }
                }
            }
        }
        // montants : aux sommets et tous les 1,5 m au plus
        let mut depuis = f64::INFINITY;
        let mut prec = ech[0].0;
        for i in 0..ech.len() {
            depuis += ech[i].0.distance(prec);
            prec = ech[i].0;
            if ech[i].1 || depuis >= 1500.0 || i + 1 == ech.len() {
                metal.extend(barre_3d(point(i, 0.0), point(i, h - 50.0), 50.0, 50.0));
                depuis = 0.0;
            }
        }
        // barreaux de 20 mm tous les 110 mm
        if self.remplissage == Remplissage::Barreaudage {
            for w in self.trace.windows(2) {
                let (a, b) = (pt(w[0]), pt(w[1]));
                let n = ((a.distance(b) / 110.0).floor() as usize).max(1);
                for k in 1..n {
                    let q = a.lerp(b, k as f64 / n as f64);
                    let zb = base.z(q)?;
                    metal.extend(barre_3d(q.extend(zb + 140.0), q.extend(zb + h - 50.0), 20.0, 20.0));
                }
            }
        }
        Ok([(None, false, metal), (None, true, verre)].into_iter().filter(|(_, _, t)| !t.is_empty()).collect())
    }

    pub fn longueur(&self) -> f64 {
        self.trace.windows(2).map(|w| pt(w[0]).distance(pt(w[1]))).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn projet() -> Projet {
        let mut p = Projet::nouveau("Escalier");
        p.niveaux.push(Niveau { id: "rdc".into(), nom: "RDC".into(), altitude: 0.0, origine: None });
        p.niveaux.push(Niveau { id: "r1".into(), nom: "R+1".into(), altitude: 2800.0, origine: None });
        p
    }

    fn escalier(trace: Vec<[f64; 2]>) -> Escalier {
        Escalier { id: "e".into(), nom: "Escalier".into(), niveau: "rdc".into(), niveau_haut: Some("r1".into()), decalage_bas: 0.0, decalage_haut: 0.0, hauteur: 2800.0, trace, largeur: 1000.0, hauteur_marche: 175.0, paillasse: 150.0, sous_face: SousFace::Crantee, balance: None, usage: Default::default() }
    }

    #[test]
    fn escalier_droit_et_quart_tournant() {
        let p = projet();
        // droit : 16 contremarches de 175, 15 marches sur 4,05 m → giron 270
        let e = escalier(vec![[0.0, 0.0], [4050.0, 0.0]]);
        let c = e.calcul(&p).unwrap();
        assert_eq!(c.contremarches, 16);
        assert!((c.h - 175.0).abs() < 1e-9 && (c.giron - 270.0).abs() < 1e-9 && c.confortable(), "{c:?}");
        let t = e.solide(&p).unwrap();
        assert!(crate::volumes::geometrie::volume(&t) > 0.0);
        let zmax = t.iter().flatten().map(|v| v.z).fold(f64::MIN, f64::max);
        assert!((zmax - 2625.0).abs() < 1e-6, "{zmax}");
        // quart tournant : un palier qui compte pour une marche
        let q = escalier(vec![[0.0, 0.0], [2500.0, 0.0], [2500.0, 2500.0]]);
        let c = q.calcul(&p).unwrap();
        assert_eq!(c.paliers, 1);
        assert!((c.giron - 4000.0 / 14.0).abs() < 1e-9, "{c:?}");
        let marches = q.marches(&c).unwrap().0;
        assert_eq!(marches.len(), 15);
        // altitude interpolée : mi-hauteur vers le palier, arrivée au plancher
        let z = q.altitude_en(&p, DVec2::new(2500.0, 2500.0)).unwrap();
        assert!((z - 2800.0).abs() < 1e-6);
        assert!(q.altitude_en(&p, DVec2::new(1000.0, 0.0)).unwrap() > 0.0);
        // trop de paliers
        let mauvais = Escalier { niveau_haut: None, hauteur: 400.0, ..q.clone() };
        assert!(mauvais.calcul(&p).is_err());
    }

    #[test]
    fn garde_corps_sur_escalier_et_plat() {
        let mut p = projet();
        let e = escalier(vec![[0.0, 0.0], [4050.0, 0.0]]);
        use crate::elements::garde_corps_hote::{CoteEscalier, HoteGardeCorps};
        let (g, d) = (e.trace_garde_corps(CoteEscalier::Gauche, 50.0), e.trace_garde_corps(CoteEscalier::Droite, 50.0));
        assert!((g[0][1] - 450.0).abs() < 1e-9 && (d[0][1] + 450.0).abs() < 1e-9);
        p.escaliers.push(e);
        let gc = GardeCorps { id: "g".into(), nom: "GC".into(), niveau: "rdc".into(), decalage: 0.0, trace: g, hauteur: 1000.0, remplissage: Remplissage::Barreaudage, hote: Some(HoteGardeCorps::Escalier { id: "e".into(), cote: CoteEscalier::Gauche, retrait: 50.0 }), type_garde_corps: None };
        let s = gc.solides(&p).unwrap();
        let zmax = s.iter().flat_map(|(_, _, t)| t.iter().flatten()).map(|v| v.z).fold(f64::MIN, f64::max);
        // la main courante monte avec l'escalier
        assert!(zmax > 2800.0 && zmax < 3900.0, "{zmax}");
        let vitre = GardeCorps { hote: None, remplissage: Remplissage::Vitre, ..gc.clone() };
        let s = vitre.solides(&p).unwrap();
        assert!(s.iter().any(|(_, v, t)| *v && !t.is_empty()));
        assert!((vitre.longueur() - 4050.0).abs() < 1e-9);
        // tous les hexaèdres sont fermés et bien orientés : volume positif
        let t: Vec<Tri> = s.into_iter().flat_map(|(_, _, t)| t).collect();
        assert!(crate::volumes::geometrie::volume(&t) > 0.0);
    }
}
