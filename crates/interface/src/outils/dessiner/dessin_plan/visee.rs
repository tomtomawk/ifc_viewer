//! Source d'accrochage et visée de dessin en vue projet.
use super::*;

impl Application {
    /// Point retenu pour le curseur `c` : accrochage, sinon ortho (Maj) ou repérage
    /// polaire (tous les 15°) depuis le point précédent, sinon le point libre.
    pub(crate) fn point_dessin(
        &mut self,
        rect: egui::Rect,
        c: DVec2,
        maj: bool,
        temps: f64,
    ) -> (DVec2, Accroche) {
        // arc en attente de sa courbure : le curseur reste libre (point de passage, ou
        // côté du rayon tapé), sans repérage depuis le dernier point
        let precedent = self
            .dessin2d
            .trace
            .as_ref()
            .filter(|t| !t.attend_courbure())
            .and_then(Trace::precedent);
        self.point_dessin_depuis(rect, c, maj, temps, precedent)
    }

    pub(crate) fn point_dessin_depuis(
        &mut self,
        rect: egui::Rect,
        c: DVec2,
        maj: bool,
        temps: f64,
        precedent: Option<DVec2>,
    ) -> (DVec2, Accroche) {
        self.point_dessin_guide(rect, c, maj, temps, precedent, &[])
    }

    pub(crate) fn point_dessin_guide(
        &mut self,
        rect: egui::Rect,
        c: DVec2,
        maj: bool,
        temps: f64,
        precedent: Option<DVec2>,
        guides_locaux: &[(DVec2, DVec2)],
    ) -> (DVec2, Accroche) {
        use crate::saisie::moteur_accrochage::{Geometrie, Visee, viser};
        // tolérance : 12 pixels en mm du plan de la vue
        // (le plus grand des deux axes : en élévation, l'un est vu par la tranche)
        let ecran_1m = [DVec2::X, DVec2::Y].map(|v| self.vers_ecran(rect, c).zip(self.vers_ecran(rect, c + v * 1000.0)).map_or(0.0, |(a, b)| a.distance(b) as f64));
        let ecran_1m = ecran_1m[0].max(ecran_1m[1]);
        let tol = if ecran_1m > 1e-6 { crate::saisie::moteur_accrochage::TOLERANCE_PX * 1000.0 / ecran_1m } else { 200.0 };
        let source = Geometrie {
            geoms: self.geoms_trace(),
            droites: Vec::new(),
        };
        let mur = self.mode_mur_cote_ronde();
        let visee = Visee {
            tol,
            precedent,
            maj,
            temps,
            delai: self.options.delai_accrochage,
            angle_axes: self.angle_axes_plan(),
            trace_actif: self.dessin2d.trace.is_some(),
            guides_locaux,
            saisie: &self.dessin2d.saisie,
            facteur: modele::unite::unite().facteur(),
            pas: if mur.is_some() { 0.0 } else { 10.0 },
            rectangle_libre: mur == Some(OutilDessin::Rectangle),
        };
        viser(&mut self.dessin2d.reperage, &source, c, &visee)
    }

    fn mode_mur_cote_ronde(&self) -> Option<OutilDessin> {
        match self.usage_dessin() {
            Some((Usage::Mur, outil @ (OutilDessin::Ligne | OutilDessin::Rectangle))) => Some(outil),
            _ => None,
        }
    }

    /// Sur le clic de création, arrondit le tracé libre à partir de son dernier point.
    /// Les ancrages exacts (y compris les alignements sur une référence distante) et
    /// les valeurs tapées gardent leur point.
    pub(super) fn point_pose_dessin(&self) -> Option<DVec2> {
        let (point, accroche) = self.dessin2d.point?;
        if !self.dessin2d.saisie.is_empty()
            || !matches!(accroche, Accroche::Libre | Accroche::Polaire(_) | Accroche::Ortho)
        {
            return Some(point);
        }
        let debut = self.dessin2d.trace.as_ref().and_then(Trace::precedent);
        let (Some(debut), Some(outil)) = (debut, self.mode_mur_cote_ronde()) else {
            return Some(point);
        };
        if accroche == Accroche::Ortho && self.dessin2d.reperage.guides.iter().any(|(a, d)| {
            (point - *a).perp_dot(*d).abs() < 1e-6 && (debut - *a).perp_dot(*d).abs() > 1e-6
        }) {
            return Some(point);
        }
        Some(arrondir_pose_mur(debut, point, outil, self.angle_axes_plan()))
    }

