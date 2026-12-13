# Modèle natif v0

Format d'édition du projet, source de vérité de l’éditeur. Un fichier Revit ou IFC est
**converti** vers ce modèle : ce qui est reconnu devient paramétrique, le reste devient un
**élément importé** (géométrie figée). Rien n'est jeté sans être compté.

Code : `crates/modele/src/` (types : `lib.rs`) et `crates/echanges/src/` (conversions : `depuis_rvt.rs`, `depuis_ifc.rs` ;
lecture de paramètres dans une géométrie : `geometrie.rs` ; rapport : `rapport.rs`).

```
bimedit --modele <fichier.rvt|.rfa|.ifc> [sortie.bem]
```

écrit le projet (`fichier.bem` par défaut), le rapport de conversion
(`fichier.rapport.md`) et affiche ce rapport.

Les projets utilisent l’extension `.bem` et les familles l’extension `.bef`.
Le contenu reste du JSON ; seules ces deux extensions sont lues. Le fichier
d’entrée d’un projet partagé conserve l’extension `.bimpartage`.

## Principes

Dans l'interface, **Début → Nouveau…** (Ctrl+N) crée un fichier `.bem`
nommé d'après le fichier choisi et l'ouvre dans une vue 3D vide, en conservant les
autres documents. Il utilise `Projet::nouveau` : en-tête v0, collections vides,
aucun niveau, type ou élément ajouté implicitement. **Sortie → Enregistrer**
(Ctrl+S) enregistre ce document. **Modéliser → Mur** crée des murs droits par deux
clics, avec un aperçu et une palette Propriétés dédiée. La phase, le sous-projet et la variante
se choisissent sur une ligne commune en tête du panneau Propriétés,
indépendamment de l’outil actif. Les trois listes restent
dans la largeur du panneau ; les noms longs sont abrégés et lisibles au survol. Chaque liste contient une entrée « + Ajouter » pour sa catégorie :
phase, sous-projet ou variante (nom et jeu). Cet ajout sélectionne la
nouvelle valeur et la conserve dans le document. Les noms vides et doublons sont
refusés. Ces choix s’appliquent aux prochaines créations. Dans la palette
Propriétés, un croquis du mur en perspective est placé à gauche. Deux traits de rappel
relient ses extrémités aux réglages à droite : niveau haut et décalage en haut,
niveau bas et décalage en dessous. La hauteur utile figure sous le dessin.
Les contrôles restent dans la largeur du panneau. La limite haute est un niveau ou une
hauteur libre (le décalage haut s'ajoute alors à cette hauteur). La hauteur
résultante doit être positive. L'aperçu utilise les mêmes contraintes que le mur
créé. L'épaisseur, l'implantation et le chaînage restent réglables. Un niveau 0 est créé si nécessaire et les types à une couche de
même épaisseur sont réutilisés. L'axe enregistré
reste la ligne médiane de l'épaisseur ; les variantes d'implantation décalent cet axe.
Les niveaux et murs droits natifs sont affichés par la chaîne de rendu commune,
avec sélection et propriétés, et peuvent être rouverts après enregistrement.
Les murs courbes, ouvertures et éléments importés sont également affichés. Les
références et les maillages sont validés avant remplacement du document ouvert.
Voir [EDITION.md](EDITION.md) pour les commandes, la documentation et les exports.

Un RVT déjà ouvert peut aussi être enregistré en v0 avec **Sortie → Enregistrer**
ou Ctrl+S. Une destination est demandée la première fois et mémorisée par document.
La conversion complète est effectuée en arrière-plan depuis le fichier source,
dont la taille et la date sont vérifiées par rapport à son ouverture. Elle utilise
les mêmes règles de reconnaissance et de conservation en éléments importés que
la conversion en ligne de commande. Le JSON est validé avant remplacement du fichier
de destination ; un rapport `.rapport.md` est écrit à côté. L'application
garde le RVT et ses vues ouverts, sans changer automatiquement de document (Début → Importer ouvre le document natif).

1. **Deux niveaux** : paramétrique (niveaux, murs, ouvertures, dalles) ou importé (maillage +
   catégorie + raison). Un élément paramétrique n'est retenu que si ses paramètres reproduisent
   sa géométrie lue à 5 % près en volume (`ECART_MAX`) ; sinon il redevient un élément importé,
   avec la raison.
2. **Traçabilité** : chaque élément garde son `origine` (source, ElementId Revit ou `#n` STEP,
   IfcGUID, classe). Les identifiants du modèle sont **stables** : même élément source, même
   identifiant d'une conversion à l'autre (hachage de l'UniqueId Revit ou du GlobalId IFC),
   ce qui permettra de comparer une réimportation à la précédente.
3. **Format** : JSON, en-tête `format` = `bimedit-modele` et `version` (0). Une version
   plus récente que celle du programme est refusée à la lecture ; toute évolution
   incompatible incrémente la version (migrations).
4. **Unités** : millimètres, repère du fichier source (Revit : origine interne ; IFC : repère
   du projet). Longueurs arrondies au micromètre.
5. **Échange** : l'IFC reste le format d'échange (import et export IFC4 tessellé). Pas d'écriture
   `.rvt`.

## Schéma

| Collection | Champs | Notes |
|---|---|---|
| `sources[]` | `id` (« s1 »), `fichier`, `format` (RVT, IFC), `octets`, `modifie` (s depuis 1970) | Fichiers d'origine |
| `phases[]`, `sous_projets[]` | Noms | Choix de création ; listes vides si absentes des anciens fichiers. À défaut : Projet et Sous-projet 1 au premier mur. Les listes Revit sont reprises lors de la conversion. |
| `variantes[]` | `id`, `nom`, `jeu` | Options Revit reprises à la conversion, distinguées par jeu ; une variante absente sur un mur désigne le modèle principal. |
| `profils[]` | `id`, `nom`, `document_famille` | Famille de catégorie `profil` (même JSON qu'un fichier `.bef`) ; la section est son contour fermé en plan (`section_profil` le désigne s'il y en a plusieurs), en mm. Contour fermé et non croisé. |
| `familles_cartouches[]` | `id`, `nom`, `largeur`, `hauteur` (mm papier), `document_famille` | Famille de catégorie `cartouche` ; seuls les éléments 2D de sa vue en plan sont rendus sur la feuille, en mm du papier depuis le coin inférieur gauche du cartouche. |
| `familles_etiquettes[]` | `id`, `nom`, `document_famille` | Famille de catégorie `etiquette_piece` ; seuls les éléments 2D de sa vue en plan sont rendus, en mm du papier autour du point de la pièce (textes centrés). |
| `familles_symboles[]`, `symboles` | Famille : `id`, `nom`, `document_famille` (catégorie `tete_niveau`, `tete_quadrillage`, `repere_coupe` ou `repere_elevation`) ; choix : `tete_niveau`, `tete_quadrillage`, `repere_coupe`, `repere_elevation` (identifiant d'une famille de cette catégorie ; absent : symbole standard du code) | Symboles d'annotation des vues : dessin 2D de la vue en plan de la famille, en mm du papier, posé dans un repère local (origine : bout du trait de niveau, bout de l'axe de quadrillage, chaque bout d'une ligne de coupe, milieu de la ligne d'une élévation ; x le long de l'élément ; y vers le haut de la vue ou vers la visée). Textes horizontaux dans la vue, point au milieu de leur hauteur, `alignement` de l'élément 2D (`gauche`, `centre` par défaut, `droite`). Champs : niveau `{nom}`, `{altitude}` (m) ; quadrillage `{nom}` ; coupe et élévation `{nom}`, `{numero}` (rang sur sa feuille), `{feuille}`, `{repere}` (« numero/feuille », « — » sans feuille). Repères de coupe et d'élévation dessinés dans les plans, donc sur les feuilles et à l'export. Une coupe ou une élévation prend le repère de son type de vue (`types_vues[].repere`), sinon celui du projet. Choix absent de `familles_symboles` ou d'une autre catégorie refusé |
| `gabarits_vues[]`, `gabarits_vue_affectes` | `id`, `nom`, `echelle`, `poche`, `phase`, `variante` ; correspondance vue → gabarit | Paramètres partagés, répercutés dans les vues et leurs contextes. La clé `3d` désigne la vue 3D par défaut ; ses valeurs conservées sont `echelle_vue_3d` et `poche_vue_3d`. |
| `terrains[]`, `types_terrains[]` | Terrain : `id`, `nom`, `contour` et `points` (cotes NGF), `type_terrain` ; type : `id`, `nom`, `epaisseur` (profondeur nominale), `materiau`, `couches[]` facultatives (`materiau`, `epaisseur`, `variable`) | Fond plat à la profondeur nominale sous le point le plus bas du terrain naturel, abaissé pour garder 1 m sous une fouille de terre-plein (profondeur effective, calculée). Couches de haut en bas : les fixes suivent la surface, la variable (une au plus, à défaut la dernière) comble jusqu'au fond ; celles qui la suivent reposent sur le fond |
| `niveaux[]` | `id`, `nom`, `altitude`, `origine` | Triés par altitude |
| `types_murs[]`, `types_dalles[]` | `id`, `nom`, `couches[]` (`materiau`, `epaisseur`, `fonction` : structure, isolation, finition, lame_air, autre, membrane — `lame_air` : couche vide, qui garde son épaisseur sans géométrie ni contour de coupe ; `membrane` : couche d'épaisseur 0 portant un matériau, sans géométrie ni contour de coupe ni mur d'assemblage (si toutes les couches sont des membranes, terre-plein seulement, elle est la surface du dessus), `plume` facultative 1 à 12), `couches_detaillees`, `sorte` (types d'éléments horizontaux : dalle, sol, plafond, toiture, terre_plein ; obligatoire pour un type d'élément horizontal : sans elle, le type n'apparaît dans aucun onglet ; les imports IFC et Revit la donnent d'après l'élément importé) | Murs : couches de l'extérieur vers l'intérieur ; dalles : du haut vers le bas. Épaisseur totale > 0, sauf type de terre-plein (0 admis) ; une membrane vaut exactement 0, les autres couches > 0. **Ajout (06/12/2026)** : valeur `membrane`, non lue par les versions antérieures. `couches_detaillees` = false : une couche de l'épaisseur totale (détail non lu) |
| `materiaux[]` | `nom`, `couleur` [r, g, b], `surface_fond_motif`, `surface_motif`, `surface_couleur`, `motif`, `coupe_couleur`, `coupe_fond`, `coupe_fond_motif` | Graphismes comme dans Revit, sans ombrage à part. Motifs de surface : premier plan (`surface_motif`, `surface_couleur`) et arrière-plan (`surface_fond_motif`, uni par défaut, de couleur `couleur` : couleur des faces, aussi celle du style Réaliste). Motifs de coupe : premier plan (`motif`, `coupe_couleur`) et arrière-plan (`coupe_fond_motif`, uni par défaut, `coupe_fond`, blanc par défaut). Motif : `diagonales`, `croisees`, `uni`, `vide` (premier plan : aucun), `isolation` (coupe : ligne d'isolant en boucles au milieu de la couche) ou `{"perso": "<nom>"}` (motif de hachures nommé). L'arrière-plan est uni ou hachuré. Champs facultatifs omis : valeurs par défaut |
| `motifs[]` | `nom`, `genre` (`dessin` : mm du papier, seul admis en coupe ; `modele` : mm réels ; absent : `dessin`), `lignes[]` (`angle` °, `pas`, `glissement`, `origine` [x, y], `tirets` : trait, blanc, trait… ; mm du papier ou réels selon le genre), `tuile` facultative (`cote` mm du papier, `divisions`, `segments` [[x, y], [x, y]] en nœuds de la grille, 240 divisions pour un motif tracé dans sa vue, un trait pouvant déborder du carré) | Motifs de hachures du projet (ceux du gabarit y sont copiés à sa création), comme les motifs de remplissage de Revit ; un motif de base modifié y est copié. Motifs de base : Diagonales, Croisées. Un motif dessiné garde sa `tuile` (carré répété) ; ses `lignes` en sont déduites exactement à la validation (`modele::motif_tuile`, une famille par segment) ; modifier les familles à la main retire la tuile |
| `plumes[]` | épaisseurs des plumes 1 à 12 (mm du papier) | Copiées du gabarit à la création du projet ; absentes : celles du code (`PLUMES`) : 0,05 · 0,07 · 0,09 · 0,13 · 0,18 · 0,25 · 0,35 · 0,50 · 0,70 · 1,00 · 0,025 · 0,04. Le contour de coupe d'une couche prend l'épaisseur de sa plume ; sans plume : 5 (0,35) pour une structure, 3 (0,18) pour une isolation, 2 (0,13) sinon. Plume réglable par couche dans l'éditeur de type de mur ; table éditable dans Début > Options > « Épaisseurs de traits… », enregistrée dans le projet |
| `placements_surface` | Identifiant d’élément → liste de placements avec `normale`, `distance` (mm), `origine` projetée (mm) et `angle` (radians) | Repère commun au motif de modèle et aux textures du matériau dans le plan de la face |
| `familles_materiaux[]` | `mots[]`, `couleur`, `motif`, `coupe_couleur`, `coupe_fond`, `coupe_fond_motif`, `surface_fond_motif`, `surface_motif`, `surface_couleur`, `apparence` (comme `materiaux[]` du gabarit) | Copiées du gabarit à la création : un matériau nommé absent du projet (import, nouveau type) prend la couleur et les motifs de la première famille dont un mot figure dans son nom ; aucune : couleur claire tirée du nom, hachures diagonales |
| `styles_categories` | catégorie → `{materiau, plume_coupe, type_trait_coupe, plume_projection, type_trait_projection}`, chaque champ facultatif ; catégories : `murs`, `dalles`, `sols`, `plafonds`, `toitures`, `terre_pleins`, `portes`, `fenetres`, `poteaux`, `poutres`, `escaliers`, `garde_corps`, `composants`, `terrain` | Styles d'objets. `materiau` (nom d'un matériau de `materiaux[]`) : matériau d'un élément sans matériau propre (couleur, motif de coupe, motif de surface). `plume_coupe` (1 à 12) : contour coupé, sauf couche à plume réglée ; `type_trait_coupe` (id de `types_traits[]`) : ses tirets. `plume_projection` (1 à 12) et `type_trait_projection` : lignes vues dans les dessins de vue, les feuilles et les exports. Copié du gabarit à la création ; matériau ou type inconnu, plume hors de 1 à 12 refusés. **Changement incompatible (23/11/2026)** : remplace `materiaux_categories`, sans conversion. |
| `types_vues[]` | `elevation`, `nom`, `aide`, `echelle`, `profondeur` (mm), `repere` (facultatif : famille `repere_coupe` ou `repere_elevation` de `familles_symboles` selon `elevation`) | Types de coupe et d'élévation, copiés du gabarit à la création ; absents : « Coupe » 1:100, 15 m et « Élévation » 1:100, 30 m |
| `assemblages[]` | `id`, `nom`, `type_mur`, `couches[]` (ids de murs), `origine` | Mur composé : **chaque couche est un mur** à part entière (type monocouche, niveaux, hauteur, phase, sous-projet propres), listées de l'extérieur vers l'intérieur. Une ouverture dont `mur` vaut l'id de l'assemblage traverse toutes ses couches |
| Fichier `.bef` | `format` (« famille-ouverture 3 »), `nom`, `largeur`, `hauteur`, `profondeur`, `famille` (comme `modele`) | Famille d'ouverture échangée entre projets (éditeur : « Enregistrer sous… », arborescence : « Charger une famille… ») |
| `escaliers[]` | `id`, `nom`, `niveau`, `niveau_haut` (facultatif), `decalage_bas`, `hauteur` (sans niveau d'arrivée), `trace` (axe [x, y], milieu de l'emmarchement), `largeur`, `hauteur_marche` (visée), `paillasse` (épaisseur verticale), `sous_face` (facultatif, `crantee` par défaut ou `lissee`) (`balance` facultatif : nombre de marches balancées de part et d'autre de chaque tournant, à la place des paliers) (`usage` facultatif : `logement_prive` par défaut, `partie_commune` ou `erp` ; escalier balancé : ligne de foulée à 0,50 m, en ERP 0,60 m, de la rive intérieure de chaque tournant, à mi-largeur si l'emmarchement est plus étroit que le double ; limites contrôlées) | Volées et paliers (un par sommet intermédiaire) ; contremarches = hauteur / hauteur visée arrondie |
| `barres[]` | `id`, `nom`, `genre` (poteau, poutre), `niveau`, `debut`, `fin` (mm, Z relatif au niveau), `type_barre` (obligatoire : `types_poteaux` ou `types_poutres` selon le genre), `rotation` (poteau), `sommet` (poteau, facultatif : `{niveau, decalage}`), `origine` (facultative : barre convertie d'un IFC) ; poutre : `justification` (gauche, axe, droite), `arase` (superieure, axe, inferieure), facultatifs | Section du type (profil ou rectangle), tournée de `rotation` pour un poteau. `sommet` : sommet attaché à un niveau, comme le haut d'un mur ; `fin[2]` est recalé après chaque commande (altitude du niveau + `decalage` − altitude du niveau de base) ; niveau absent ou `sommet` sur une poutre refusés ; absent : sommet libre à `fin[2]`. Poutre : la ligne tracée est sa face gauche, son axe ou sa face droite ; Z désigne son arase supérieure, son axe ou son arase inférieure ; `debut[2]` et `fin[2]` différents : poutre inclinée, section perpendiculaire à l'axe 3D (largeur horizontale), arase mesurée perpendiculairement à l'axe depuis la ligne des deux cotes, about libre perpendiculaire à l'axe ; about raccordé (onglet, T) : plan vertical commun aux deux poutres. Changement incompatible du 25/11/2026 : `largeur`, `hauteur` et `type_poutre` retirés de la barre, pas de migration |
| `pieces[]` | `id`, `nom`, `numero`, `niveau`, `point` [x, y] (mm), `contour` (calculé) ; facultatifs : `etiquette`, `donnees`, `origine` | `contour` : faces intérieures des murs autour de `point`, recalculé après chaque modification. `donnees` : données lues dans la source (import IFC : jeux de l'`IfcSpace`, dont `Pset_SpaceCommon` et `Qto_SpaceBaseQuantities`), même forme et mêmes vérifications que les champs `proprietes`, `materiau`, `couleur` d'`importes[]`, omis si vide ; lecture seule, réécrites à l'export IFC (sauf `Qto_SpaceBaseQuantities`, recalculé). `origine` : `IfcSpace` d'origine ; son GUID est repris à l'export. Une pièce copiée perd son `origine` |
| `types_poteaux[]`, `types_poutres[]` | `id`, `nom`, `profil` (famille de profil, facultatif), `largeur`, `hauteur`, `materiau` (facultatif) | Avec profil : contour de la famille mis à l'encombrement `largeur` × `hauteur` ; sans profil : section rectangulaire. Le gabarit en fournit (`types_poteaux`, `types_poutres`, `profil` désigné par le nom d'un profil du gabarit) |
| `garde_corps[]` | `id`, `nom`, `niveau`, `decalage` (au-dessus du niveau, ou de l'hôte), `trace`, `hauteur`, `remplissage` (barreaudage, plein, vitre), `type_garde_corps` (facultatif), `hote` (facultatif) : `{"genre": "escalier", "id", "cote": "gauche" ou "droite", "retrait"}`, `{"genre": "terrain", "id"}`, `{"genre": "dalle", "id"}` (dalle, sol ou terre-plein), `{"genre": "mur", "id"}` | Main courante, lisse, montants, remplissage. Élément indépendant ; la base suit l'hôte : nez de marche de la rive (horizontale sur un palier jusqu'à un giron de la volée suivante), terrain naturel, dessus de la dalle, haut du mur. Sur un escalier, le `trace` est recalculé depuis l'escalier (côté, retrait) après chaque commande. Remplace l'ancien champ `escalier` (non relu, sans migration) |
| `parametres_partages` | nom → valeur (mm) | Paramètres partagés du projet, repris par les familles qui les déclarent « partage » |
| `types_ouvertures[]` | `id`, `nom`, `genre` (porte, fenetre, libre), `largeur`, `hauteur`, `modele` (famille modélisée, obligatoire), `famille_nom`, `origine` | Toute porte, fenêtre ou ouverture libre est une famille de l'éditeur ; une ouverture libre est une famille de catégorie `ouverture` réduite à un vide qui coupe le mur. Une ouverture (`ouvertures[]`) a un `type_ouverture`, sauf une ouverture importée qui garde sa `representation`. Changement incompatible du 25/11/2026 : l'ancienne famille paramétrique de fenêtre (`famille`) et la menuiserie générique sans famille sont supprimées, pas de migration (les échantillons ont été convertis) |
| `murs[]` | `id`, `nom`, `type_mur`, `niveau`, `decalage_bas`, `haut`, `axe`, `origine`, `phase`, `sous_projet`, `variante` | `phase`, `sous_projet` et `variante` sont facultatifs (absents des anciens fichiers). `haut` : `{contrainte: libre, hauteur}` ou `{contrainte: niveau, niveau, decalage}` |
| `axe` | `{forme: droit, debut, fin}` ou `{forme: arc, debut, fin, centre, direct}` | Ligne médiane de l'épaisseur, en plan (x, y) |
| `ouvertures[]` | `id`, `nom`, `genre` (porte, fenetre, libre), `mur`, `type_ouverture`, `abscisse`, `largeur`, `hauteur`, `allege`, `representation`, `valeurs`, `retournee`, `inversee`, `origine` | Baie rectangulaire à travers le mur (ou vides de la famille du type) ; `abscisse` = milieu de la baie le long de l'axe ; `allege` au-dessus du niveau du mur ; `representation` = menuiserie lue (maillage) ; `valeurs` = paramètres d'occurrence de la famille (longueurs, oui/non) ; `materiaux` = paramètres matériau d'occurrence ; `retournee` / `inversee` = famille retournée (intérieur ↔ extérieur) / inversée (gauche ↔ droite) |
| `dalles[]` | `id`, `nom`, `sorte`, `type_dalle`, `niveau`, `decalage`, `contours`, `croquis`, `pentes`, `phase`, `sous_projet`, `variante`, `origine` | `sorte` : `dalle` (défaut, omis), `sol`, `plafond`, `toiture`, `terre_plein`. Terre-plein : `terrain` facultatif (id de `terrains[]`) : seul terrain calé et creusé ; omis : tous les terrains, le plus haut l'emporte là où ils se chevauchent ; `talus_dessus` vrai par défaut à la création (talus depuis l'arête haute). **Ajout (06/12/2026)** : champ `terrain`. `decalage` = dessus (dalle, sol), sous-face (plafond) ou dessus à l’égout (toiture) au-dessus du niveau ; `contours` en plan, pair-impair (trous) ; `pentes[c][k]` = pente en degrés de l'arête du sommet k au suivant du contour c, `null` sans pente (omis : élément plan) ; `croquis` facultatif sur un élément plan, une entrée par contour avec `points` et `courbures` (tangente du quart du balayage signé, 0 ou omis pour un trait droit). Son développement doit correspondre à `contours` |
| `positions_plan[]` | `nom`, `angle` (degrés, plan par rapport au nord du modèle) | Orientations enregistrées depuis le repère du plan (« Positions ») |
| `orientation_nord` | angle en radians par rapport à l'axe Y du projet | Orientation des points cardinaux ; 0 par défaut pour les anciens projets |
| `vues[]` | `id`, `nom`, `type_vue`, `echelle`, `niveau_detail` (`faible`, `moyen`, `eleve` ; absent : `moyen`), `genre` : `plan` (`niveau`, `coupe` mm au-dessus du niveau), `coupe` (`debut`, `fin`, `profondeur` mm, `elevation`), `camera` (`oeil`, `cible`, `champ`) ou `dessin` (sans autre champ) | Arborescence du projet ; une coupe ou une élévation regarde vers la gauche de sa ligne ; une vue de dessin ne montre aucun élément du modèle, seulement ses annotations (mm dans le plan de la vue, origine au centre) |
| `importes[]` | `id`, `nom`, `categorie`, `niveau`, `maillage`, `raison`, `origine` ; facultatifs : `proprietes`, `materiau`, `couleur` | `maillage` : `sommets` [x, y, z], `triangles` [i, j, k]. `proprietes[]` : jeux lus dans la source, `{nom, quantites, proprietes: [{nom, valeur, unite, logique}]}` (`quantites` vrai : jeu de quantités, omis sinon ; `valeur` en texte ; `unite` facultative, unités SI de base : m, m², m³, kg ; `logique` facultatif : `"booleen"` (IFC `IfcBoolean`, `valeur` « Vrai » ou « Faux ») ou `"logique"` (`IfcLogical`, « Vrai », « Faux » ou « Inconnu »), réécrit typé à l'export IFC, omis pour un texte ou un nombre). `materiau` : nom (plusieurs matériaux joints par « \| »). `couleur` : [r, g, b, a] de 0 à 255. `type_predefini` : `PredefinedType` lu d'une source IFC4 (valeur d'énumération sans points, `NOTDEFINED` omis ; pas lu d'IFC2X3 ni d'IFC4X3, dont les énumérations diffèrent), réécrit à l'export quand la classe d'origine est conservée. Champs omis quand ils sont vides ; vérifiés par `Projet::verifier` : noms de jeux non vides et uniques, noms de propriétés non vides et uniques dans leur jeu, unité non vide si présente, valeur numérique finie, quantités numériques positives ou nulles, valeur admise par `logique` et pas de `logique` dans un jeu de quantités, matériau non vide |
| `ignores` | catégorie → nombre | Éléments sans géométrie ou hors périmètre (pièces, quadrillages, espaces, ouvertures IFC vides, éléments 2D) |

Volumes déduits des paramètres (validation) : mur = longueur d'axe × épaisseur du type ×
hauteur − baies (bornées à la hauteur du mur) ; dalle = aire des contours × épaisseur du type (en pente : épaisseur normale aux versants, intégrée sur chaque versant).

## Murs composés (assemblages)

Contrairement à Revit, une couche n'est pas une tranche d'un mur unique : c'est un mur.
Un assemblage regroupe ces murs pour les tracer, les sélectionner et les percer
ensemble ; chacun garde ses propres contraintes (isolant monté jusqu'à l'acrotère,
doublage d'une autre phase…). Conventions :

- **Côté extérieur** : à gauche de l'axe parcouru du début vers la fin (normale
  (−dy, dx)), comme un mur Revit tracé dans le sens horaire.
- **Tracé** (outil Mur avec un type à plusieurs couches) : un mur par couche, axes
  décalés depuis la ligne tracée selon l'implantation (axe, face extérieure, face
  intérieure, axe de la première couche de structure). L'assemblage prend l'identifiant
  que le mur aurait eu.
- **Dissocier** : la couche quitte l'assemblage et reste un mur indépendant, en place.
  **Associer** : un mur droit du même niveau rejoint un assemblage, rangé selon sa
  position le long de la normale.
- **Type** : le type composé reste celui de l'assemblage ; le modifier n'affecte que les
  prochains tracés (les murs déjà tracés gardent leurs couches).
- **Volume** : celui de chaque couche, baies de son assemblage déduites.

## Éléments horizontaux natifs (dalle, sol, plafond, toiture)

Un seul élément, quatre sortes qui ne diffèrent que par leur nom, leurs types et leur
référence d'altitude : dessus pour la dalle et le sol, sous-face pour le plafond
(hauteur sous plafond), et ligne d’égout sur le dessus pour la toiture. Type choisi dans le sélecteur de type (onglet par
sorte, types du projet `types_dalles` rangés par leur `sorte`, couches du haut vers le bas ;
sans type de cette sorte, le type par défaut du code, enregistré au premier élément),
niveau et décalage dans Propriétés. Modifier, Dupliquer et « + Nouveau type… » ouvrent
l'éditeur des types de murs. Le gabarit fournit les types d'un nouveau projet
seulement (`Projet::depuis_gabarit`). Contour par sommets
(recliquer le premier ou Entrée pour fermer, Retour arrière enlève le dernier) ou
rectangle par deux coins dans les axes du plan ; accrochage aux extrémités, milieux et
angles des murs (contours raccordés) et aux sommets des dalles. Contour validé : au
moins trois sommets, 0,01 m² au moins, pas d'arête qui en croise une autre, orienté
dans le sens trigonométrique. Affichage : une partie par couche (couleur du matériau),
poché par couche en coupe. Classes IFC de la scène : `IfcSlab` (dalle), `IfcCovering`
(sol, plafond), `IfcRoof` (toiture) ; familles de l'arborescence : Sols, Plafonds, Toits.

La table `attaches_toitures` associe un identifiant de mur ou d’assemblage à un
tableau non vide d’identifiants de toitures distinctes. Le format antérieur utilisait
une chaîne pour une seule toiture. Il n’y a pas de migration. La cote des toitures
déjà saisies est désormais interprétée à l’égout.

La table `profils_murs` associe un mur indépendant ou un assemblage à son profil
d'élévation `{ "contours": [[[s, z], …], …] }` (mm) : `s` le long de l'axe du mur de
référence (le mur, ou la première couche de l'assemblage) depuis son début, `z`
au-dessus de sa base. Le premier contour est l'extérieur, les suivants des vides à
l'intérieur ; contours simples. Mur droit seulement. Le volume du mur est son prisme en
plan (jonctions comprises) coupé par le profil ; un mur à profil ignore
`attaches_toitures`. Champ absent : rectangle base-haut. Ajout compatible (champ
facultatif).

`modenatures` et `types_modenatures` : profilés de mur (bandeau, corniche,
soubassement en relief ; engravure en creux). Type : `nom`, `creux`, `profil`
(identifiant d'un profil du projet, sinon rectangle `largeur` × `hauteur`), `materiau`,
`decalage` (depuis la face, vers l'extérieur du mur), `retrait` (aux deux bouts).
Occurrence : `mur` (mur indépendant ou assemblage), `type_modenature`, `interieur`
(face de la dernière couche, sinon de la première), `hauteur` de l'origine de la
section depuis la base (ou depuis le haut si `depuis_haut`), `debut` et `fin` le long
de la face (absents : bouts du mur ; sur une face droite, négatif ou au-delà de la
longueur : prolongé hors du mur ; sur une face courbe, borné au mur). Deux profilés de
même nature (relief ou creux) sur faces droites dont une extrémité coïncide en plan et
en altitude (à 2 mm près) sont coupés en onglet sur le plan vertical bissecteur, sans
retrait à cette extrémité (angle de moins de ~23° : coupe droite). Section : `x` perpendiculaire à la face (vers
l'extérieur pour un relief, dans le mur pour un creux), `y` vers le haut. Un relief est
un élément à part (`IfcBuildingElementProxy` à l'export) ; un creux est retiré du volume
des couches qu'il traverse. Ajout compatible (champs facultatifs).

### Pente par arête

Comme une toiture par tracé de Revit : une arête qui « définit la pente » porte un
versant qui monte de son arête vers l'intérieur du contour, avec sa pente en degrés ;
la surface est le plus bas des versants (croupes, noues, faîtages à leurs
intersections). Une arête sans pente ne porte rien : deux versants opposés et deux
pignons font une toiture à deux pans ; aucune arête en pente, un élément plan.

- Création : outil Toiture, case « Toutes les arêtes la définissent » et pente (défaut
  35°) ; décochée, toiture plate.
- Modification (toiture, plafond rampant) : liste des arêtes dans Propriétés (case et
  pente), ou clic sur les repères des arêtes dans la vue quand l'élément est
  sélectionné (triangle plein : arête en pente ; rond : sans pente). Cliquer la
  valeur en degrés pour la saisir, puis valider avec Entrée, ou la faire glisser.
- Couches : épaisseur normale aux versants (verticale : épaisseur / cos pente), empilées
  vers le bas depuis le dessus à l’égout pour la toiture, vers le haut depuis la
  sous-face pour le plafond. Coupe d’égout verticale. Une couche de coupe par versant.
- Contour convexe : enveloppe des plans par arête. Contour concave (L, T) :
  squelette droit pour une pente uniforme sur toutes les arêtes ; les autres
  combinaisons sont refusées explicitement (voir EDITION.md).

## Gabarit

Matériaux (couleur et motif de coupe par mot du nom), types de murs, types d'éléments
horizontaux et types de coupes / élévations viennent d'un gabarit JSON, pas du code.
Le gabarit par défaut est `gabarits/defaut.gabarit.json` (embarqué dans l'exécutable).
Début > Options : choisir un autre fichier (`.gabarit.json`, mémorisé dans les options),
revenir au défaut, ou enregistrer une copie pour en faire un gabarit d'agence.

```json
{
 "format": "bimedit.gabarit", "version": 1, "nom": "Agence",
 "materiaux": [{"mots": ["béton"], "couleur": [176, 176, 170], "motif": "diagonales"}],
 "types_murs": [{"nom": "Voile BA 200", "couches": [{"materiau": "Béton armé", "epaisseur": 200.0, "fonction": "structure"}]}],
 "types_surfaces": [{"sorte": "toiture", "nom": "Bac acier", "couches": [{"materiau": "Bac acier", "epaisseur": 40.0}]}],
 "types_vues": [{"elevation": false, "nom": "Coupe de bâtiment", "aide": "", "echelle": 100.0, "profondeur": 15000.0}]
}
```

Motifs : `diagonales`, `croisees`, `uni`, `vide`. Il faut au moins un type de coupe et un
type d'élévation. `niveaux` (`nom`, `altitude` en mm) : niveaux d'un nouveau projet (RDC
à 0 dans le gabarit par défaut). Les familles de `materiaux` acceptent aussi
`surface_fond_motif`, `surface_motif`, `surface_couleur`, `coupe_couleur`, `coupe_fond`,
`coupe_fond_motif`, et `apparence` (même forme que l'apparence d'un matériau du projet :
`herbe`, `rugosite`, `textures`…) donnée aux matériaux créés d'après la famille ; une
texture `gabarit:textures/<fichier>` désigne une texture livrée avec le logiciel
(`gabarits/textures`, embarquée). Le gabarit par défaut donne des brins d'herbe de 60 mm et
la texture de pelouse à « Terre naturelle » et « Pelouse / gazon / herbe », la texture de
feuilles de chêne découpée (masque, relief) à « Feuillage », de rameaux de conifère à
« Aiguilles » et d'écorce de chêne (couleur, normales, relief, occlusion) à « Écorce » ; la
géométrie de rendu d'un végétal (cartes de feuillage courbes, presque horizontales ou
verticales, branches et rameaux), dans un projet sans matériau « Feuillage », « Aiguilles »
(conifères) ou « Écorce », prend le matériau par défaut du code de ce nom. Un matériau déjà enregistré dans un projet garde son apparence.
La porte intérieure du gabarit montre en plan le vantail ouvert (contour sans fond) et son
débattement en pointillés (segment de polyligne courbe, type `trait-pointilles`) ; le
vantail fermé et la quincaillerie sont cachés en plan (`visibilite.plan`). `motifs` : motifs de hachures proposés (Diagonales serrées,
Horizontales, Béton, Brique, Bois (fil), Terre dans le gabarit par défaut).

Motifs de hachures : branche « Motifs de hachures » de l'arborescence (aperçu, clic : propriétés, double-clic : redessiner ; menu : Redessiner, Dupliquer, Supprimer ou Rétablir ; Dessiner un motif…, Nouveau). Propriétés du motif : nom (renommer met à jour les matériaux), genre (Dessin : taille papier, même densité à toute échelle ; Modèle : taille réelle, carrelage, bardage ; changer de genre multiplie ou divise les mesures par 100 pour garder l'aspect au 1:100 ; un motif de coupe reste de dessin), familles de traits (angle, pas, glissement, origine, tirets) et aperçu de 3 × 3 cm du papier. En 3D, les motifs de
surface sont tracés avec toutes leurs familles (16 par motif, 96 par scène au plus), glissements et tirets (deux paires trait / blanc au plus). Un nouveau projet reprend les types de murs du gabarit ; ensuite, le sélecteur de type
de mur ne propose que les types du projet (le gabarit n'est plus relu).

## Jonctions et édition des murs

- Angle (L) en onglet entre murs de même épaisseur ; entre épaisseurs différentes,
  bout à bout (pas d'onglet) : le plus épais va jusqu'à la face extérieure de l'autre,
  qui s'arrête sur sa face, noyau prolongé jusqu'à son noyau (comme une arrivée en T).
  Arrivée (T) arrêtée sur la face du mur traversé, deux murs alignés
  bout à bout continus : un troisième mur au même nœud s'arrête sur leur face.
- Angle en L (même épaisseur) joint par les noyaux : les noyaux (couches porteuses) se coupent en onglet
  sur leurs propres faces ; chaque autre couche rejoint, sur l'autre mur, la ligne située
  à la même profondeur depuis le noyau (côté intérieur ou extérieur de l'angle) : à
  composition égale, onglet couche à couche ; à compositions différentes, noyaux alignés
  et finitions qui s'enveloppent.
- Jonction des noyaux (comme Revit) : à une arrivée en T, les couches porteuses
  (fonction structure) du mur arrivant vont jusqu'à la face du noyau du mur rejoint ; ses
  couches de finition s'arrêtent sur sa face, et celles du mur rejoint sont interrompues
  au passage. En coupe, le trait commun à deux éléments du même matériau disparaît, même
  partiel (trait court posé sur un trait long).
- Arêtes : celles des éléments d'un même matériau sont calculées ensemble ; là où deux
  éléments se touchent (faces collées), les faces qui se prolongent ne portent pas
  d'arête. Les angles réels restent, et deux matériaux différents gardent leur limite.
- Mur ou assemblage sélectionné : axe en tireté et poignées à ses extrémités ; glisser
  une poignée (accrochages du tracé, Maj : orthogonal) déplace l'extrémité ; les couches
  d'un assemblage gardent leur écart à l'axe.

## Vues et arborescence

Un projet natif a une arborescence comme un fichier Revit : vue 3D, plans d'étage,
coupes (enregistrés dans `vues`), types de murs et de sols, matériaux. Onglet
Documenter : **Vue en plan** (un bouton Créer par niveau, hauteur du plan de coupe ;
la vue s'ouvre) et **Coupe / élévation** : un seul outil, le sélecteur de type propose
les coupes (de bâtiment, de mur, de détail) et les élévations (extérieure, intérieure),
chacune avec son échelle et sa profondeur. Deux clics dans un plan ; la vue regarde
vers la gauche de la ligne. Une coupe tranche le modèle par le plan vertical de sa
ligne (poché par couche) ; une élévation montre le modèle depuis sa ligne, sans
poché. Le modèle est limité à la profondeur et à la longueur de la ligne. Repères
dans les plans (coupe : trait mixte et têtes ; élévation : cercle et flèche).
Propriétés d'une vue ouverte : nom, échelle, hauteur de coupe (plan) ou profondeur,
Retourner, Supprimer la vue. **Vue de dessin** (groupe Vues) crée une vue 2D au
1:50 (« Dessin n », branche « Vues de dessin » de l'arborescence) qui ne montre aucun
élément du modèle : on y trace traits, textes, cotes, zones avec les outils
d'annotation, et on les modifie par le ruban Modifier (déplacer, copier, supprimer…).
Elle se place sur une feuille comme les autres vues ; elle ne se retourne pas.

## Jonctions

Calculées à l'affichage à partir des axes (rien n'est enregistré ; `modele/jonctions.rs`),
pour les murs droits superposés en hauteur, un assemblage comptant pour un seul mur :

- **Angle (L)** : deux extrémités proches de l'intersection des axes (à l'épaisseur des
  deux murs près) sont coupées en onglet, par la droite qui joint les intersections des
  faces intérieures et des faces extérieures. Toutes les couches d'un assemblage
  prennent la même coupe : deux assemblages de même composition, tracés dans le même
  sens, se raccordent couche à couche.
- **Arrivée (T)** : une extrémité proche d'un mur, loin de ses bouts, s'arrête sur sa
  face (toutes les couches de l'arrivant).
- Les croisements et raccords multiples/courbes sont complétés par soustraction
  volumétrique selon la priorité des couches (voir EDITION.md).
- En coupe, le trait commun à deux couches du même matériau est retiré (régions
  fondues, comme le nettoyage des jonctions de Revit).

## Conversion depuis Revit

Uniquement à partir des données déjà décodées par `rvt::maquette` (aucune lecture nouvelle du
format en v0).

| Élément | Paramètres | Limites |
|---|---|---|
| Niveaux | nom, altitude | |
| Murs `SWall`, `ArcWall` | type (épaisseur), niveau de base, décalage, niveau haut et décalage (ou hauteur libre), axe | Le tracé lu donne la droite ou le cercle porteur, pas les extrémités : extrémités et ligne médiane viennent de la géométrie projetée sur ce tracé (indépendant de la ligne d'implantation). Aux angles, la géométrie inclut la jonction. Couches du type lues (épaisseur et matériau, ordre extérieur → intérieur) |
| Portes, fenêtres hébergées par un mur converti | largeur et hauteur du type, abscisse et allège du point d'insertion | Cotes du type ≠ réservation découpée dans le mur ; sans cotes de type : encombrement de la famille |
| Sols, plafonds prismatiques | contour du dessus, épaisseur du type, décalage | Sols en pente : importés |
| Murs-rideaux, toits, escaliers, garde-corps, terrain, autres familles, formes d'un `.rfa` | — | Importés |
| Plans d'étage | niveau, hauteur du plan de coupe (plage de vue), nom, type, échelle | Orientation d'un plan pivoté non reprise (plan au nord du modèle, compté dans le rapport) |
| Coupes, élévations verticales cadrées | ligne dans le plan proche du cadrage, sur sa largeur ; profondeur du cadrage (limite de vue), sinon 50 m ; même côté de regard | Coupes inclinées ou sans cadrage, vues 3D, plafonds, dessin, légendes, nomenclatures : ignorées (comptées) ; éléments 2D (cotes, textes) non repris |
| Nomenclatures | nom, catégorie (Sols → Dalle, Toits → Toiture, Plafonds → Plafond, Poteaux, Ossature → Poutres, sinon le nom Revit), détail ou regroupement par type, champs que le modèle natif calcule (type, niveau, nombre, longueur, hauteur, largeur, épaisseur, surface, volume) | Autres champs (paramètres partagés, formules, marques…), filtres et tris : comptés non repris ; nomenclatures de clés ignorées |
| Feuilles | numéro, nom, format (étendue du cartouche, sinon A1), vues placées converties à la même position et la même échelle, jeu « Plans » | Le cartouche Revit n'est pas repris (cartouche natif standard posé en bas à droite) ; une vue placée non convertie est comptée dans le rapport |

Dans un document de famille de fenêtre ou de porte, le mur hôte du gabarit est percé par le
vide de la famille, pas par une instance : son écart de volume le laisse importé.

## Liens IFC

`liens[]` (absent si vide) : fichiers IFC affichés dans le projet en lecture seule. Le
fichier n'est pas copié ; aucune entité liée n'entre dans les autres collections.

| Champ | Contenu |
|---|---|
| `id` | identifiant unique dans le projet (comme tout élément) |
| `nom` | nom affiché (nom du fichier à l'insertion) |
| `chemin` | chemin absolu du fichier `.ifc` (non vide) |
| `decalage` | `[x, y, z]` en mm, appliqué après la rotation ; défaut `[0, 0, 0]` |
| `rotation` | degrés autour de Z, sens trigonométrique, autour de l'origine du fichier lié ; défaut 0 |
| `visible` | défaut `true` |

Champ inconnu refusé ; `decalage` et `rotation` doivent être finis. Créé ou remplacé par
la commande `{"action":"lien","lien":{…}}` (identifiant vide : création), retiré par
`supprimer`. Collection partagée en collaboration (politique `Identifiee`).

## Conversion depuis IFC

| Élément | Paramètres | Limites |
|---|---|---|
| `IfcBuildingStorey` | nom, élévation | |
| `IfcWall`, `IfcWallStandardCase`, `IfcWallElementedCase` | axe (représentation `Axis` : droite ou arc ; sinon plus longue arête horizontale), ligne médiane, base et hauteur lues dans la géométrie, couches de `IfcMaterialLayerSet(Usage)` du mur ou de son type | Axe en polyligne : importé. Ordre des couches = ordre du fichier. Axe `Axis` droit et `IfcMaterialLayerSetUsage` (AXIS2, POSITIVE ou NEGATIVE) : assemblage, un mur par couche (axe retourné en POSITIVE pour avoir la première couche à gauche) |
| `IfcOpeningElement` (via `IfcRelVoidsElement`) | encombrement borné au mur ; genre selon `IfcRelFillsElement` (`IfcDoor`, `IfcWindow`) | Ouvertures non rectangulaires : approchées par leur encombrement |
| `IfcSlab` prismatique | contour du dessus, couches | Dalles en pente : importées |
| `IfcColumn`, `IfcBeam` (et `…StandardCase`) | barre (`barres[]`) : un seul `IfcExtrudedAreaSolid` d'un `IfcRectangleProfileDef` dans la représentation `Body`, sans ouverture ; poteau : extrusion verticale, section `XDim` × `YDim`, `rotation` = direction de `XDim` ; poutre : extrusion horizontale, axe au milieu de la section, côté horizontal = largeur, côté vertical = hauteur ; type rectangulaire de ces dimensions repris ou créé (« Poteau 30 × 40 cm ») | Autre forme, poteau non vertical, poutre inclinée ou section tournée autour de son axe : importés avec la raison. Jeux de propriétés, matériau et couleur d'une barre convertie non gardés |
| `IfcSpace` | pièce (`pieces[]`) : numéro = `Name`, nom = `LongName` (sinon `Name`), niveau de l'étage, point = point intérieur de l'emprise au sol (faces du dessous de la géométrie, le plus loin du bord), contour détecté sur les murs convertis ; jeux et origine gardés | Sans niveau, sans contour, ou aire du contour à plus de 5 % de l'emprise ou de `NetFloorArea` : élément importé (bleu transparent si la source n'a pas de couleur), avec la raison |
| Autres produits avec géométrie | — | Importés, catégorie = classe IFC ; jeux de propriétés et de quantités, matériaux et couleur gardés (`proprietes`, `materiau`, `couleur`) |

## Mesure (rapport)

Le rapport donne : part d'éléments paramétriques par catégorie ; pour les murs et les dalles
reconnus, l'écart de volume entre paramètres et géométrie lue (répartition ≤ 1 %, ≤ 5 %,
> 5 %, médiane, écart global) et les plus forts écarts ; les raisons des imports ; les
éléments non convertis.

Tests sur des fichiers hors dépôt (sautés s'ils sont absents) : `cargo test --release
depuis_rvt -- --nocapture` convertit `Projet1.rvt` et `Kerreut 2025.rvt` (copies dans
`fichiers` du dossier `RVT_ESSAIS`, par défaut `C:\Users\theba\Projets code\Decodage RVT`), écrit leurs rapports dans `exports/` ; `RVT_FAMILLES=<dossier>` convertit
chaque `.rfa` du dossier.

## Hors v0 (prochaines itérations)

- Revit : contours d'esquisse des sols, extrémités du
  tracé des murs, ligne d'implantation, cotes de réservation des familles.
- Jonctions : choix explicite onglet / aboutement et profils de murs arbitraires.
  Les croisements, priorités de couches et attaches aux toitures sont disponibles.
- Assemblages courbes à la conversion (arc Revit ou IFC) et fonction des couches
  Revit (structure, isolation…). La mise à jour depuis un type natif est disponible.
- Toits concaves à pentes différentes ; escaliers et garde-corps paramétriques ;
  familles paramétriques (portes, fenêtres) à la place des maillages de menuiserie.
- Export de géométrie IFC paramétrique plus riche que les corps tessellés actuels.
- Maillages des éléments importés dans un fichier binaire à côté du JSON (taille).

## Édition et documentation additionnelles

Une feuille porte aussi des nomenclatures posées (`nomenclatures[]` : `nomenclature`,
`position` du coin haut gauche du tableau, mm du papier).
Ses cartouches sont listés dans `cartouches[]` : `famille` (nom d'une famille de
`familles_cartouches[]` ; absent ou vide : cartouche standard) et `position` du coin bas
gauche (mm du papier) ; liste absente : aucun cartouche. Une famille inconnue ou une
position non finie est refusée.
**Changement incompatible (23/11/2026)** : la table `cartouches_feuilles` du projet et
les champs `position_cartouche` et `sans_cartouche` des feuilles sont supprimés, sans
conversion ; une feuille enregistrée avant n'a plus de cartouche, à reposer par Annoter
→ Cartouche.
`annotations[]` porte le dessin de la feuille en mm du papier (origine en bas à
gauche) : `hauteur` des textes (3,5 mm par défaut) et une forme d'annotation
(`forme` : `texte`, `ligne`, `polyligne`, `spline`, `cercle`, `arc`, `zone`, mêmes
champs que les annotations de vue) ; les textes remplissent `{projet}`, `{feuille}`,
`{numero}`. Les cotes et étiquettes sont refusées sur une feuille, comme un point non
fini, un rayon nul ou une hauteur nulle.
Les feuilles appartiennent à un jeu (`jeu`, « Plans » par défaut, y compris pour les
fichiers antérieurs) ; les feuilles d'un jeu se suivent dans l'ordre de `feuilles[]`.
Les collections et tables facultatives de l'éditeur (annotations, quadrillages,
feuilles, nomenclatures, attaches de toiture et priorités de jonction) sont détaillées
avec leurs commandes et leurs limites dans [EDITION.md](EDITION.md).

### Opérations des formes de famille

Le format courant des fichiers de famille est `famille-ouverture 3`. Il comporte une `profondeur` positive en millimètres : profondeur du composant ou épaisseur d'essai de l'hôte. Cette valeur est enregistrée et restaurée avec l'historique. Le format précédent et les documents de famille intégrés sans cette propriété sont incompatibles ; aucune conversion automatique n'est prévue. Les données utilisateur ne sont pas supprimées.

Un profil peut désigner sa section en plan par `famille.section_profil` : l'indice (à partir de 0) d'un élément de `elements_2d`. La référence doit désigner une polyligne fermée en plan ; une référence invalide est refusée au chargement. Sans désignation, un seul contour fermé en plan est accepté et utilisé automatiquement. Les autres vues et les autres éléments de dessin restent conservés. Cette propriété étend le schéma courant des familles ; aucune conversion d'anciens fichiers n'est ajoutée.

Chaque élément de `famille.extrusions` porte un objet `operation` obligatoire. `{"genre":"extrusion"}` décrit une extrusion, `{"genre":"revolution","revolution":{...}}` une révolution, et `{"genre":"guidage","guidage":{"genre":..., ...}}` une extrusion par chemin, un raccordement ou un raccordement par chemin. Le profil, le repère, le matériau et le caractère plein ou vide restent communs à la forme. Le format `famille-ouverture 3` est incompatible avec les anciens fichiers de famille ; ceux-ci sont à refaire. Les projets contenant des familles dans l'ancien schéma doivent également être refaits ou leurs familles recréées.

Champs facultatifs de `guidage` (absents : valeur par défaut, omis à l'écriture ; ajout du 18/11/2026 sans conversion) :

- `arcs` (`extrusion_chemin`, `raccordement_chemin`) : indices (à partir de 0) des points de `chemin` qui sont le passage d'un arc par trois points avec leurs deux voisins. Un passage doit avoir deux voisins (sur un chemin ouvert : ni le premier ni le dernier point), deux passages ne peuvent être ni confondus ni voisins, et les trois points ne doivent pas être alignés. L'arc est discrétisé en cordes de 5° au plus.
- `ferme` (`extrusion_chemin`, booléen) : le dernier point est relié au premier, sans capuchon ; au moins trois points, sans répéter le premier. Un chemin ouvert dont les extrémités se rejoignent est refusé.
- `ancrage_fin` (`raccordement`, `raccordement_chemin`) : profil d'arrivée en sommets `{ "h": {"plan", "decalage"}, "v": {...} }` verrouillés sur les plans de la vue d'esquisse, comme `profil` (au moins trois sommets, plans existants de l'axe voulu). Présent, il remplace `profil_fin`, recalculé à chaque résolution (la valeur écrite n'est qu'une copie).

`profil_fin` peut compter un nombre de sommets différent de `profil` : la correspondance aligne les centres de surface, prend pour premier sommet d'arrivée le plus proche du premier sommet de départ, puis rééchantillonne les deux contours par abscisse curviligne. À nombre égal, la correspondance reste sommet à sommet. Les deux profils doivent être dans le même sens. Aux sommets intérieurs du chemin, la section est en onglet exact (plan bissecteur) ; un virage de plus de 150° ou des onglets qui se recouvrent sont refusés ; sur un chemin fermé non plan, le vrillage résiduel du repère est réparti sur les tronçons.

### Plans de référence tournés

Un plan de référence est soit un plan d'axe (`plans[]` : `axe` x, y ou z et `position`), soit un plan tourné (`plans_tournes[]`, absent s'il est vide) : `{ "nom", "hote", "appui", "angle" }`. Le plan part de son plan `hote` et pivote de `angle` degrés (angle dessiné) autour de la droite d'appui, intersection de `hote` et de `appui`. `hote` et `appui` sont deux autres plans de référence, d'axe ou tournés, non parallèles : les plans tournés s'enchaînent, toutes les orientations sont atteignables, et un plan suit les plans qui le portent. Un cycle ou un hôte parallèle à l'appui est une erreur de résolution. Les noms sont uniques parmi tous les plans de référence. Un champ inconnu est refusé (`plans[]`, `plans_tournes[]`, la famille, les formes, `support`).

Une cote angulaire `{ "genre": "angle", "a": <hôte>, "b": <plan tourné>, "valeur", "priorite" }` pilote l'angle d'un plan tourné par rapport à son hôte ; `valeur` est une formule en degrés (paramètres admis). La plus prioritaire l'emporte, les autres sont signalées en conflit. Cotes (`distance`) et égalités (`egalite`) ne relient que des plans d'axe parallèles ; une cote angulaire relie un plan tourné à son hôte.

Le champ facultatif `support` d'une forme (`extrusions[]`) la pose hors de sa vue d'esquisse : `{ "genre": "plan", "plan": <nom> }` (plan de référence d'axe ou tourné : la forme suit ses contraintes et son angle) ou `{ "genre": "repere", "origine": [x, y, z], "horizontal": [...], "vertical": [...] }` (repère orthonormé figé, pris sur la face d'un solide). Avec un support, `profil` et `profondeur` sont des coordonnées locales : faces de `plan` vide, `decalage` en mm (h, v dans le plan, profondeur suivant la normale h × v). Sans support, les sommets sont verrouillés sur les plans d'axe de la vue `vue`. Le plan de dessin actif de l'éditeur n'est pas enregistré.

### Éléments 2D des familles

`famille.elements_2d[]` est la seule liste du dessin 2D d'une famille. Chaque élément porte `vue` (`elevation`, `plan`, `coupe`), `forme` (forme d'annotation du projet : `polyligne`, `arc` par trois points, `cercle`, `spline`, `ligne`, `texte`, `etiquette`…), `hauteur` (texte, mm papier) et un `ancrage` facultatif.

- Sans `ancrage`, les coordonnées de la forme sont fixes dans le repère de la vue.
- Avec `ancrage`, l'élément suit les paramètres : un sommet `{ "h": {"plan", "decalage"}, "v": {"plan", "decalage"} }` par point de la forme, dans l'ordre de ses points (polyligne, spline, zone : sommets ; arc : départ, passage, fin ; ligne : début, fin ; cercle : centre, le rayon reste fixe ; texte et libellé : point d'insertion). Les plans doivent exister et appartenir aux axes de la vue. Les coordonnées écrites dans `forme` sont recalculées à la résolution.
- Une polyligne a au moins deux sommets, trois si elle est fermée (`fermee`) ; seule une polyligne fermée peut porter un `remplissage`. Les autres formes ne sont pas ancrables.
- Une spline ou un cercle porte, comme dans le projet, `type_trait` (un type pour toute la courbe, absent pour le continu fin).
- Une polyligne porte, comme celles du projet, `traits[]` : l'identifiant d'un type de trait (`types_traits[]` du projet) par segment, vide pour le continu fin ; absent si tout est en continu fin. Un identifiant inconnu du projet où la famille est chargée est dessiné en continu fin (pas de refus) : les types du gabarit (`trait-continu-fin`, `trait-tirets`, `trait-axe`…) ont les mêmes identifiants dans tous les projets.

Les éléments de plan et d'élévation des portes, fenêtres et composants sont rendus dans les vues du projet et sur les feuilles (sens d'ouverture, débattement, régions remplies, types de trait avec leurs tirets à l'échelle de la vue). Un élément 2D porte aussi `visible` (paramètre oui/non, facultatif) et `visibilite`, comme les volumes et les formes.

### Visibilité des éléments de famille

Chaque volume (`volumes[]`), forme à profil (`extrusions[]`) et élément 2D (`elements_2d[]`) peut porter `visibilite` : `{ "faible", "moyen", "eleve", "plan", "coupe", "vue_3d" }`, booléens, chacun `true` par défaut ; l'objet entier est omis à l'écriture quand tout est coché, et un champ absent vaut `true` (les fichiers existants restent valides, sans conversion). Une clé inconnue est refusée. Un élément est montré dans une vue du projet si le niveau de détail de la vue (`vues[].niveau_detail`) et son type (plan d'étage : `plan` ; coupe, élévation : `coupe` ; vue 3D : `vue_3d`) sont cochés, et si son paramètre `visible` (« Visible si ») vaut oui. Les éléments 2D d'une vue d'esquisse `plan` relèvent du type plan, ceux d'`elevation` et de `coupe` du type coupe. Un vide perce le mur hôte quel que soit le niveau de détail ou la vue (seul `visible` le retire). L'export IFC prend les éléments d'une vue 3D de niveau moyen.

**Changement incompatible (17/11/2026)** : la liste `symboles[]` (`vue`, `points[]`, `arc`, `fermee`, `remplissage`) est retirée et refusée à la lecture ; un symbole devient un élément 2D ancré (polyligne ou arc). `section_profil` passe de `{"source", "indice"}` à un indice dans `elements_2d`. Aucune conversion des anciens fichiers : les familles du gabarit et des exemples ont été réécrites.

**Végétation et géométrie de rendu (20/11/2026).** `categorie` peut valoir `vegetation` : la famille se place comme un composant (`types_composants`). Un paramètre texte nommé `Rendu` porte la référence de la géométrie montrée dans le style Réaliste à la place de la géométrie de la famille (qui reste celle des plans, coupes, du style Graphique, de la sélection et de l'export) ; références connues : `arbre:feuillu`, `arbre:conifere`, `arbre:fastigie` (générateur intégré de branches et de feuillage, ajusté à l'encombrement de la géométrie de la famille). Référence vide ou inconnue : la géométrie de la famille est rendue. Les familles d'arbres par défaut (`modele::elements::vegetation`) : Largeur = diamètre du houppier, Hauteur = hauteur totale ; trois maillages générés (références `arbre:…`) (houppier en grappe de volumes bosselés ou cônes du conifère, matériau « Feuillage » ; tronc, « Écorce » ; tous deux masqués en plan) et le symbole de plan de l'essence (contour festonné, étoilé ou cercle, tronc et croix au pied). La géométrie de rendu est vue dans les vues 3D seulement (ni coupée ni vue dans les plans et les coupes).

**Maillages de famille (20/11/2026).** `maillages[]` : `nom`, `sommets` ([x, y, z] dans la boîte du type : x et y de −0,5 à 0,5 multipliés par Largeur et Epaisseur, z de 0 à 1 multiplié par Hauteur), `triangles` (indices), `traits_plan` (polylignes [x, y] tracées en plan), `materiau_parametre`, `visible`, `visibilite`, `generateur` (référence d'une géométrie produite par le code, `arbre:<essence>:<houppier|tronc|symbole>` : le fichier ne garde que la référence, sommets et traits sont recalculés à l'ouverture ; la forme est tirée de l'identifiant de chaque occurrence, donc propre à chaque arbre). Géométrie libre qui suit les dimensions du type ; elle ne s'édite pas sommet par sommet (l'éditeur montre la visibilité et permet la suppression). Champ nouveau : les familles d'arbres des anciens fichiers gardent leurs révolutions. L'outil Arbre place ces composants ; un type livré avec le code (table, végétaux : `composant::types_par_defaut`) entre au projet au premier placement. Un composant végétal s'exporte en `IfcGeographicElement` (`USERDEFINED`, type d'objet `VEGETATION`).

**Changement incompatible (20/11/2026)** : la liste `arbres[]` du projet (essence, hauteur, diamètre du houppier) est retirée ; elle est ignorée à la lecture, les arbres d'un ancien fichier sont donc perdus. Aucune conversion : l'exemple `samples/ilot_demo/ilot_demo.bem` a été réécrit (31 composants, 16 types végétaux, un par nom, essence et dimensions).

Le modèle de famille porte une `categorie` explicite et peut contenir des `elements_2d` associés à une vue, avec les formes d'annotation du projet et une hauteur de texte en millimètres papier. Les cartouches, étiquettes et profils chargés depuis ce modèle conservent le document complet ; leur rendu ou leur section est recalculé depuis la vue en plan. Un profil nécessite une seule polyligne fermée en plan. Les profils embarqués du gabarit sont définis par des plans contraints et des formules dans leur document de famille. L'ajout de `categorie` modifie le JSON des familles ; les anciens fichiers ne sont pas migrés.

**Changement incompatible (18/11/2026)** : `document_famille` devient obligatoire dans `profils[]`, `familles_cartouches[]` et `familles_etiquettes[]`. Les champs `parametres[]` et `contour[]` des profils, `traits[]`, `textes[]` et `formes[]` des cartouches et des étiquettes sont retirés (ignorés à la lecture) ; un projet dont un profil, un cartouche ou une étiquette n'a pas de `document_famille` est refusé. Les fichiers spécialisés `bimedit.profil` (`.profil.json`), `bimedit.cartouche` et `bimedit.etiquette` ne sont plus lus ni écrits : ces familles s'échangent en famille (`.bef`). Aucune conversion : le gabarit et les exemples ont été réécrits (profils des exemples remplacés par ceux du gabarit, mêmes identifiants).
