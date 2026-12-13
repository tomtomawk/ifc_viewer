//! Générateur intégré de végétaux pour le style Réaliste : essences (silhouettes) et
//! géométrie de remplacement (tronc, branches, bouquets de feuilles) tirée d'une graine.
//! Les familles de la catégorie Végétation le désignent par leur paramètre `Rendu`
//! (`vegetation::REFERENCES`).
use glam::DVec3;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Essence {
    /// Houppier arrondi (chêne, tilleul, érable).
    #[default]
    Feuillu,
    /// Cône (pin, sapin, cèdre).
    Conifere,
    /// Colonnaire (peuplier d'Italie, charme fastigié).
    Fastigie,
}

impl Essence {
    pub const TOUTES: [Essence; 3] = [Essence::Feuillu, Essence::Conifere, Essence::Fastigie];
    pub fn nom(self) -> &'static str {
        match self {
            Essence::Feuillu => "Feuillu",
            Essence::Conifere => "Conifère",
            Essence::Fastigie => "Fastigié",
        }
    }
    /// Hauteur et diamètre du houppier par défaut (mm).
    pub fn dimensions(self) -> (f64, f64) {
        match self {
            Essence::Feuillu => (10_000.0, 7_000.0),
            Essence::Conifere => (12_000.0, 5_000.0),
            Essence::Fastigie => (14_000.0, 3_000.0),
        }
    }
    /// Couleur du feuillage sans matériau « Feuillage » dans le projet.
    pub fn couleur(self) -> [u8; 3] {
        match self {
            Essence::Feuillu => [86, 120, 52],
            Essence::Conifere => [64, 100, 60],
            Essence::Fastigie => [96, 128, 56],
        }
    }
}

/// Matériaux des arbres, s'ils existent dans le projet (sinon couleurs par défaut).
pub const MATERIAU_FEUILLAGE: &str = "Feuillage";
pub const MATERIAU_AIGUILLES: &str = "Aiguilles";
pub const MATERIAU_ECORCE: &str = "Écorce";

impl Essence {
    /// Matériau du feuillage : feuilles (feuillus) ou rameaux d'aiguilles (conifères).
    pub fn materiau_feuillage(self) -> &'static str {
        match self {
            Essence::Conifere => MATERIAU_AIGUILLES,
            _ => MATERIAU_FEUILLAGE,
        }
    }
}

/// Générateur pseudo-aléatoire déterministe (tiré de l'identifiant).
pub(crate) struct Alea(u64);
impl Alea {
    pub(crate) fn de(texte: &str) -> Self {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in texte.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3);
        }
        Alea(h | 1)
    }
    /// Uniforme dans [0, 1[.
    pub(crate) fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub(crate) fn entre(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
}

/// Cylindre à `n` pans, de `bas` à `haut` (rayons r0 en bas, r1 en haut), sans fond.
pub(crate) fn tronc(bas: DVec3, haut: f64, r0: f64, r1: f64, n: usize) -> Vec<[DVec3; 3]> {
    let mut out = Vec::new();
    for k in 0..n {
        let (a, b) = (k as f64 / n as f64 * std::f64::consts::TAU, (k + 1) as f64 / n as f64 * std::f64::consts::TAU);
        let p = |ang: f64, r: f64, z: f64| bas + DVec3::new(ang.cos() * r, ang.sin() * r, z);
        let (a0, b0, a1, b1) = (p(a, r0, 0.0), p(b, r0, 0.0), p(a, r1, haut), p(b, r1, haut));
        out.push([a0, b0, b1]);
        out.push([a0, b1, a1]);
    }
    out
}

