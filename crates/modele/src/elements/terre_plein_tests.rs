//! Tests des terre-pleins (remblai, déblai, talus, rebouchage).

mod tests {
    use super::super::*;
    use crate::elements::site::Terrain;

    pub(super) fn projet(talus: Option<f64>) -> (Projet, Dalle) {
        let mut p = Projet::nouveau("TP");
        p.niveaux.push(crate::Niveau { id: "n0".into(), nom: "RDC".into(), altitude: 0.0, origine: None });
        p.types_dalles.push(crate::TypeCompose { sorte: Some(crate::SorteDalle::TerrePlein), id: "tp".into(), nom: "Grave".into(), couches: vec![crate::Couche { epaisseur: 200.0, ..Default::default() }], categorie: Default::default(), couches_detaillees: true, origine: None });
        // terrain plat à -1 m, 60 × 60 m
        p.terrains.push(Terrain { id: "t".into(), nom: "TN".into(), contour: vec![[-30_000., -30_000., -1000.], [30_000., -30_000., -1000.], [30_000., 30_000., -1000.], [-30_000., 30_000., -1000.]], points: vec![], type_terrain: None });
        let mut d = Dalle { variante: None, phase: None, sous_projet: None, id: "d".into(), nom: "Terre-plein".into(), type_dalle: "tp".into(), niveau: "n0".into(), sorte: SorteDalle::TerrePlein, decalage: 200.0, contours: vec![vec![[0., 0.], [10_000., 0.], [10_000., 10_000.], [0., 10_000.]]], pentes: vec![], croquis: Vec::new(), talus_dessus: false, remblais: Vec::new(), type_remblai: None, terrain: None, origine: None };
        if let Some(t) = talus {
            for k in 0..4 { d.definir_pente(0, k, Some(t)); }
        }
        p.dalles.push(d.clone());
        (p, d)
    }

    #[test]
    fn remblai_sans_talus_vaut_le_prisme() {
        let (p, d) = projet(None);
        let r = calculer(&p, &d).unwrap();
        // 10 × 10 m sur 1 m
        assert!((r.volume / 1e9 - 100.0).abs() < 0.01, "{}", r.volume / 1e9);
        assert!((geometrie::volume(&r.tris) / 1e9 - 100.0).abs() < 0.5);
    }

    #[test]
    fn remblai_avec_talus_ajoute_les_cones_et_les_prismes() {
        let (p, d) = projet(Some(angle(1.0)));
        let r = calculer(&p, &d).unwrap();
        // talus 1/1 sur 1 m : 4 prismes triangulaires (10 × 0,5) et 4 pyramides d'angle
        // (arêtiers : 1 × 1 × 1 / 3)
        let attendu = 100.0 + 4.0 * 10.0 * 0.5 + 4.0 / 3.0;
        assert!((r.volume / 1e9 - attendu).abs() < 0.3, "{} / {attendu}", r.volume / 1e9);
        assert_eq!(libelle(angle(2.0 / 3.0)), "67 % (2/3)");
        assert_eq!(libelle_court(angle(0.125)), "12.5 %");
        assert!((depuis_pourcentage("67 %").unwrap() - angle(2.0 / 3.0)).abs() < 1e-9);
        assert!((rapport(depuis_pourcentage("40").unwrap()) - 0.4).abs() < 1e-9);
        assert_eq!(depuis_pourcentage("Sans talus"), None);
    }
}

mod tests_deblai {
    use super::super::*;

