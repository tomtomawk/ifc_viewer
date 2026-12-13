# Crate `moteur3d`

Rôle : vue 3D : rendu wgpu de la scène (`Renderer`), ciel physique, caméra, repère d'orientation des plans, sélection à l'écran par rectangle, shaders WGSL.

Dépendances internes autorisées : `noyau`, `modele`, `scene` (`maillage` en dev-dependency seulement). Interdit : `config`, `echanges`, `collaboration`, `pilote`, `interface`. `egui` et `wgpu` ne sont permis que dans cette crate et au-delà, via `eframe`.

## Où travailler

| Fichier (`src/`) | Contenu |
|---|---|
| `gpu.rs` | `Renderer`, `FrameParams`, passes, uploads, `paint`, `capture` |
| `ciel.rs` | ciel physique (passes de tables, `couleur_soleil`) ; panorama des nuages en volume (`preparer_nuages`, passe `fs_nuages` de `scene.wgsl`, recalculé quand le soleil ou le ciel changent) |
| `camera.rs` | `Camera` |
| `sources.rs` | Sources ponctuelles en candelas, sélection des huit plus influentes à la caméra pour les deux modes de rendu |
| `profondeur.rs` | matrices des passes pour wgpu : profondeur inversée de la vue (1 proche, 0 loin), directe des cartes d'ombres |
| `prepasse.rs` | pré-passe de profondeur de la vue (opaques sans découpe) avant ciel, herbe et faces |
| `profondeur_faces.rs` | copie de la profondeur des faces opaques (multiéchantillonnée) dans une texture lue par les traits et les reflets du verre |
| `apparences.rs` | images des apparences envoyées au GPU (`couches_images`) |
| `tuiles_motifs.rs` | masques périodiques des segments dessinés, en couches indexées par code de motif |
| `placement_surface.rs` | attributs GPU du placement partagé entre le motif de surface et l’apparence du matériau |
| `traceur.rs`, `traceur.wgsl` | lancer de rayons progressif (`Traceur`) : arbre englobant SAH, tracé de chemins en calcul (cartes de couleur, relief ou normales, découpe, rugosité, émission ; reflets des vitres calculés à chaque échantillon ; transparence d'un matériau valant pour la vitre entière, racine carrée par face), accumulation, image egui |
| `fond.rs` | couleur de fond des vues (seule source : projet, familles, captures) |
| `orientation_plan.rs` | repère d'orientation des plans (egui) |
| `selection_rectangle.rs` | sélection par rectangle (egui) |
| `scene.wgsl`, `commun.wgsl`, `ao.wgsl` | shaders, lus par `include_str!` ; `scene.wgsl` et `commun.wgsl` sont concaténés |

Profondeur de la vue inversée : effacer à `LOIN_INVERSE`, comparer avec `COMPARAISON_INVERSEE`. Aucun décalage de profondeur sur les faces. Chaque dessin (vue, fenêtre de vue) a deux passes : faces opaques, copie de leur profondeur (`profondeur_faces`), puis traits et transparents. Les traits ne passent pas par le test du matériel : `trait_cache` (`scene.wgsl`) compare leur profondeur, avancée par `avancer`, à celle des faces lue au centre du trait et prolongée par leur pente. Les annotations sont avancées par `avancer` et testées par le matériel.

Atlas du catalogue BIMluce : `placement.w > 1,5` signale un UV par sommet dans `placement.xy` (V vers le haut). Dans le traceur, les trois UV du triangle sont compactés en UNORM16×2 puis interpolés au point touché. Les autres placements contiennent une origine et une rotation. Les mipmaps pondèrent les couleurs par alpha avant application du masque de découpe.

Apparences (`scene.wgsl`) : `effet_apparence` reçoit une `Projection` ; les faces verticales courbes passent par `effet_courbe` (projections sur les plans verticaux des axes). Herbe : `fs_herbe` / `brin_herbe`, `couches_herbe` dans gpu.rs (4 couches en navigation, 12 à l’arrêt, uniforme g.echantillon.z) dessinées par instances, trois réseaux de cellules tournés (pas de rangs). Ciel : nuages selon `TypeNuages` (`g.ciel[1].w` = 1 + genre) ; cumulus et stratocumulus en volume (`nuages_volume`, lus dans le panorama `t_nuages` par `radiance_ciel`), altocumulus et cirrus en une couche plate, bruit à hachage entier, octaves tournées et effacées sous la taille du pixel (`fwidth` dans `fs_ciel`) ; fond de ciel tramé (pas de bandes en 8 bits).

En vue physique avec copie des opaques, `reflet_ecran` compare directement les profondeurs inversées et vérifie la distance à la surface après dichotomie. `couche_vitrage` compose en lumière linéaire sur la copie déjà exposée puis calcule la couleur et l’alpha sRGB par face pour une vitre fermée. La copie exclut les autres transparents.

Apparences : nombre libre (tampon de stockage, rang par sommet `upload_sommets`) ; `MAX_APPARENCES` (`noyau::constantes`) ne borne que l'ancien codage par alpha d'`upload_vertices`. Les tests `shader_*_valide` valident les shaders (naga) sans GPU. Le rendu lui-même ne se teste pas sans affichage. `paint` garde deux affichages (pleine résolution, résolution réduite de la navigation : 1,5 mégapixel au plus, agrandie avec filtrage) et ne redessine pas tant que `FrameParams` et la taille ne changent pas (`Affichage::image`) : toute méthode qui envoie des données au GPU oublie ces images. `gpu.rs` dépasse 600 lignes (`Renderer` à un seul `impl`) : ne pas l'agrandir. `TAILLE_OMBRES` vaut 2048 en wasm32 (4096 sur poste) : la mémoire GPU d'un onglet est comptée.

## Quand modifier ici

Rendu 3D, caméra, ciel, shaders, sélection à l'écran. La disposition de la fenêtre et l'appel de `Renderer` sont dans `interface/src/socle/viewport.rs`.

## Vérifier

```
cargo test -p moteur3d --release
cargo tree -p moteur3d   # aucune crate interne hors noyau, modele, scene (+ maillage en dev)
```