/// Grappe de feuillage : cartes courbes (grille 3 × 2, creusées en long et roulées en
/// travers) qui portent la texture de feuilles découpée ; les feuilles viennent de
/// l'image (scans de vraies feuilles), la carte ne donne que l'orientation et le volume.
/// `tombant` : cartes surtout horizontales, pendantes au bout (rameaux de conifère).
fn bouquet(triangles: &mut Vec<[DVec3; 3]>, centre: DVec3, axe: DVec3, taille: f64, tombant: bool, alea: &mut Alea) {
    // cartes presque horizontales (feuilles tournées vers le ciel) ou presque verticales :
    // la texture est projetée sur le plan horizontal ou sur un plan vertical (moteur),
    // une carte oblique l'étirerait
    let sortant = DVec3::new(axe.x, axe.y, 0.0).normalize_or(DVec3::X);
    for _ in 0..3 {
        let azimut = alea.entre(-1.2, 1.2);
        let horizontal = DVec3::new(sortant.x * azimut.cos() - sortant.y * azimut.sin(), sortant.x * azimut.sin() + sortant.y * azimut.cos(), 0.0);
        let a_plat = tombant || alea.f() < 0.45;
        // longueur de la carte (vers l'extérieur) et largeur (en travers), légèrement inclinées
        let (long, travers) = if a_plat {
            let pente = alea.entre(-0.25, 0.2) - if tombant { 0.1 } else { 0.0 };
            let long = (horizontal + DVec3::Z * pente).normalize();
            let travers = DVec3::Z.cross(horizontal).normalize() + DVec3::Z * alea.entre(-0.25, 0.25);
            (long, travers.normalize())
        } else {
            // carte face à l'extérieur : normale horizontale, longueur vers le haut ou de côté
            let normale_carte = (horizontal + DVec3::Z.cross(horizontal) * alea.entre(-0.3, 0.3)).normalize();
            let cote = DVec3::Z.cross(normale_carte).normalize();
            let long = (cote * alea.entre(-0.8, 0.8) + DVec3::Z * alea.entre(0.2, 1.0)).normalize();
            (long, normale_carte.cross(long).normalize())
        };
        let dessus = long.cross(travers);
        let (l, w) = (taille * alea.entre(0.75, 1.05), taille * alea.entre(0.45, 0.65));
        let depart = centre - long * l * 0.35 + dans_boule(alea) * taille * 0.15;
        let creux = l * alea.entre(0.06, 0.14);
        let roule = w * alea.entre(0.05, 0.12);
        let point = |i: usize, j: usize| {
            let (u, v) = (i as f64 / 3.0, j as f64 / 2.0 - 0.5);
            // creusée en long (bout qui retombe), roulée en travers
            depart + long * (u * l) + travers * (v * w) - dessus * (creux * u * u + roule * (1.0 - 4.0 * v * v)) - DVec3::Z * (creux * u * u * if tombant { 1.5 } else { 0.5 })
        };
        for i in 0..3 {
            for j in 0..2 {
                let (p00, p10, p01, p11) = (point(i, j), point(i + 1, j), point(i, j + 1), point(i + 1, j + 1));
                triangles.extend([[p00, p10, p11], [p00, p11, p01]]);
            }
        }
    }
}

/// Branche conique de `depart` à `fin`, courbée vers le haut (deux tronçons, `n` pans).
fn branche(bois: &mut Vec<[DVec3; 3]>, depart: DVec3, fin: DVec3, r0: f64, r1: f64, n: usize) {
    let milieu = (depart + fin) * 0.5 + DVec3::Z * (fin - depart).length() * 0.12;
    let rm = (r0 + r1) * 0.5;
    for (a, b, ra, rb) in [(depart, milieu, r0, rm), (milieu, fin, rm, r1)] {
        let dir = b - a;
        let l = dir.length();
        if l < 1e-6 {
            continue;
        }
        let axe = dir / l;
        let t = axe.cross(DVec3::Z).normalize_or(DVec3::X);
        let u = axe.cross(t);
        for i in 0..n {
            let (u0, u1) = (i as f64 / n as f64 * std::f64::consts::TAU, (i + 1) as f64 / n as f64 * std::f64::consts::TAU);
            let p = |ang: f64, r: f64, s: f64| a + axe * s + (t * ang.cos() + u * ang.sin()) * r;
            bois.push([p(u0, ra, 0.0), p(u1, ra, 0.0), p(u1, rb, l)]);
            bois.push([p(u0, ra, 0.0), p(u1, rb, l), p(u0, rb, l)]);
        }
    }
}

/// Point tiré uniformément dans la boule unité.
fn dans_boule(alea: &mut Alea) -> DVec3 {
    loop {
        let p = DVec3::new(alea.entre(-1.0, 1.0), alea.entre(-1.0, 1.0), alea.entre(-1.0, 1.0));
        if p.length_squared() <= 1.0 {
            return p;
        }
    }
}

/// Géométrie de remplacement (style Réaliste) : tronc et branches, bouquets de feuilles
/// avec des feuilles pliées en trois dimensions.
pub struct Remplacement {
    pub bois: Vec<[DVec3; 3]>,
    pub feuillage: Vec<[DVec3; 3]>,
    /// Matériau du feuillage (`Essence::materiau_feuillage`).
    pub materiau_feuillage: &'static str,
}