    /// Géométries d'accrochage. Annotation : dessins de la vue et, en plan, murs (contours
    /// et axes), éléments horizontaux et quadrillages de son niveau. Mur : murs qui
    /// traversent le plan de tracé, éléments horizontaux, quadrillages et dessins de la
    /// vue en plan ouverte. Les silhouettes et contours coupés du dessin de la vue
    /// fournissent aussi les segments des autres objets.
    fn geoms_dessin(&mut self) -> Vec<Geom> {
        self.geoms_dessin_avec_mode(false)
    }

    pub(super) fn geoms_dessin_avec_mode(&mut self, selection: bool) -> Vec<Geom> {
        if let Some(g) = self.geoms_profil_mur() { return g; }
        let Some((usage, _)) = self.usage_dessin().or_else(||(self.poignee_axe.is_some() || self.glisse_milieu.is_some() || self.dessin2d.arc_glisse.is_some()).then_some((Usage::Mur,OutilDessin::Ligne))).or_else(|| (self.texte_annotation_actif() || self.niveau_vue_actif() || self.id_poignee_annotation().is_some()).then_some((Usage::Annotation, OutilDessin::Polyligne))) else { return Vec::new() };
        self.preparer_segments_accrochage();
        let vue = self.vue_native_id();
        let altitude = if let Some((id,_,_))=&self.dessin2d.arc_glisse {self.natif.as_ref().and_then(|(p,_)|p.trajectoire_justification(id)).map_or(0.0,|a|a.1)} else if self.poignee_axe.is_some() || self.glisse_milieu.is_some() {self.axe_selection().map_or(0.0,|a|a.3)} else {self.altitude_trace()};
        let exclu=self.poignee_axe.as_ref().map(|a|a.0.as_str()).or_else(||self.glisse_milieu.as_ref().map(|a|a.0.as_str())).or_else(||self.dessin2d.arc_glisse.as_ref().map(|a|a.0.as_str())).or_else(||self.id_poignee_annotation()).or_else(||self.dessin2d.edition_contour.as_ref().map(|e|e.id.as_str()));
        let visibilite = if selection {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            self.visible.hash(&mut h);
            self.affichage().hash(&mut h);
            h.finish()
        } else { 0 };
        let plan_coupe = if selection { self.plan_coupe().map(|p| p.to_array().map(f32::to_bits)) } else { None };
        let orientation = if selection { Some((self.camera.forward().to_array().map(f32::to_bits), self.camera.up().to_array().map(f32::to_bits))) } else { None };
        let niveau_poutre = if usage == Usage::Poutre {
            self.bim.poutre.niveau.clone().or_else(|| self.niveau_trace())
        } else {
            exclu.and_then(|id| self.natif.as_ref()?.0.barres.iter().find(|b| b.id == id).map(|b| b.niveau.clone()))
        };
        let cle = format!("{usage:?}|{}|{altitude}|{niveau_poutre:?}|{exclu:?}|{selection}|{visibilite}|{plan_coupe:?}|{orientation:?}", vue.as_deref().unwrap_or(""));
        if let Some((r, k, g)) = &self.dessin2d.geoms
            && *r == self.bim.revision && *k == cle {
                return g.clone();
            }
        let Some((p, _)) = &self.natif else { return Vec::new() };
        let plan = vue.as_ref().and_then(|id| p.vues.iter().find(|v| &v.id == id)).and_then(|v| match &v.genre {
            modele::GenreVue::Plan { niveau, .. } => Some(niveau.clone()),
            _ => None,
        });
        // origine du projet : point accrochable (segment de longueur nulle)
        let mut g = if selection { Vec::new() } else { vec![Geom::Segment([DVec2::ZERO, DVec2::ZERO])] };
        // dessins de la vue : toujours pour une annotation, en plan pour un mur
        if !selection && let Some(vue) = vue.as_ref().filter(|_| usage == Usage::Annotation || plan.is_some()) {
            for a in p.annotations.iter().filter(|a| &a.vue == vue && exclu != Some(a.id.as_str()) && self.dessin2d.edition_contour.as_ref().is_none_or(|e| e.id != a.id)) {
                if let Some(f) = a.forme.forme_2d() {
                    g.extend(f.geoms());
                }
            }
        }
        let modele = usage != Usage::Annotation || plan.is_some();
        if modele {
            let seg = |a: [f64; 2], b: [f64; 2]| Geom::Segment([DVec2::from_array(a), DVec2::from_array(b)]);
            let visible = |genre: &str, id: &str| !selection || self.scene.as_ref().and_then(|s| s.object_of.get(&modele::identifiants::id_natif(genre, id))).and_then(|i| self.visible.get(*i as usize)).copied().unwrap_or(false);
            let coupes = modele::murs::jonctions::coupes(p);
            let retenu = |m: &modele::Mur| match usage {
                Usage::Annotation => plan.as_ref() == Some(&m.niveau),
                _ => p.bas_haut(m).is_some_and(|(b, h)| altitude >= b - 0.1 && altitude <= h + 0.1),
            };
            // `exclu` : mur dont on déplace la poignée (et ses couches) ; sans poignée, aucun
            // mur n'est exclu (comparer deux `None` excluait tous les murs simples)
            let exclu_mur = |m: &modele::Mur| exclu.is_some_and(|e| e == m.id || m.assemblage.as_deref() == Some(e));
            for m in p.murs.iter().filter(|m| (selection || retenu(m)) && !exclu_mur(m) && visible("mur", &m.id)) {
                if let Some(c) = modele::murs::jonctions::contour(p, m, &coupes) {
                    for k in 0..4 {
                        g.push(seg(c[k], c[(k + 1) % 4]));
                    }
                }
                match m.axe {
                    modele::Axe::Droit { debut, fin } => if !selection { g.push(seg(debut, fin)); },
                    modele::Axe::Arc { debut, fin, centre, .. } => {
                        let o = DVec2::from_array(centre);
                        let (a, b) = (DVec2::from_array(debut), DVec2::from_array(fin));
                        let r = a.distance(o);
                        let a0 = (a - o).to_angle();
                        let direct = matches!(m.axe, modele::Axe::Arc { direct: true, .. });
                        let mut balayage = (b - o).to_angle() - a0;
                        balayage = if direct { balayage.rem_euclid(std::f64::consts::TAU) } else { -(-balayage).rem_euclid(std::f64::consts::TAU) };
                        // faces intérieure et extérieure (et leurs extrémités), en sélection
                        // comme en tracé ; l'axe en plus hors sélection
                        let e = p.type_mur(&m.type_mur).map_or(0.0, |t| t.epaisseur()) * 0.5;
                        if r > e && e > 0.0 {
                            for rayon in [r - e, r + e] { g.push(Geom::Arc { centre: o, rayon, depart: a0, balayage }); }
                            for angle in [a0, a0 + balayage] {
                                let d = DVec2::from_angle(angle);
                                g.push(Geom::Segment([o + d * (r - e), o + d * (r + e)]));
                            }
                        }
                        if !selection { g.push(Geom::Arc { centre: o, rayon: r, depart: a0, balayage }); }
                    }
                }
            }
            for d in p.dalles.iter().filter(|d| (usage != Usage::Annotation || plan.as_ref() == Some(&d.niveau)) && self.dessin2d.edition_contour.as_ref().is_none_or(|e| e.id != d.id) && visible("dalle", &d.id)) {
                for c in &d.contours {
                    for k in 0..c.len() {
                        g.push(seg(c[k], c[(k + 1) % c.len()]));
                    }
                }
            }
            if !selection && let Some(niveau) = &niveau_poutre {
                for b in p.barres.iter().filter(|b| b.genre == modele::GenreBarre::Poutre && &b.niveau == niveau && exclu != Some(b.id.as_str())) {
                    g.push(seg([b.debut[0], b.debut[1]], [b.fin[0], b.fin[1]]));
                }
            }
            for t in p.terrains.iter().filter(|t| exclu != Some(t.id.as_str()) && visible("terrain", &t.id)) {
                for i in 0..t.contour.len() {
                    let a = t.contour[i]; let b = t.contour[(i + 1) % t.contour.len()];
                    g.push(seg([a[0], a[1]], [b[0], b[1]]));
                }
            }
            for l in p.limites_propriete.iter().filter(|l| exclu != Some(l.id.as_str()) && visible("limite_propriete", &l.id)) {
                for i in 0..l.contour.len() { g.push(seg(l.contour[i], l.contour[(i + 1) % l.contour.len()])); }
            }
            for q in &p.quadrillages {
                g.push(seg(q.debut, q.fin));
            }
        }
        if let (Some(scene), Some((o, u, h))) = (&self.scene, self.repere_dessin()) {
            let mut exclus = exclu.map_or_else(HashSet::new, |id| crate::saisie::segments_vue::ids_exclus(p, |x| x == id));
            // En plan, garder les axes, faces et arcs exacts déjà collectés pour les murs.
            if plan.is_some() {
                exclus.extend(p.murs.iter().filter(|m| !selection || matches!(m.axe, modele::Axe::Arc { .. }))
                    .map(|m| modele::identifiants::id_natif("mur", &m.id)));
            }
            let point = |v: DVec3| {
                let v = (v + scene.origin) * 1000.0 - o;
                DVec2::new(v.dot(u), v.dot(h))
            };
            for segment in self.dessin2d.segments_vue.iter().flatten() {
                if segment.role != noyau::trace2d::Role::Annotation
                    && segment.element.is_none_or(|id| !exclus.contains(&id) && scene.model.parent.get(&id).is_none_or(|parent| !exclus.contains(parent))) {
                    g.push(Geom::Segment(segment.points.map(point)));
                }
            }
        }
        // Le fond de plan est visible : ses contours projetés participent aussi aux
        // accrochages, sans rendre ses éléments sélectionnables ou modifiables.
        if let Some(source)=vue.as_ref().and_then(|id|p.vues.iter().find(|v|&v.id==id)).and_then(|v|v.fond_plan.as_ref()).and_then(|id|p.vues.iter().find(|v|&v.id==id))
            && let Some(scene)=&self.scene {
                let point=|v:glam::DVec3| (v+scene.origin).truncate()*1000.0;
                for prim in self.primitives_fond_plan() {
                    match prim.forme {
                        noyau::trace2d::Forme::Segments(segments)=>for [a,b] in segments {g.push(Geom::Segment([point(a),point(b)]));},
                        noyau::trace2d::Forme::Polyligne{points,fermee}=>{
                            for w in points.windows(2) {g.push(Geom::Segment([point(w[0]),point(w[1])]));}
                            if fermee && points.len()>2 && let (Some(&dernier), Some(&premier)) = (points.last(), points.first()) {g.push(Geom::Segment([point(dernier),point(premier)]));}
                        },
                        _=>{}
                    }
                }
                for a in p.annotations.iter().filter(|a|a.vue==source.id && !source.elements_masques.contains(&a.id)) {
                    if let Some(f)=a.forme.forme_2d() {g.extend(f.geoms());}
                }
            }
        self.dessin2d.geoms = Some((self.bim.revision, cle, g.clone()));
        g
    }

