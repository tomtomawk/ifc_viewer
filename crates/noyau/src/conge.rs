//! Raccord circulaire tangent entre deux demi-droites.
use glam::DVec2;

#[derive(Clone, Copy)]
pub struct Coin {
    sommet: DVec2,
    fixes: [DVec2; 2],
    directions: [DVec2; 2],
    retrait_par_rayon: f64,
    balayage: f64,
}

pub struct Conge {
    pub debut: DVec2,
    pub fin: DVec2,
    pub centre: DVec2,
    pub balayage: f64,
}

impl Coin {
    /// Les droites vont chacune du point fixe vers le bout à raccorder.
    pub fn nouveau([a, b]: [DVec2; 2], [c, d]: [DVec2; 2]) -> Result<Self, String> {
        let u = (a - b)
            .try_normalize()
            .ok_or("Premier segment de longueur nulle.")?;
        let v = (c - d)
            .try_normalize()
            .ok_or("Second segment de longueur nulle.")?;
        let croix = u.perp_dot(v);
        if croix.abs() < 1e-8 {
            return Err("Les segments parallèles ne forment pas de congé.".into());
        }
        let sommet = a + u * ((c - a).perp_dot(v) / croix);
        let produit = u.dot(v);
        // Cotangente du demi-angle, calculée sans perte près d'un angle plat.
        let retrait_par_rayon = if produit >= 0.0 {
            (1.0 + produit) / croix.abs()
        } else {
            croix.abs() / (1.0 - produit)
        };
        let balayage = v.perp_dot(u).atan2(-produit);
        Ok(Self {
            sommet,
            fixes: [a, c],
            directions: [u, v],
            retrait_par_rayon,
            balayage,
        })
    }

    pub fn arc(self, rayon: f64) -> Result<Conge, String> {
        let [u, v] = self.directions;
        let retrait = rayon * self.retrait_par_rayon;
        let debut = self.sommet + u * retrait;
        let fin = self.sommet + v * retrait;
        let centre = debut - u.perp() * (rayon * self.balayage.signum());
        if !rayon.is_finite()
            || rayon * self.balayage.abs() < 1.0
            || !centre.is_finite()
            || (self.fixes[0] - debut).dot(u) < 1.0
            || (self.fixes[1] - fin).dot(v) < 1.0
        {
            return Err("Ce rayon ne tient pas entre les deux extrémités conservées.".into());
        }
        Ok(Conge {
            debut,
            fin,
            centre,
            balayage: self.balayage,
        })
    }

    /// La flèche sous le curseur suit la bissectrice du coin quand le rayon change.
    pub fn rayon_au_point(self, milieu: DVec2, rayon: f64, curseur: DVec2) -> f64 {
        let axe = milieu - self.sommet;
        rayon * (curseur - self.sommet).dot(axe) / axe.length_squared()
    }

    pub fn rayon_pour_longueur(self, longueur: f64) -> f64 {
        longueur / self.balayage.abs()
    }
}

/// Vérifie que le segment droit, parcouru vers l'arc ou en en sortant, lui est tangent.
pub fn tangent(direction: DVec2, radial: DVec2, sens: f64) -> bool {
    direction
        .try_normalize()
        .zip(radial.try_normalize())
        .is_some_and(|(u, r)| u.dot(r.perp() * sens) > 0.0 && u.dot(r).abs() <= 1e-5)
}