/// Végétal de remplacement du style Réaliste (mm) pour une essence, pied en `pied`,
/// hauteur `h`, diamètre du houppier `d` : tronc, branches et bouquets de feuilles tirés
/// d'une suite pseudo-aléatoire déterminée par `graine` (même végétal à chaque calcul).
pub fn remplacement_vegetal(essence: Essence, pied: DVec3, h: f64, d: f64, graine: &str) -> Remplacement {
    {
        let mut alea = Alea::de(&format!("{graine}-feuillage"));
        let (h, d) = (h.max(500.0), d.max(300.0));
        let rt = (d * 0.035).clamp(60.0, 400.0);
        let mut bois = Vec::new();
        let mut feuillage = Vec::new();
        // volume du houppier : centre, demi-axes, forme
        let (fut, centre, rh, rv) = match essence {
            Essence::Feuillu => (h * 0.35, h * 0.35 + (h - h * 0.35) * 0.5, d * 0.5, (h - h * 0.35) * 0.5),
            Essence::Conifere => (h * 0.12, h * 0.12 + (h - h * 0.12) * 0.5, d * 0.5, (h - h * 0.12) * 0.5),
            Essence::Fastigie => (h * 0.1, h * 0.1 + (h - h * 0.1) * 0.5, d * 0.5, (h - h * 0.1) * 0.5),
        };
        let haut_tronc = match essence { Essence::Conifere => h * 0.92, _ => fut + rv * 0.9 };
        // empattement au pied, puis fût effilé
        bois.extend(tronc(pied, rt * 1.2, rt * 1.45, rt, 14));
        bois.extend(tronc(pied + DVec3::Z * rt * 1.2, haut_tronc - rt * 1.2, rt, rt * 0.35, 14));
        // branches : du tronc vers la périphérie du houppier, chacune avec deux rameaux
        let nb_branches = match essence { Essence::Feuillu => 9, Essence::Conifere => 14, Essence::Fastigie => 7 };
        for k in 0..nb_branches {
            let z = fut + (haut_tronc - fut) * (k as f64 + 0.5) / nb_branches as f64 * 0.85;
            let a = k as f64 * 2.39996 + alea.entre(-0.3, 0.3);
            let portee = rh * match essence { Essence::Conifere => 0.9 * (1.0 - (z - fut) / (h - fut)), Essence::Fastigie => 0.5, _ => 0.7 };
            let montee = match essence { Essence::Conifere => -0.1, Essence::Fastigie => 1.4, _ => 0.5 };
            let depart = pied + DVec3::Z * z;
            let fin = depart + DVec3::new(a.cos() * portee, a.sin() * portee, portee * montee);
            let r0 = rt * if essence == Essence::Conifere { 0.22 } else { 0.4 };
            branche(&mut bois, depart, fin, r0, r0 * 0.25, 7);
            if essence != Essence::Conifere {
                for c in 0..2 {
                    let s = alea.entre(0.45, 0.7);
                    let base = depart + (fin - depart) * s;
                    let b = a + if c == 0 { 0.7 } else { -0.7 } + alea.entre(-0.2, 0.2);
                    let l = portee * alea.entre(0.35, 0.5);
                    branche(&mut bois, base, base + DVec3::new(b.cos() * l, b.sin() * l, l * (montee + 0.3)), r0 * 0.45, r0 * 0.12, 5);
                }
            }
        }
        // bouquets de feuilles
        let (nb_bouquets, cote) = match essence {
            Essence::Feuillu => ((d * d / 220_000.0) as usize, d * 0.2),
            Essence::Conifere => ((d * h / 260_000.0) as usize, d * 0.22),
            Essence::Fastigie => ((d * h / 160_000.0) as usize, d * 0.3),
        };
        for _ in 0..nb_bouquets.clamp(120, 260) {
            let q = dans_boule(&mut alea);
            let c = match essence {
                Essence::Conifere => {
                    // cône : rayon décroissant avec la hauteur
                    let zr = alea.entre(-1.0, 0.95);
                    let rmax = (1.0 - (zr + 1.0) / 2.0) * 0.95;
                    DVec3::new(q.x * rh * rmax, q.y * rh * rmax, zr * rv)
                }
                _ => {
                    // vers la surface : le cœur du houppier reste plus clair
                    let r = q.length().max(1e-6);
                    let q = q / r * r.powf(0.45) * 0.88;
                    DVec3::new(q.x * rh, q.y * rh, q.z * rv)
                }
            };
            let centre_bouquet = pied + DVec3::Z * centre + c;
            // orientation : surtout vers l'extérieur, un peu au hasard
            let n = (DVec3::new(c.x / rh, c.y / rh, c.z / rv * 0.6) + dans_boule(&mut alea) * 0.9).normalize_or(DVec3::Z);
            let tc = cote * alea.entre(0.75, 1.2);
            bouquet(&mut feuillage, centre_bouquet, n, tc, essence == Essence::Conifere, &mut alea);
        }
        Remplacement { bois, feuillage, materiau_feuillage: essence.materiau_feuillage() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remplacement_dans_le_volume() {
        for e in Essence::TOUTES {
            let (hauteur, diametre) = e.dimensions();
            let r = remplacement_vegetal(e, DVec3::new(1000.0, 2000.0, 0.0), hauteur, diametre, "a1");
            assert!(r.feuillage.len() >= 240 && !r.bois.is_empty());
            let pts: Vec<DVec3> = r.feuillage.iter().flatten().copied().collect();
            let zmax = pts.iter().map(|p| p.z).fold(f64::MIN, f64::max);
            let rmax = pts.iter().map(|p| ((p.x - 1000.0).powi(2) + (p.y - 2000.0).powi(2)).sqrt()).fold(0.0, f64::max);
            assert!(zmax < hauteur * 1.12 && zmax > hauteur * 0.8, "{e:?} {zmax}");
            assert!(rmax < diametre * 0.75, "{e:?} {rmax}");
        }
    }
}