    /// Source d'accrochage des vues du projet : géométrie de la vue, tracé en cours et
    /// contours en édition.
    fn geoms_trace(&mut self) -> Vec<Geom> {
        let mut geoms = self.geoms_dessin();
        // vue d'un motif de hachures : le cadre du carré (coins, milieux, bords)
        if let Some(c) = self.cadre_motif() {
            geoms.extend((0..4).map(|i| {
                Geom::Segment([DVec2::from_array(c[i]), DVec2::from_array(c[(i + 1) % 4])])
            }));
        }
        if let Some(t) = &self.dessin2d.trace {
            let k = t.courbures();
            geoms.extend(t.points.windows(2).enumerate().map(|(i, w)| {
                noyau::forme2d::geom_segment(w[0], w[1], k.get(i).copied().unwrap_or(0.0))
            }));
            if let [p] = t.points.as_slice() {
                geoms.push(Geom::Segment([*p, *p]));
            }
        }
        if let Some(e) = self.dessin2d.edition_contour.as_ref() {
            for ci in 0..self.dessin2d.dalle.len() {
                let fermee = e.fermee(ci);
                let n = self.dessin2d.dalle[ci].len();
                geoms.extend(
                    self.dessin2d
                        .segments_contour(ci, fermee)
                        .into_iter()
                        .enumerate()
                        .filter(|(i, _)| !e.glisse.is_some_and(|g| g.deplace_segment(ci, *i, (*i + 1) % n, n)))
                        .map(|(_, (a, b, k))| noyau::forme2d::geom_segment(a, b, k)),
                );
            }
        }
        geoms
    }