    #[test]
    fn terre_plein_enterre_creuse_le_terrain() {
        // terrain plat à -1 m ; dessus du terre-plein à -1,8 m (sous-face à -2 m) : déblai
        // de 10 × 10 × 1 m, plus les talus 1/1
        let (mut p, _) = super::tests::projet(Some(angle(1.0)));
        p.dalles[0].decalage = -1800.0;
        let r = calculer(&p, &p.dalles[0]).unwrap();
        assert!(r.volume < 1e6, "{}", r.volume);
        let attendu = 100.0 + 20.0 + 4.0 / 3.0;
        assert!((r.deblai / 1e9 - attendu).abs() < 0.3, "{}", r.deblai / 1e9);
        // terrain creusé jusqu'au fond de forme (-2 m), plus profond que son épaisseur
        // nominale (0,5 m) : fond plat abaissé à 1 m sous la fouille (-3 m), profondeur
        // effective 2 m (n° 14) ; le solide reste fermé
        let t = p.terrains[0].clone();
        for talus in [true, false] {
            if !talus { for k in 0..4 { p.dalles[0].definir_pente(0, k, None); } }
            let tris = solide_terrain(&p, &t, 500.0).unwrap();
            let zmin = tris.iter().flatten().map(|v| v.z).fold(f64::INFINITY, f64::min);
            assert!((zmin + 3000.0).abs() < 1.0, "fond plat : {zmin}");
            let creuse = geometrie::volume(&tris) / 1e9;
            // plein de 60 × 60 × 2 m moins la fouille (environ 121 m³ avec talus)
            assert!(creuse > 7200.0 - 130.0 && creuse < 7200.0 - 95.0, "{creuse}");
            // faces du dessus (tournées vers le haut) dans l'emprise : au fond de forme
            let dessus: Vec<f64> = tris.iter().filter(|t| (t[1] - t[0]).cross(t[2] - t[0]).z > 0.0)
                .flatten().filter(|v| v.x > 100.0 && v.x < 9900.0 && v.y > 100.0 && v.y < 9900.0).map(|v| v.z).collect();
            assert!(!dessus.is_empty() && dessus.iter().all(|z| (z + 2000.0).abs() < 1.0), "{:?}", dessus.iter().take(5).collect::<Vec<_>>());
        }
    }
}

mod tests_talus {
    use super::super::*;

    #[test]
    fn talus_arrete_au_droit_d_une_arete_sans_talus() {
        // arête 1 (y = 0) sans talus : aucun remblai au-delà de son prolongement
        let (mut p, _) = super::tests::projet(Some(angle(1.0)));
        p.dalles[0].definir_pente(0, 0, None);
        let r = calculer(&p, &p.dalles[0]).unwrap();
        assert!(r.tris.iter().flatten().all(|v| v.y > -1.0), "remblai au-delà de la paroi");
        // 100 + 3 prismes (10 × 0,5) + 2 pyramides d'angle (côté opposé)
        let attendu = 100.0 + 15.0 + 2.0 / 3.0;
        assert!((r.volume / 1e9 - attendu).abs() < 0.3, "{}", r.volume / 1e9);
    }

    #[test]
    fn talus_depuis_l_arete_du_dessus() {
        // dessus à +0,2 m, sous-face à 0, terrain à -1 m : talus de 1,2 m
        let (mut p, _) = super::tests::projet(Some(angle(1.0)));
        p.dalles[0].talus_dessus = true;
        let r = calculer(&p, &p.dalles[0]).unwrap();
        let attendu = 100.0 + 4.0 * 10.0 * 1.2 * 1.2 / 2.0 + 4.0 * 1.2f64.powi(3) / 3.0;
        assert!((r.volume / 1e9 - attendu).abs() < 0.4, "{} / {attendu}", r.volume / 1e9);
    }
}

mod tests_rebouchage {
    use super::super::*;

    /// Terre-plein enterré : terrain à -1 m, fond de forme à -2 m, talus 1/1.
    fn enterre() -> Projet {
        let (mut p, _) = super::tests::projet(Some(angle(1.0)));
        p.dalles[0].decalage = -1800.0;
        p
    }

