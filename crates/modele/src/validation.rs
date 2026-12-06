//! Vérification des références avant affichage, mutation et sauvegarde.
use crate::*;
impl Projet {
    pub fn verifier(&self) -> Result<(), String> {
        for face in self.placements_surface.values().flatten() {
            if !face.distance.is_finite() || !face.angle.is_finite()
                || !face.origine.iter().all(|v| v.is_finite())
                || (glam::DVec3::from_array(face.normale).length_squared() - 1.0).abs() > 1e-6
                || !face.normale.iter().all(|v| v.is_finite())
            {
                return Err("Placement de motif de surface invalide.".into());
            }
        }
        let mut gabarits = std::collections::HashSet::new();
        for g in &self.gabarits_vues {
            if g.id.is_empty() || !gabarits.insert(g.id.as_str()) { return Err("Identifiant de gabarit de vue vide ou dupliqué.".into()); }
            self.valider_gabarit_vue(g)?;
        }
        for (vue, gabarit) in &self.gabarits_vue_affectes {
            if (vue != "3d" && !self.vues.iter().any(|v| &v.id == vue)) || !gabarits.contains(gabarit.as_str()) {
                return Err("Affectation de gabarit de vue invalide.".into());
            }
        }
        if self.format!=FORMAT || self.version>VERSION || self.identite.is_empty(){return Err("Format, version ou identité projet non valide".into());}
        let mut profils = std::collections::HashSet::new();
        for profil in &self.profils {
            if profil.id.is_empty() || !profils.insert(&profil.id) { return Err("Identifiant de profil vide ou dupliqué.".into()); }
            profil.valider()?;
        }
        if !self.orientation_nord.is_finite() { return Err("Orientation du nord non finie.".into()); }
        if let Some(l) = &self.lieu && !(l.latitude.abs() <= 90.0 && l.longitude.abs() <= 180.0 && l.fuseau.abs() <= 14.0) { return Err("Lieu du projet : coordonnées non valides.".into()); }
        let mut ids = std::collections::HashSet::new();
        for id in self
            .niveaux
            .iter()
            .map(|x| &x.id)
            .chain(self.murs.iter().map(|x| &x.id))
            .chain(self.dalles.iter().map(|x| &x.id))
            .chain(self.terrains.iter().map(|x| &x.id))
            .chain(self.limites_propriete.iter().map(|x| &x.id))
            .chain(self.barres.iter().map(|x| &x.id))
            .chain(self.pieces.iter().map(|x| &x.id))
            .chain(self.composants.iter().map(|x| &x.id))
            .chain(self.escaliers.iter().map(|x| &x.id))
            .chain(self.garde_corps.iter().map(|x| &x.id))
            .chain(self.assemblages.iter().map(|x| &x.id))
            .chain(self.ouvertures.iter().map(|x| &x.id))
            .chain(self.importes.iter().map(|x| &x.id))
            .chain(self.liens.iter().map(|x| &x.id))
            .chain(self.vues.iter().map(|x| &x.id))
            .chain(self.annotations.iter().map(|x| &x.id))
            .chain(self.quadrillages.iter().map(|x| &x.id))
            .chain(self.feuilles.iter().map(|x| &x.id))
            .chain(self.nomenclatures.iter().map(|x| &x.id))
        {
            if id.is_empty() || !ids.insert(id) {
                return Err(format!("Identifiant vide ou dupliqué : {id}"));
            }
        }
        self.verifier_symboles()?;
        if self.contextes.keys().any(|id| !ids.contains(id)) {
            return Err("Contexte d'élément sans élément associé.".into());
        }
        // Les objets renommables ne sont pas identifiés par leur libellé.
        for (collection, identites) in [
            ("matériaux",self.materiaux.iter().map(|m|m.id.as_str()).collect::<Vec<_>>()),
            ("motifs",self.motifs.iter().map(|m|m.id.as_str()).collect()),
            ("cartouches",self.familles_cartouches.iter().map(|m|m.id.as_str()).collect()),
            ("étiquettes",self.familles_etiquettes.iter().map(|m|m.id.as_str()).collect()),
            ("types de trait",self.types_traits.iter().map(|m|m.id.as_str()).collect()),
        ] {
            let mut uniques=std::collections::HashSet::new();
            if identites.iter().filter(|id|!id.is_empty()).any(|id|!uniques.insert(id)){return Err(format!("Identités dupliquées : {collection}"));}
        }
        for t in &self.types_traits {
            t.valider()?;
        }
        for n in &self.niveaux {
            if !n.altitude.is_finite() {
                return Err("Altitude non finie.".into());
            }
        }
        if !self.coordonnees_origine.iter().all(|x| x.is_finite()) { return Err("Coordonnées de l'origine non valides.".into()); }
        let mut types_terrains = std::collections::HashSet::new();
        for t in &self.types_terrains {
            if t.id.is_empty() || !types_terrains.insert(&t.id) || t.nom.trim().is_empty() || !(t.epaisseur > 0.0 && t.epaisseur.is_finite()) {
                return Err("Type de terrain non valide (identifiant, nom ou épaisseur).".into());
            }
            if t.materiau.as_ref().is_some_and(|m| self.materiau(m).is_none()) { return Err(format!("{} : matériau introuvable.", t.nom)); }
        }
        for (c, s) in &self.styles_categories {
            let nom = c.libelle().to_lowercase();
            if let Some(m) = s.materiau.as_ref().filter(|m| self.materiau(m).is_none()) { return Err(format!("Style des {nom} : matériau « {m} » introuvable.")); }
            if [s.plume_coupe, s.plume_projection].iter().flatten().any(|p| !(1..=12).contains(p)) { return Err(format!("Style des {nom} : plume hors de 1 à 12.")); }
            if let Some(t) = [&s.type_trait_coupe, &s.type_trait_projection].into_iter().flatten().find(|t| !self.types_traits.iter().any(|x| &x.id == *t)) { return Err(format!("Style des {nom} : type de trait « {t} » introuvable.")); }
        }
        for t in &self.terrains {
            t.triangles()?;
            if t.type_terrain.as_ref().is_some_and(|id| !types_terrains.contains(id)) { return Err(format!("{} : type de terrain introuvable.", t.nom)); }
        }
        for l in &self.limites_propriete { l.verifier()?; }
        for t in self.types_murs.iter().chain(&self.types_dalles) {
            t.verifier_couches(t.sorte == Some(SorteDalle::TerrePlein))?;
        }
        // index par identifiant : recherches en temps constant (projets de milliers de murs)
        let murs_par_id: std::collections::HashMap<&str, &Mur> = self.murs.iter().map(|m| (m.id.as_str(), m)).collect();
        let assemblages_par_id: std::collections::HashMap<&str, &Assemblage> = self.assemblages.iter().map(|a| (a.id.as_str(), a)).collect();
        for a in &self.assemblages {
            if self.type_mur(&a.type_mur).is_none() || a.couches.is_empty() {
                return Err("Assemblage sans type ou sans couche.".into());
            }
            let mut membres = std::collections::HashSet::new();
            for id in &a.couches {
                if !membres.insert(id)
                    || !murs_par_id.get(id.as_str()).is_some_and(|m| m.assemblage.as_ref() == Some(&a.id))
                {
                    return Err("Relation d'assemblage incohérente.".into());
                }
            }
        }
        for m in &self.murs {
            if self.type_mur(&m.type_mur).is_none() || self.bas_haut(m).is_none() {
                return Err(format!("{} : type ou niveau absent.", m.nom));
            }
            if let Some(a) = &m.assemblage
                && !assemblages_par_id
                    .get(a.as_str())
                    .is_some_and(|a| a.couches.contains(&m.id))
                {
                    return Err("Couche sans assemblage.".into());
                }
        }
        for t in &self.types_ouvertures {
            // famille modélisée : contrôlée dans un mur d'essai de 300 mm
            t.modele.valider(t.largeur, t.hauteur, 300.0).map_err(|e| format!("{} : {e}", t.nom))?;
        }
        // hôte d'une ouverture : mur, ou assemblage à première couche, avec son type
        // (mêmes refus que `solides::hote`)
        let hote = |id: &str| -> Result<(), String> {
            let m = match assemblages_par_id.get(id) {
                Some(a) => {
                    self.type_mur(&a.type_mur).ok_or("Type d'assemblage absent.")?;
                    a.couches.first().and_then(|c| murs_par_id.get(c.as_str())).ok_or("Assemblage vide.")?
                }
                None => murs_par_id.get(id).ok_or("Hôte de l'ouverture introuvable.")?,
            };
            self.type_mur(&m.type_mur).ok_or("Type de mur absent.")?;
            Ok(())
        };
        for o in &self.ouvertures {
            hote(&o.mur)?;
            if ![o.largeur, o.hauteur, o.abscisse, o.allege]
                .iter()
                .all(|x| x.is_finite())
                || o.largeur <= 0.0
                || o.hauteur <= 0.0
            {
                return Err("Ouverture : dimensions non valides.".into());
            }
            if !o.valeurs.values().all(|v| v.is_finite()) || !self.parametres_partages.values().all(|v| v.is_finite()) {
                return Err("Ouverture : valeur de paramètre non finie.".into());
            }
            // toute ouverture est une famille, sauf une ouverture importée avec son maillage
            if o.type_ouverture.is_none() && o.representation.is_none() {
                return Err(format!("{} : ouverture sans type (famille).", o.nom));
            }
            if let Some(t) = &o.type_ouverture
                && !self.types_ouvertures.iter().any(|x| &x.id == t) {
                    return Err("Type d'ouverture absent.".into());
                }
            if let Some(m) = &o.representation {
                solides::maillage(m)?;
            }
        }
        for d in &self.dalles {
            if self.niveau(&d.niveau).is_none()
                || self.type_dalle(&d.type_dalle).is_none()
                || !d.decalage.is_finite()
                || d.contours.is_empty()
            {
                return Err("Dalle : niveau, type ou contour absent.".into());
            }
            for c in &d.contours {
                creation::contour_valide(c)?;
            }
            d.verifier_croquis()?;
            pente::verifier_forme(d)?;
            if d.pentes
                .iter()
                .flatten()
                .flatten()
                .any(|v| !v.is_finite() || *v <= 0.0 || *v >= 89.0)
            {
                return Err("Pente hors de l'intervalle ]0, 89[ degrés.".into());
            }
            if d.sorte != SorteDalle::TerrePlein && self.type_dalle(&d.type_dalle).is_some_and(|t| t.epaisseur() <= 0.0) {
                return Err(format!("{} : seul un terre-plein peut être sans épaisseur.", d.nom));
            }
            if let Some(t) = &d.terrain
                && (d.sorte != SorteDalle::TerrePlein || !self.terrains.iter().any(|x| &x.id == t))
            {
                return Err(format!("{} : terrain de référence introuvable, ou élément autre qu'un terre-plein.", d.nom));
            }
        }
        for (types, nom) in [(&self.types_poteaux, "poteau"), (&self.types_poutres, "poutre")] {
            let mut ids = std::collections::HashSet::new();
            for t in types {
                if t.id.is_empty() || !ids.insert(&t.id) {
                    return Err(format!("Type de {nom} : identifiant vide ou dupliqué : {}", t.id));
                }
                t.contour(self)?;
            }
        }
        for b in &self.barres {
            if let Some(s) = &b.sommet
                && (b.genre != GenreBarre::Poteau || self.niveau(&s.niveau).is_none() || !s.decalage.is_finite())
            {
                return Err(format!("{} : sommet attaché à un niveau absent ou sur une poutre.", b.nom));
            }
            solides::barre(self, b)?;
        }
        for x in &self.pieces {
            if self.niveau(&x.niveau).is_none() || !x.point.iter().all(|v| v.is_finite()) {
                return Err(format!("Pièce {} : niveau absent ou point non valide.", x.numero));
            }
            x.donnees.verifier().map_err(|e| format!("Pièce {} : {e}", x.numero))?;
        }
        let mut types = std::collections::HashSet::new();
        for t in &self.types_composants {
            if t.id.is_empty() || !types.insert(&t.id) {
                return Err(format!("Type de composant : identifiant vide ou dupliqué : {}", t.id));
            }
        }
        for c in &self.composants {
            c.solides(self)?;
        }
        for e in &self.escaliers {
            e.calcul(self).map_err(|x| format!("{} : {x}", e.nom))?;
        }
        let mut types_garde_corps = std::collections::HashSet::new();
        for t in &self.types_garde_corps {
            if t.id.is_empty() || !types_garde_corps.insert(&t.id) {
                return Err("Identifiant de type de garde-corps vide ou dupliqué.".into());
            }
            t.valider(self).map_err(|x| format!("{} : {x}", t.nom))?;
        }
        for g in &self.garde_corps {
            if self.niveau(&g.niveau).is_none() {
                return Err(format!("{} : niveau absent.", g.nom));
            }
            if let Some(h) = &g.hote && h.nom_dans(self).is_none() {
                return Err(format!("{} : hôte {} « {} » absent (dalle : dalle, sol ou terre-plein).", g.nom, h.genre().to_lowercase(), h.id()));
            }
            if let Some(crate::elements::garde_corps_hote::HoteGardeCorps::Escalier { retrait, .. }) = &g.hote && !(retrait.is_finite() && *retrait >= 0.0) {
                return Err(format!("{} : retrait non valide.", g.nom));
            }
            g.solides(self).map_err(|x| format!("{} : {x}", g.nom))?;
        }
        for l in &self.liens {
            l.verifier()?;
        }
        for e in &self.importes {
            if e.niveau.as_ref().is_some_and(|n| self.niveau(n).is_none()) {
                return Err("Élément importé : niveau absent.".into());
            }
            solides::maillage(&e.maillage)?;
            e.donnees.verifier().map_err(|x| format!("{} : {x}", e.nom))?;
        }
        for v in &self.vues {
            if !v.limite_haute_decalage.is_finite() || v.limite_haute_niveau.as_ref().is_some_and(|id|self.niveau(id).is_none()) {return Err("Limite haute de la vue invalide.".into());}
            if !v.contour_cadrage.is_empty() {
                if !matches!(v.genre, GenreVue::Plan { .. }) || v.contour_cadrage.len() > 128 { return Err("Contour de cadrage non valide.".into()); }
                creation::contour_valide(&v.contour_cadrage)?;
            }
            if !v.orientation_plan.is_finite() { return Err("Orientation de vue non finie.".into()); }
            if !v.echelle.is_finite() || v.echelle <= 0.0 {
                return Err("Échelle non valide.".into());
            }
            match &v.genre {
                GenreVue::Plan { niveau, coupe, bas_niveau, bas_decalage }
                    if self.niveau(niveau).is_none() || self.niveau(bas_niveau).is_none() || !coupe.is_finite() || !bas_decalage.is_finite() =>
                {
                    return Err("Vue : niveau ou coupe non valide.".into());
                }
                GenreVue::Coupe {
                    debut,
                    fin,
                    profondeur,
                    ..
                } if !debut
                    .iter()
                    .chain(fin)
                    .chain([profondeur])
                    .all(|x| x.is_finite())
                    || *profondeur <= 0.0
                    || debut == fin =>
                {
                    return Err("Vue de coupe non valide.".into());
                }
                _ => {}
            }
        }
        for (id, toits) in &self.attaches_toitures {
            if !self.murs.iter().any(|m| &m.id == id) && self.assemblage(id).is_none() {
                return Err("Mur attaché absent.".into());
            }
            if toits.is_empty() || toits.iter().any(|toit| {
                !self.dalles.iter().any(|d| &d.id == toit && d.sorte == SorteDalle::Toiture)
            }) {
                return Err("Toiture d'attachement absente.".into());
            }
        }
        crate::murs::profil::verifier(self)?;
        crate::elements::modenature::verifier(self)?;
        for g in &self.quadrillages {
            if g.nom.trim().is_empty()
                || g.debut == g.fin
                || g.debut.iter().chain(&g.fin).any(|v| !v.is_finite())
            {
                return Err("Quadrillage non valide.".into());
            }
        }
        for a in &self.annotations {
            use documentation::{AnnotationForme as F, PointCote};
            if !self.vues.iter().any(|v| v.id == a.vue)
                || !a.hauteur.is_finite()
                || a.hauteur <= 0.0
            {
                return Err("Annotation : vue ou hauteur non valide.".into());
            }
            let point = |p: &[f64; 2]| p.iter().all(|x| x.is_finite());
            let cote = |p: &PointCote| match p {
                PointCote::Fixe { point: p } => point(p),
                PointCote::Mur { id, .. } => self.murs.iter().any(|m|&m.id==id) || self.assemblages.iter().any(|m|&m.id==id),
                // élément supprimé : la cote reste, affichée « référence perdue »
                PointCote::Arete { t, .. } => t.is_finite(),
            };
            let valide = match &a.forme {
                F::Texte { point: p, .. } => point(p),
                F::Etiquette { point:p,element } => point(p) && ids.iter().any(|id|id.as_str()==element),
                F::Ligne { debut, fin } => point(debut) && point(fin) && debut != fin,
                F::Zone { contour } => creation::contour_valide(contour).is_ok(),
                F::Polyligne { points, .. } | F::Spline { points, .. } => points.len() >= 2 && points.iter().all(point),
                F::Cercle { centre, rayon, .. } => point(centre) && rayon.is_finite() && *rayon > 0.0,
                F::Arc { points } => points.iter().all(point) && noyau::forme2d::arc_3_points(points[0].into(), points[1].into(), points[2].into()).is_some(),
                F::Cote {
                    debut,
                    fin,
                    decalage,
                } => cote(debut) && cote(fin) && decalage.is_finite(),
                F::CoteAngulaire { sommet, debut, fin, rayon, .. } => [sommet, debut, fin].into_iter().all(point) && rayon.is_finite() && *rayon > 0.0
                    && documentation::angle_branches((*sommet).into(), (*debut).into(), (*fin).into()).is_some(),
                F::CoteDiametre { centre, point: q } => point(centre) && point(q) && centre != q,
                F::Altimetrie { point: q, repere, decimales, .. } => point(q) && point(repere) && *decimales <= 4,
            };
            if !valide {
                return Err("Coordonnées d'annotation non valides.".into());
            }
            if let F::Polyligne { points, fermee, traits, courbures, .. } = &a.forme {
                let n = points.len() - 1 + usize::from(*fermee && points.len() > 2);
                // courbures : aucune, ou une par segment ; un tour complet n'est pas un arc
                if !courbures.is_empty() && courbures.len() != n {
                    return Err("Polyligne : une courbure par segment est attendue.".into());
                }
                if courbures.iter().any(|k| !k.is_finite() || k.abs() > 1e3) {
                    return Err("Polyligne : courbure de segment non valide.".into());
                }
                if courbures.iter().enumerate().any(|(i, k)| *k != 0.0 && points[i] == points[(i + 1) % points.len()]) {
                    return Err("Polyligne : un segment d'arc relie deux sommets distincts.".into());
                }
                if traits.len() > n {
                    return Err("Polyligne : plus de types de trait que de segments.".into());
                }
                if let Some(t) = traits.iter().find(|t| !t.is_empty() && !self.types_traits.iter().any(|x| &x.id == *t)) {
                    return Err(format!("Polyligne : type de trait « {t} » absent."));
                }
            }
            if let F::Spline { type_trait: t, .. } | F::Cercle { type_trait: t, .. } = &a.forme
                && !t.is_empty() && !self.types_traits.iter().any(|x| &x.id == t)
            {
                return Err(format!("Spline ou cercle : type de trait « {t} » absent."));
            }
            if let F::Polyligne { fermee, remplissage: Some(r), .. } = &a.forme {
                use crate::documentation::RemplissageContour;
                if !fermee {
                    return Err("Seule une polyligne fermée peut être remplie.".into());
                }
                match r {
                    RemplissageContour::Materiau { materiau, .. } if self.materiau(materiau).is_none() => return Err(format!("RemplissageContour : matériau « {materiau} » absent.")),
                    RemplissageContour::Motif { motif, arriere_plan, .. } => {
                        // premier plan et arrière-plan : aplat ou hachures du projet
                        for m in std::iter::once(motif).chain(arriere_plan.as_ref().map(|a| &a.motif)) {
                            if matches!(m, MotifCoupe::Vide | MotifCoupe::Isolation) { return Err("RemplissageContour : motif non valide.".into()); }
                            if m.nom_hachures().is_some() && self.definition_motif(m).is_none() { return Err(format!("RemplissageContour : motif « {} » absent.", m.libelle())); }
                        }
                    }
                    _ => {}
                }
            }
        }
        for f in &self.feuilles {
            if ![f.largeur, f.hauteur]
                .iter()
                .all(|x| x.is_finite() && *x > 0.0 && *x <= 5000.0)
            {
                return Err("Format de feuille non valide (maximum 5 m).".into());
            }
            for v in &f.vues {
                if !self.vues.iter().any(|x| x.id == v.vue)
                    || !v.echelle.is_finite()
                    || v.echelle <= 0.0
                    || v.position.iter().any(|x| !x.is_finite())
                {
                    return Err("Vue placée non valide.".into());
                }
            }
            for n in &f.nomenclatures {
                if !self.nomenclatures.iter().any(|x| x.id == n.nomenclature) || n.position.iter().any(|x| !x.is_finite()) {
                    return Err("Nomenclature placée non valide.".into());
                }
            }
            for c in &f.cartouches {
                if c.position.iter().any(|x| !x.is_finite()) || (!c.famille.is_empty() && c.famille != documentation::NOM_CARTOUCHE_STANDARD && documentation::famille_cartouche(self, &c.famille).is_none()) {
                    return Err(format!("Cartouche de la feuille {} non valide (position ou famille absente).", f.numero));
                }
            }
            for a in &f.annotations {
                let mut b = a.clone();
                let finie = b.points_mut().iter().all(|q| q.iter().all(|x| x.is_finite()));
                let rayon = match &a.forme { documentation::AnnotationForme::Cercle { rayon, .. } => rayon.is_finite() && *rayon > 0.0, _ => true };
                if !a.admise() || !finie || !rayon || !a.hauteur.is_finite() || a.hauteur <= 0.0 {
                    return Err(format!("Annotation de la feuille {} non valide.", f.numero));
                }
            }
        }
        Ok(())
    }
}