    /// Poignée glissée dans une vue presque horizontale (élévation, coupe, 3D rasante),
    /// où le plan horizontal de l'élément est vu par la tranche : point du rayon `r0` +
    /// t `dir` (mm) sur le plan vertical de la ligne de l'élément, rendu en plan. None si
    /// la vue est dans l'axe de l'élément.
    pub(crate) fn point_poignee_vertical(&self, r0: DVec3, dir: DVec3) -> Option<DVec2> {
        let (_, a, b, _, _) = self.axe_selection()?;
        let (a, b) = (DVec2::from_array(a), DVec2::from_array(b));
        let d = (b - a).try_normalize()?;
        let m = DVec3::new(-d.y, d.x, 0.0);
        let den = m.dot(dir);
        if den.abs() < 0.05 { return None; }
        let p = r0 + dir * (m.dot(a.extend(0.0) - r0) / den);
        Some(DVec2::new(p.x, p.y))
    }

    /// Poignée d’un mur ou d’une poutre : accrochages et cote depuis le point fixe.
    pub(crate) fn point_edition_axe(
        &mut self,
        ui: &egui::Ui,
        rect: egui::Rect,
        q: egui::Pos2,
        maj: bool,
        fixe: [f64; 2],
        axe: [[f64; 2]; 2],
    ) -> Option<[f64; 2]> {
        let c = self.depuis_ecran(rect, q)?;
        let fixe = DVec2::from_array(fixe);
        let mut trace = Trace::new(OutilDessin::Ligne);
        trace.points.push(fixe);
        self.dessin2d.trace = Some(trace);
        let [origine, appui] = axe.map(DVec2::from_array);
        let guides: Vec<_> =
            crate::saisie::reperage::axes_poignee(origine, appui - origine).collect();
        let point =
            self.point_dessin_guide(rect, c, maj, ui.input(|i| i.time), Some(fixe), &guides);
        self.dessin2d.curseur = Some(c);
        self.dessin2d.point = Some(point);
        if self.dessin2d.reperage.survol_accroche.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(50));
        }
        Some(point.0.to_array())
    }
}