    #[test]
    fn fouille_rebouchee_sur_toutes_les_aretes() {
        let mut p = enterre();
        for k in 0..4 { p.dalles[0].definir_remblai(0, k, true); }
        let r = calculer(&p, &p.dalles[0]).unwrap();
        // 4 prismes (10 × 0,5) et 4 pyramides d'angle (1/3) ; le déblai ne change pas
        let attendu = 20.0 + 4.0 / 3.0;
        assert!((r.rebouchage / 1e9 - attendu).abs() < 0.3, "{}", r.rebouchage / 1e9);
        assert!((r.volume - r.rebouchage).abs() < 1e6);
        assert!((r.deblai / 1e9 - (100.0 + attendu)).abs() < 0.3, "{}", r.deblai / 1e9);
        // dessus au terrain naturel, fond à l'arête de départ
        let (bas, haut) = r.tris.iter().flatten().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v.z), b.max(v.z)));
        assert!((bas + 2000.0).abs() < 1.0 && (haut + 1000.0).abs() < 1.0, "{bas} {haut}");
    }

    #[test]
    fn fouille_rebouchee_sur_une_arete() {
        // arête 1 (y = 0) seule : son prisme et la moitié des deux pyramides d'angle
        let mut p = enterre();
        p.dalles[0].definir_remblai(0, 0, true);
        let r = calculer(&p, &p.dalles[0]).unwrap();
        let attendu = 5.0 + 2.0 / 6.0;
        assert!((r.rebouchage / 1e9 - attendu).abs() < 0.1, "{}", r.rebouchage / 1e9);
        assert!(r.tris.iter().flatten().all(|v| v.y < 1.0), "rebouchage hors de l'arête");
        // solide fermé : flancs le long des arêtiers, paroi contre la plate-forme
        assert!((geometrie::volume(&r.tris) / 1e9 - attendu).abs() < 0.1, "{}", geometrie::volume(&r.tris) / 1e9);
    }

    #[test]
    fn remblai_sans_effet_hors_fouille() {
        // plate-forme au-dessus du terrain : rien à reboucher
        let (mut p, _) = super::tests::projet(Some(angle(1.0)));
        for k in 0..4 { p.dalles[0].definir_remblai(0, k, true); }
        let r = calculer(&p, &p.dalles[0]).unwrap();
        assert!(r.rebouchage < 1e6, "{}", r.rebouchage);
    }
}

mod tests_prolongement {
    use super::super::*;

    /// Talus 1/1 sauf l'arête 1 (x = 10 m), verticale ; dessus du terre-plein à `decalage`.
    fn paroi_et_talus(decalage: f64) -> Projet {
        let (mut p, _) = super::tests::projet(Some(angle(1.0)));
        p.dalles[0].decalage = decalage;
        p.dalles[0].definir_pente(0, 1, None);
        p
    }

    /// Faces tournées vers le haut plus raides que 80° (bandes qui portaient des courbes
    /// de niveau là où la paroi est verticale).
    fn raides(tris: &[[DVec3; 3]]) -> usize {
        tris.iter().filter(|t| {
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            n.z > 1e-6 && n.z < 80f64.to_radians().cos()
        }).count()
    }

    #[test]
    fn deblai_arrete_net_au_prolongement_de_la_paroi() {
        // terrain plat à -1 m, fond de forme à -2 m
        let p = paroi_et_talus(-1800.0);
        let t = p.terrains[0].clone();
        let tris = solide_terrain(&p, &t, 500.0).unwrap();
        assert_eq!(raides(&tris), 0);
        // solide fermé : son volume vaut le plein moins le déblai
        let r = calculer(&p, &p.dalles[0]).unwrap();
        let plein = 60.0 * 60.0 * 2.0;
        let creuse = geometrie::volume(&tris) / 1e9;
        assert!((creuse - (plein - r.deblai / 1e9)).abs() < 0.3, "{creuse} {}", plein - r.deblai / 1e9);
    }

    #[test]
    fn remblai_arrete_net_au_prolongement_de_la_paroi() {
        // dessus à +0,2 m sur un terrain à -1 m
        let p = paroi_et_talus(200.0);
        let r = calculer(&p, &p.dalles[0]).unwrap();
        let dessus: Vec<[DVec3; 3]> = r.tris.iter().filter(|t| (t[1] - t[0]).cross(t[2] - t[0]).z > 0.0).copied().collect();
        assert_eq!(raides(&dessus), 0);
        assert!(r.tris.iter().flatten().all(|v| v.x < 10_000.0 + 1.0), "remblai au-delà de la paroi");
        assert!((geometrie::volume(&r.tris) - r.volume).abs() / r.volume < 0.01, "{} {}", geometrie::volume(&r.tris) / 1e9, r.volume / 1e9);
    }
}
