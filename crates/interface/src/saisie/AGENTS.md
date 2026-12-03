# `interface/src/saisie/`

Rôle : interaction commune aux outils de la vue et aux éditeurs.

| Fichier | Contenu |
|---|---|
| `moteur_accrochage.rs` | moteur unique d'accrochage et de repérage des tracés 2D (projet, familles, plan de dessin actif en 3D) : `SourceAccrochage` (tracés, droites), `viser`, `viser_simple`, `peindre_marqueur`, distance tapée |
| `segments_vue.rs` | segments du dessin orthographique pour l’alignement et l’accrochage, cache invalidé avec la coupe |
| `accrochage.rs` | choix du point accroché, contraintes (Maj), marqueur, visée horizontale des placements et transformations (`point_tracage`) ; `AccrocheMur` et `marqueur` importés par `lib.rs` |
| `reperage.rs` | guides temporaires (repérage polaire, axe et perpendiculaire de la poignée saisie) |
| `saisie_trace.rs` | saisie clavier des points (distance, angle, coordonnées) |
| `pentes_vue.rs` | repères des arêtes, angle de pente éditable dans la vue et menu des talus |
| `cotes_murs.rs` | cotes temporaires de longueur orientées et d’écart entre faces parallèles lors de la sélection d’un mur |
| `saisie_plan.rs` | saisie en plan : création des murs, dalles et vues natives, aperçus, axes |
| `cycle.rs` | cycle de sélection commun projet et familles : candidats sous le curseur, présélection bleue, Tab, bulle |
| `candidats.rs` | candidats du projet (objets à 6 px par rayons, traits 2D, repères, limites ; dalles après les murs en plan) et application du clic |
| `visee.rs` | visée des éléments 2D d'une vue native (annotations, pièces, niveaux, limites) au trait, à `TOLERANCE` px ; prise par la fenêtre de sélection sur les traits |
| `selection.rs` | clic, rectangle, cadrage, sélecteur de type d'un élément seul |
| `selection_multiple.rs` | sélecteur de type de plusieurs éléments : un par sorte d'élément sélectionnée |
| `poignees_annotation.rs` | poignées des annotations du projet |

Dépendances typiques : `outils/dessiner/dessin_plan/` (tracé 2D), `zones/ruban/` (`Outil`), `outils/modeliser/bim/`, `socle/document_bim.rs`.

Vérifier : `cargo test -p interface --release`.
