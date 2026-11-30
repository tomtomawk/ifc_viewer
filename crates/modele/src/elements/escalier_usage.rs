//! Usage réglementaire d'un escalier : position de la ligne de foulée des escaliers
//! balancés et contrôle des dimensions.
//!
//! Ligne de foulée : à mi-largeur si l'emmarchement est étroit, sinon à une distance
//! fixe de la rive intérieure de chaque tournant ; 0,50 m en logement (règle de l'art,
//! NF DTU 36.3), 0,60 m du noyau ou du vide central en ERP (règlement de sécurité, arrêté
//! du 25 juin 1980, escaliers tournants) et dans les lieux de travail (R4216-12). Le
//! giron reste constant sur cette ligne. Limites de hauteur et de giron : accessibilité
//! (arrêtés du 24 décembre 2015, logement, et du 20 avril 2017, ERP neufs) ; volées
//! droites d'ERP limitées à 25 marches, les escaliers tournants balancés sans autre
//! palier que ceux des étages.
use super::escalier::{decaler_polyligne, CalculEscalier, Escalier};
use glam::DVec2;
use serde::{Deserialize, Serialize};

/// Usage de l'escalier, qui fixe la ligne de foulée et les limites contrôlées.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UsageEscalier {
    /// Escalier intérieur d'un logement.
    #[default]
    LogementPrive,
    /// Parties communes d'un bâtiment d'habitation collectif.
    PartieCommune,
    /// Établissement recevant du public.
    Erp,
}

impl UsageEscalier {
    pub const CHOIX: [Self; 3] = [Self::LogementPrive, Self::PartieCommune, Self::Erp];

    pub fn nom(self) -> &'static str {
        match self {
            Self::LogementPrive => "Logement privé",
            Self::PartieCommune => "Partie commune",
            Self::Erp => "ERP",
        }
    }

    /// Usage d'après son nom (`nom`) ; inconnu : logement privé.
    pub fn depuis_nom(nom: &str) -> Self {
        Self::CHOIX.into_iter().find(|u| u.nom() == nom).unwrap_or_default()
    }

    pub(super) fn est_logement_prive(&self) -> bool { *self == Self::LogementPrive }

    /// Distance de la ligne de foulée à la rive intérieure d'un tournant (mm) ; bornée
    /// à la demi-largeur (mi-largeur quand l'emmarchement est plus étroit que le double).
    pub fn distance_foulee(self) -> f64 {
        match self {
            Self::Erp => 600.0,
            Self::LogementPrive | Self::PartieCommune => 500.0,
        }
    }

    /// Hauteur de marche maximale et giron minimal sur la ligne de foulée (mm).
    pub fn limites(self) -> (f64, f64) {
        match self {
            Self::LogementPrive => (180.0, 240.0),
            Self::PartieCommune => (170.0, 280.0),
            Self::Erp => (160.0, 280.0),
        }
    }

    /// Nombre maximal de marches d'une volée droite ; None : sans limite.
    pub fn marches_max_volee(self) -> Option<usize> {
        (self == Self::Erp).then_some(25)
    }
}

impl CalculEscalier {
    /// Écarts aux limites de l'usage et au confort (Blondel 2h + g de 600 à 650 mm).
    pub fn ecarts(&self) -> Vec<String> {
        let (h_max, g_min) = self.usage.limites();
        let mut out = Vec::new();
        if !(600.0..=650.0).contains(&self.blondel) {
            out.push(format!("Blondel {:.0} mm hors 600 à 650", self.blondel));
        }
        if self.h > h_max + 1e-6 {
            out.push(format!("hauteur de marche {:.0} > {h_max:.0} mm ({})", self.h, self.usage.nom()));
        }
        if self.giron < g_min - 1e-6 {
            out.push(format!("giron {:.0} < {g_min:.0} mm ({})", self.giron, self.usage.nom()));
        }
        if let Some(max) = self.usage.marches_max_volee() && self.marches_volee_max > max {
            out.push(format!("volée droite de {} marches > {max} ({}) : ajouter un palier", self.marches_volee_max, self.usage.nom()));
        }
        out
    }

    pub fn confortable(&self) -> bool {
        self.ecarts().is_empty()
    }
}

impl Escalier {
    /// Ligne de foulée en plan, sur laquelle le giron est constant. Escalier à paliers ou
    /// sans tournant : l'axe (`trace`). Escalier balancé : à `distance_foulee` de la rive
    /// intérieure de chaque tournant ; entre deux tournants de sens contraires, la ligne
    /// passe d'un côté à l'autre ; départ et arrivée suivent le tournant le plus proche.
    pub fn ligne_de_foulee(&self) -> Vec<[f64; 2]> {
        let n = self.trace.len();
        let e = (self.largeur / 2.0 - self.usage.distance_foulee()).max(0.0);
        if self.balance.is_none() || n < 3 || e <= 0.0 {
            return self.trace.clone();
        }
        let p: Vec<DVec2> = self.trace.iter().map(|q| DVec2::from_array(*q)).collect();
        // décalage de chaque tournant, positif vers la gauche (tournant à gauche)
        let tournants: Vec<f64> = (1..n - 1).map(|i| {
            let c = (p[i] - p[i - 1]).perp_dot(p[i + 1] - p[i]);
            if c > 1e-9 { e } else if c < -1e-9 { -e } else { 0.0 }
        }).collect();
        (0..n).map(|k| decaler_polyligne(&self.trace, tournants[(k.max(1) - 1).min(n - 3)])[k]).collect()
    }