fn arrondir_pose_mur(debut: DVec2, fin: DVec2, outil: OutilDessin, angle: f64) -> DVec2 {
    let v = fin - debut;
    let arrondir = |d: f64| {
        if d.abs() < 1.0 { d } else { (d.abs() / 10.0).round().max(1.0).copysign(d) * 10.0 }
    };
    if outil == OutilDessin::Rectangle {
        let u = DVec2::from_angle(angle);
        let v = DVec2::new(v.dot(u), v.dot(u.perp()));
        return debut + u.rotate(DVec2::new(arrondir(v.x), arrondir(v.y)));
    }
    v.try_normalize().map_or(fin, |direction| debut + direction * arrondir(v.length()))
}

#[cfg(test)]
mod tests_cotes_murs {
    use super::*;

    #[test]
    fn arrondi_au_clic_sur_la_longueur_ou_sur_les_deux_cotes() {
        let origine = DVec2::new(23.5, 194.2);
        let angle = 0.43;
        let u = DVec2::from_angle(angle);
        let visee = origine + u.rotate(DVec2::new(-1234.0, 856.0));
        let ligne = arrondir_pose_mur(origine, visee, OutilDessin::Ligne, angle);
        assert!((ligne.distance(origine) - 1500.0).abs() < 1e-9);
        assert!((ligne - origine).perp_dot(visee - origine).abs() < 1e-8);
        let rectangle = arrondir_pose_mur(origine, visee, OutilDessin::Rectangle, angle);
        assert!(rectangle.distance(origine + u.rotate(DVec2::new(-1230.0, 860.0))) < 1e-9);
    }
}