    /// Longueur de la ligne de foulée (mm).
    pub fn longueur_foulee(&self) -> f64 {
        self.ligne_de_foulee().windows(2).map(|w| DVec2::from_array(w[0]).distance(DVec2::from_array(w[1]))).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Niveau, Projet};

    fn escalier(largeur: f64, usage: UsageEscalier, trace: Vec<[f64; 2]>) -> (Projet, Escalier) {
        let mut p = Projet::nouveau("E");
        p.niveaux = vec![Niveau { id: "rdc".into(), nom: "RDC".into(), altitude: 0.0, origine: None }, Niveau { id: "r1".into(), nom: "R+1".into(), altitude: 2800.0, origine: None }];
        let e = Escalier { id: "e".into(), nom: "E".into(), niveau: "rdc".into(), niveau_haut: Some("r1".into()), decalage_bas: 0.0, decalage_haut: 0.0, hauteur: 2800.0, trace, largeur, hauteur_marche: 175.0, paillasse: 150.0, sous_face: Default::default(), balance: Some(5), usage };
        (p, e)
    }

    /// Emmarchement de 1,40 m, quart tournant à gauche : foulée à 0,50 m (logement) ou
    /// 0,60 m (ERP) de la rive intérieure ; 1 m : mi-largeur dans les deux cas.
    #[test]
    fn foulee_a_distance_de_la_rive_interieure() {
        let proche = |a: Vec<[f64; 2]>, b: Vec<[f64; 2]>| assert!(a.len() == b.len() && a.iter().zip(&b).all(|(p, q)| (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6), "{a:?} ≠ {b:?}");
        let trace = vec![[0.0, 0.0], [3000.0, 0.0], [3000.0, 3000.0]];
        let (_, e) = escalier(1400.0, UsageEscalier::LogementPrive, trace.clone());
        proche(e.ligne_de_foulee(), vec![[0.0, 200.0], [2800.0, 200.0], [2800.0, 3000.0]]);
        let (_, e) = escalier(1400.0, UsageEscalier::Erp, trace.clone());
        proche(e.ligne_de_foulee(), vec![[0.0, 100.0], [2900.0, 100.0], [2900.0, 3000.0]]);
        let (_, e) = escalier(1000.0, UsageEscalier::Erp, trace.clone());
        proche(e.ligne_de_foulee(), trace);
        // tournant à droite : la rive intérieure est à droite
        let (_, e) = escalier(1400.0, UsageEscalier::LogementPrive, vec![[0.0, 0.0], [3000.0, 0.0], [3000.0, -3000.0]]);
        proche(e.ligne_de_foulee(), vec![[0.0, -200.0], [2800.0, -200.0], [2800.0, -3000.0]]);
    }

    /// Le giron calculé est celui de la ligne de foulée, et chaque nez de marche la coupe
    /// à k × giron.
    #[test]
    fn giron_sur_la_ligne_de_foulee() {
        let (p, e) = escalier(1400.0, UsageEscalier::LogementPrive, vec![[0.0, 0.0], [3000.0, 0.0], [3000.0, 3000.0]]);
        let c = e.calcul(&p).unwrap();
        assert!((c.volees - 5600.0).abs() < 1e-6 && (c.giron - 5600.0 / 15.0).abs() < 1e-6, "{c:?}");
        let foulee: Vec<DVec2> = e.ligne_de_foulee().into_iter().map(DVec2::from_array).collect();
        let point = |s: f64| if s <= 2800.0 { foulee[0].lerp(foulee[1], s / 2800.0) } else { foulee[1].lerp(foulee[2], (s - 2800.0) / 2800.0) };
        for (k, m) in e.contours_marches_balancees(&c).unwrap().iter().enumerate() {
            let (a, b) = (m[0], *m.last().unwrap());
            let ecart = (point(k as f64 * c.giron) - a).perp_dot((b - a).normalize()).abs();
            assert!(ecart < 1e-6, "marche {} : {ecart:.1} mm", k + 1);
        }
    }

    /// Limites par usage ; volée droite de plus de 25 marches refusée en ERP seulement.
    #[test]
    fn ecarts_par_usage() {
        let (p, mut e) = escalier(1200.0, UsageEscalier::LogementPrive, vec![[0.0, 0.0], [4200.0, 0.0]]);
        e.balance = None;
        assert!(e.calcul(&p).unwrap().confortable());
        e.usage = UsageEscalier::Erp;
        let ecarts = e.calcul(&p).unwrap().ecarts();
        assert!(ecarts.iter().any(|x| x.contains("hauteur de marche 175 > 160")), "{ecarts:?}");
        e.niveau_haut = None;
        e.hauteur = 4800.0;
        e.hauteur_marche = 160.0;
        e.trace = vec![[0.0, 0.0], [8400.0, 0.0]];
        let ecarts = e.calcul(&p).unwrap().ecarts();
        assert!(ecarts.iter().any(|x| x.contains("volée droite de 29 marches")), "{ecarts:?}");
        e.usage = UsageEscalier::PartieCommune;
        assert!(!e.calcul(&p).unwrap().ecarts().iter().any(|x| x.contains("volée")));
    }
}
