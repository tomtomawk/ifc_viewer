# BIMedit (Rust)

Modeleur BIM natif, écrit de zéro : parseur STEP, géométrie et rendu wgpu (Vulkan, DirectX 12, Metal). Aucune dépendance IFC externe.
Un fichier IFC ne s'ouvre pas seul : il se **lie** à un projet natif (Modéliser → Lien IFC, ou glisser le fichier dans la fenêtre), affiché en lecture seule en 3D, en plan et en coupe, ou se **convertit** en projet natif (Début → Importer).
Ouvre aussi les fichiers Revit (`.rvt`) : murs, sols, toits, escaliers, garde-corps, portes, fenêtres, mobilier et autres familles, pièces et grilles lus directement dans le fichier, sans export IFC ; feuilles affichées avec leur cartouche, leurs vues placées, leurs titres, textes et cotes.

## Édition BIM native

Le parcours d'édition est décrit dans [docs/EDITION.md](docs/EDITION.md) : import
IFC/Revit en document natif, murs courbes et ouvertures, modifications réversibles,
niveaux, quadrillages, trémies, jonctions, attachements aux toitures, annotations,
feuilles et nomenclatures, exports IFC4/SVG/PDF/CSV.

La collaboration entre copies locales via un partage de fichiers est décrite dans
[docs/COLLABORATION.md](docs/COLLABORATION.md) : transactions atomiques, réservations,
texte Yrs, conflits, instantanés, récupération et qualification NAS à deux machines.

Pour essayer un projet complet :

```sh
cargo run --release -- samples/maison_exemple.bem
```

`samples/maison_exemple.bem` (maison R+1 et son aile, amorcée par le gabarit) est régénéré par
`cargo run --release -p echanges --example maison_exemple` ; `samples/maison_native.bem` reste le
projet minimal des tests.

## Utilisation

```
cargo run --release -- chemin\vers\projet.bem
cargo run --release -- --stats chemin\vers\fichier.ifc   # mode console : comptages, volumes, entités ignorées
cargo run --release -- chemin\vers\projet.rvt
cargo run --release -- --stats chemin\vers\projet.rvt    # métadonnées, niveaux, éléments par catégorie, volumes, causes d'échec
cargo run --release -- --parametres chemin\vers\projet.rvt   # valeurs de paramètres décodées (élément, paramètre, stockage, valeur brute)
cargo run --release -- --modele chemin\vers\projet.rvt     # conversion vers le modèle natif v0 (JSON) et rapport de conversion
```

Ouverture aussi possible par Ctrl+O ou par glisser-déposer.

**Début → Nouveau…** (Ctrl+N) crée et ouvre un projet natif v0 vide
(`.bem`), selon [le schéma du modèle](docs/MODELE.md).
**Sortie → Enregistrer** (Ctrl+S) l'enregistre. Les niveaux et murs droits natifs
sont affichés et peuvent être enregistrés puis rouverts.

Avec un fichier Revit ouvert, **Sortie → Enregistrer** (Ctrl+S) propose un fichier
`.bem` au premier enregistrement, puis réutilise cette destination pour
ce document. La conversion v0 s'exécute en arrière-plan, écrit aussi le rapport
`.rapport.md` et conserve le RVT et ses vues ouverts. Un RVT modifié sur
disque doit être rouvert avant conversion. Le fichier RVT source reste intact.

Le ruban regroupe les commandes dans Début, Modéliser, Modifier, Documenter et Sortie ; tous les bandeaux ont la même hauteur et des icônes (Début : Nouveau, Ouvrir, Fermer, Importer, Fiche Revit, Options ; Sortie : Enregistrer, Enregistrer sous, Dessin SVG, Dessin PDF, IFC4, Jeu PDF (jeu de feuilles en un PDF, une page par feuille) ; Documenter, groupe Documents : Feuilles, Nomenclatures).
**Début → Paramètres → Navigation IFC** (désactivée par défaut) affiche, pour les modèles Revit et natifs, l'arborescence spatiale IFC, la liste des classes et les attributs IFC des propriétés (classe, Id STEP, GlobalId, bouton Copier GlobalId). Le même menu choisit le gabarit. Les fichiers IFC gardent toujours cette navigation, qui est leur seule arborescence. L'option est enregistrée dans `%APPDATA%\bimedit\options.json` (Windows) ou `~/.config/bimedit/options.json`.
Les commandes fréquentes (Mur, Éléments horizontaux, Ouverture, Déplacer, Copier, Aligner, Cote et
Texte) disposent de grands boutons lorsque la largeur le permet ; les autres
restent empilées avec de petites icônes. Les grands boutons se replient selon leur
priorité quand la fenêtre rétrécit. Le bouton Éléments horizontaux superpose sol, plafond et toiture dans une seule icône ; la sorte (Dalle, Sol, Plafond, Toiture) et son type se choisissent dans le sélecteur de type en tête de Propriétés : un onglet par sorte, puis des types prédéfinis (dalles BA ou bois, sols carrelage, parquet, PVC, résine, plafonds plaque de plâtre ou dalles acoustiques, toitures tuiles, terrasse, bac acier, végétalisée) avec leur composition ; l'épaisseur est celle du type. **Dalle**, **Sol**, **Plafond** et **Toiture** sont opérationnels dans les projets natifs : tracés avec le moteur du dessin 2D (mêmes accrochages, repérage polaire, ligne de commande que les murs), forme choisie dans la barre en haut de la vue : Polygone (recliquer le premier sommet, F, Entrée ou clic droit pour fermer), Rectangle ou Cercle (48 côtés) ; aperçu rempli avec l'aire ; une couleur par couche. Le plafond se cale par sa hauteur sous plafond, la toiture par sa sous-face ; la pente se donne arête par arête (croupes, deux pans, plat), dans les propriétés ou en cliquant les repères des arêtes dans la vue. Les types, matériaux et types de vues viennent du gabarit (`gabarits/defaut.gabarit.json`, autre gabarit au choix dans Début → Paramètres) ; détails dans `docs/MODELE.md`.
Les projets natifs ont une arborescence (vue 3D, plans d'étage, coupes, types, matériaux) ; l'onglet **Documenter** crée les vues en plan (une par niveau) et, avec un même outil, les coupes et les élévations (type choisi dans le sélecteur, deux clics dans un plan), enregistrées dans le projet ; une vue ouverte se renomme, se retourne ou se supprime dans Propriétés. Son sélecteur se trouve dans un encart en tête de
Propriétés, avec une vignette et une liste déroulante distinguant Dalle (structure),
Sol (revêtement), Plafond et Toiture. Les paramètres sont juste en dessous et
restent mémorisés séparément pour chaque catégorie. Les vignettes distinguent la
dalle épaisse, le sol carrelé mince, le plafond suspendu et la toiture à deux pans.
L'icône Mur présente une coupe en trois couches avec une face lisse.
La sélection par rectangle démarre dans le vide en maintenant le bouton gauche et en glissant. Un clic bref désélectionne seulement.
De gauche à droite, le cadre bleu sélectionne les éléments entièrement inclus ; de
droite à gauche, le cadre vert sélectionne aussi les éléments touchés. Ctrl ajoute
à la sélection et Échap ou clic droit annule le cadre. En 3D, le glissement sur un
objet n'est plus une navigation (orbite : Maj + clic milieu) ; les objets non masqués sont sélectionnés même derrière
d'autres objets.

Modéliser comprend aussi Poteau, Poutre (types, profils), Escalier (droit ou balancé) et Garde-corps : voir [Édition BIM](docs/EDITION.md).
Sur une fenêtre étroite, le bouton « ... » à droite
de la colonne de l'outil actif donne accès à ses réglages ; Éléments horizontaux conserve son
sélecteur et ses paramètres dans Propriétés à toutes les largeurs.
Les onglets d'édition présentent leurs groupes d'outils et les options de l'outil
sélectionné directement à droite de son icône (Ouverture : Porte/Fenêtre ; Cote : Alignée/Orthogonale ; Texte :
avec/sans flèche). **Mur** est opérationnel dans les projets natifs et se trace avec le moteur du
dessin 2D : régler hauteur, épaisseur (ou type), implantation et niveau de base, puis
choisir le tracé dans la barre en haut de la vue : Sélection (trait existant), Ligne (départ puis extrémité),
Rectangle (deux coins opposés, quatre murs), Arc (départ, point de passage, fin : mur
courbe) ou Cercle (centre, rayon, début puis fin du périmètre ; même début et fin pour un cercle complet en deux demi-cercles). Les arcs sélectionnés affichent leur ligne de contrôle et trois poignées modifiables. Au clavier, la ligne de
commande en bas de la vue reçoit `x,y`, `@dx,dy`, `d<angle` ou une longueur seule
(direction du curseur), puis Entrée. L'aperçu montre le volume, les couches, la
longueur et l'angle. Accrochages : extrémité, milieu, centre, quadrant, intersection,
perpendiculaire et point proche, sur les murs qui traversent le plan de tracé (axes
et faces), les éléments horizontaux, les quadrillages et les dessins 2D de la vue en
plan ouverte ; sinon angles multiples de 15° (ligne guide) et pas de 10 mm ; Maj
contraint le tracé horizontalement ou verticalement (axes du plan tourné). L'option
Chaîner (forme Ligne) continue depuis le dernier point ; revenir au premier point
ferme la chaîne et l'arrête. Échap efface la saisie, puis abandonne le tracé en
cours, puis quitte l'outil ; le clic droit ou Entrée arrête la chaîne. Le niveau 0 est créé au premier
mur si le projet est vide. Les outils complémentaires disponibles et leurs limites sont décrits dans [Édition BIM](docs/EDITION.md).
**Murs composés** : choisir un type dans Propriétés (ou en créer un avec « + » :
couches, fonction, matériau, couleur, motif de coupe, épaisseur ; glisser la poignée ≡ d'une
couche pour la déplacer). Chaque couche est
tracée comme un mur indépendant, regroupé en assemblage : un clic sélectionne
l'assemblage, un second clic (ou Tab) la couche, dont la hauteur, les niveaux, la
phase et le sous-projet se règlent seuls ; « Dissocier » la sort de l'assemblage.
Les murs droits se raccordent automatiquement : angles en onglet (couche à couche pour
deux assemblages de même composition), arrivées en T arrêtées sur la face du mur.
Un astérisque signale les modifications et la fermeture propose de les enregistrer. Une seconde
barre, au-dessus de la zone de dessin, affiche les vues ouvertes : vue générale du
modèle, plans, coupes, vues 3D, feuilles et nomenclatures. Cliquer sur un onglet
retrouve son cadrage et ses réglages d'affichage ; la croix au survol ou le clic du milieu
ferme la vue. Une vue fermée peut être rouverte depuis l'arborescence du projet.
L'ouverture d'un autre fichier conserve les documents précédents et leurs onglets.
Les onglets affichent uniquement le nom de la vue ; le nom du fichier reste dans
l'infobulle et chaque fichier garde sa couleur discrète. Les deux petites flèches
affichent la liste des onglets ouverts ; la barre d'onglets ne défile pas.

Exécutables prêts à l'emploi, sans installation : page [Releases](https://github.com/tomtomawk/ifc_viewer/releases) (Windows x64 et ARM64, Linux x64 et ARM64, macOS ARM64). Une release est publiée par GitHub Actions (`.github/workflows/release.yml`) quand on pousse une étiquette `v*` :

```
git tag v0.2.0
git push origin v0.2.0
```

Fenêtre : barre dessinée par l'application ; sous Windows 10 (build antérieur à 22000),
cadre du système (barre de titre et bords natifs), la fenêtre sans décoration y décalant
l'affichage par rapport aux clics. `BIMEDIT_CADRE=natif` ou `BIMEDIT_CADRE=perso`
force l'un ou l'autre.

Rendu : wgpu choisit DirectX 12, Vulkan ou Metal, à défaut OpenGL. `WGPU_BACKEND=gl`
(ou `dx12`, `vulkan`) force un backend ; `BIMEDIT_MSAA=0` retire l'anticrénelage de la
vue 3D (pilotes sans multiéchantillonnage).

| Action | Commande |
|---|---|
| Orbite (autour du point visé, vue 3D) | Maj + clic milieu + glisser |
| Navigation en vol (vue 3D, comme la vue Scène d'Unity) | clic droit maintenu : la souris oriente le regard ; Z/S avancer/reculer, Q/D gauche/droite, A/E descendre/monter (W/S, A/D, Q/E en QWERTY : touches lues par position) ; Maj : vitesse ×3 ; molette : vitesse |
| Panoramique | clic milieu (vue 3D) ; clic gauche, milieu et droit (vue 2D : plan, coupe, élévation, feuille) |
| Zoom vers le curseur | molette |
| Sélection | clic |
| Cadrer l'objet / tout | double-clic / F |
| Masquer / isoler la sélection | H / I (Échap annule l'isolement) |
| Orientation (vue 3D) | cube d'orientation, coin haut droit : clic sur une face, une arête ou un coin ; glisser pour tourner. Boussole autour : clic sur N, E, S, O ; glisser l'anneau pour tourner autour de la verticale |
| Orientation (vue en plan) | repère plat en haut à droite : anneau à glisser (aimanté tous les 15°, Maj : libre ; le centre laisse voir le plan), N/E/S/O pour placer une direction en haut, flèches concentriques à gauche et à droite de l'anneau pour un quart de tour (antihoraire, horaire), angle saisi en degrés ; « PLAN » retrouve l’orientation initiale de la vue ; « Positions » : liste déroulante des orientations enregistrées (choisir pour y revenir, Supprimer), « Nouvelle… » en dernier ouvre une boîte qui demande le nom de l'orientation en cours (dans le projet natif, sinon pour la session) ; « Aligner sur… » puis viser une arête : l'arête visée est surlignée et prolongée en pointillés, le clic la met à l'horizontale (Échap annule). L'outil Mur suit les axes du plan tourné (Maj, angles ronds). Zoom et cadrage conservés. Disponible aussi en vue orthographique de dessus/dessous du modèle. |
| Nord du projet | Dans un plan d'un projet natif, Début → « Orienter le nord », puis cliquer un trait près de l'extrémité qui indique le nord. La flèche montre le sens choisi. Les points cardinaux tournent dans les repères du plan et de la vue 3D ; les axes et l'orientation de la vue restent en place. Échap annule. Le nord est enregistré avec le projet. |
| Barre sous la vue | dans l'ordre : échelle (1 : n), niveau de détail (lu dans la vue Revit ; sans effet sur l'affichage pour l'instant), style visuel, traits fins, cadrer, visibilité / tout afficher ; puis Ortho (vue 3D : projection orthographique ou perspective) |
| Visibilité par catégorie (modèle, annotation) | bouton « Visibilité » sous la vue, ou V |
| Déplacer Propriétés / Arborescence | glisser le titre ; une zone magnétique prévisualise l'ancrage au bord gauche ou droit, relâcher pour ancrer |
| Style visuel | barre sous la vue : Graphique (fond blanc, faces colorées et éclairées, arêtes ; cases « Couleurs des faces », décochée = dessin au trait, et « Éclairage », décochée = aplats) et Réaliste (couleurs de rendu des matériaux, ciel et soleil, sans arêtes) ; dans les deux, plans et coupes sont coupés (poché hachuré en Graphique, couleur des matériaux en Réaliste) et les cases ombres portées (calées sur la vue) et ombre ambiante s'ajoutent ; traits, cotes et textes jamais plus fins qu'un pixel (stables au zoom) ; contours de coupe à l'épaisseur de la plume de chaque couche (mm du papier à l'échelle de la vue), chaque bout prolongé de la demi-largeur du trait qu'il rejoint (pas de débord entre épaisseurs différentes, écran et SVG) |
| Épaisseurs de traits | Début > Options > « Épaisseurs de traits… » (projet natif) : épaisseur des 12 plumes en mm du papier, aperçu, nombre de couches qui utilisent chaque plume ; « Appliquer », « Valeurs du gabarit » |
| Traits fins | bouton de la barre sous la vue : tous les traits à un pixel, épaisseurs des plumes ignorées à l'écran (l'export garde les plumes) ; mémorisé par vue ; pilote `traits_fins oui\|non` |
| Zone de coupe 3D | bouton « Zone de coupe » sous la vue 3D : boîte qui découpe le modèle ; poignées au milieu des faces et bornes dans les propriétés pour la régler |
| Plan de coupe | propriétés, « Plage de vue » (style Lignes cachées) : coupe, niveau, décalage, poché |
| Export vectoriel du dessin | ruban, onglet « Exporter » : « Dessin SVG… » (mode dessin, vue orthographique) |

## Fonctions

- Compositions Revit : couches des types de murs et de sols, avec épaisseur, matériau et ordre, affichées dans les propriétés et conservées dans le v0. Sur les murs droits dont le côté extérieur peut être vérifié par les matériaux des faces, les coupes et la section box distinguent les couches, leurs couleurs et les motifs de coupe des matériaux. Les compositions variables et les orientations ambiguës gardent un rendu global.

- Zone de coupe 3D (section box) : les six faces coupées sont refermées avec la couleur de l'élément ; en style Lignes cachées, elles utilisent le poché et les hachures du dessin. Les cavités restent vides et le remplissage respecte les bornes de la boîte.

- IFC2X3, IFC4, IFC4X3 (fichiers `.ifc` texte, ou `.ifczip` : archive zip d’un `.ifc`, entrée stockée ou deflate, sans ZIP64 ni chiffrement ; pas `.ifcXML`), lus en lien, à l’import et par `--stats`.
- Arborescence en onglets, choisis par une barre d'icônes : pour un fichier Revit, tout le navigateur de projet ou une seule de ses sections (vues, feuilles, nomenclatures, familles, groupes, liens), matériaux (avec les éléments qui les portent : un clic les isole), modèle et classes ; pour un IFC, modèle, classes et matériaux (`IfcMaterial`).
- Arborescence spatiale (projet > site > bâtiment > niveaux, éléments groupés par classe), visibilité par niveau et par classe, recherche par nom, classe ou GlobalId.
- Propriétés : attributs, type, niveau, matériaux avec épaisseurs de couches, Psets et Qto (y compris ceux du type), unités converties en m / m² / m³.
- Couleurs : IfcStyledItem, puis couleur du matériau, puis couleur par défaut de la classe. Transparence gérée.
- Géométrie : IfcExtrudedAreaSolid, IfcRevolvedAreaSolid, IfcFacetedBrep, IfcAdvancedBrep (facettisé), IfcTriangulatedFaceSet, IfcPolygonalFaceSet, IfcShellBased/FaceBasedSurfaceModel, IfcMappedItem, IfcBooleanResult / IfcBooleanClippingResult (y compris IfcHalfSpaceSolid et IfcPolygonalBoundedHalfSpace), IfcCsgSolid, IfcBlock, IfcRightCircularCylinder, IfcSphere, IfcSweptDiskSolid.
- Profils : rectangle (creux), cercle (creux), ellipse, I, L, U, T, C, Z, arbitraire avec ou sans vides, dérivé, composite. Courbes : polyligne, IfcIndexedPolyCurve (arcs), composite, cercle/ellipse rognés, B-spline (rationnelle).
- Ouvertures (IfcRelVoidsElement) soustraites par CSG BSP : les portes et fenêtres sont visibles dans les murs.
- Style Graphique, faces blanches (ancien « Lignes cachées ») : dessin 2D des plans et élévations, à la manière d'un logiciel de DAO ([CADCraft](https://github.com/storytold/cadcraft)) : fond blanc, faces blanches, arêtes vives et silhouettes des surfaces courbes en trait fin, parties cachées éliminées. Coupe horizontale à une hauteur au-dessus d'un niveau (1,20 m par défaut) : parties coupées en poché (hachuré, plein ou vide) et contour en trait fort (0,35 mm), parties au-dessus retirées. Épaisseur et pas des hachures en mm du papier à l'échelle choisie (celle de la vue Revit ouverte, sinon 1:100). Activé d'office à l'ouverture d'un plan d'étage (coupe sur son niveau), d'un plan de plafond, d'une coupe ou d'une élévation Revit. Export SVG (mm du papier, un groupe par rôle : poché, hachures, vu, coupe, annotations) : coupe, arêtes vues sans leurs parties cachées (tampon de profondeur calculé à l'export, 4 096 pixels sur le grand côté), éléments 2D de la vue Revit ouverte.
- Grandes coordonnées (géoréférencement) : le rendu est recentré pour éviter les tremblements en f32.
- Revit (`.rvt`, `.rte`, formats 2016 à 2027) : murs, sols, plafonds, toits, escaliers, garde-corps, pièces et instances de familles (portes, fenêtres, mobilier…) avec la géométrie calculée par Revit (jonctions et ouvertures comprises ; familles en vue 3D, détail fin), colorés par matériau, rangés par niveau, avec type, contraintes, hauteurs, décalages et volume ; portes et fenêtres avec catégorie, hôte, repère et cotes du panneau ; grilles dans l'arborescence ; métadonnées (version, informations projet, références externes, vignette) dans la « Fiche Revit ». Familles (`.rfa`) : formes (extrusions, raccordements, révolutions, balayages, vides). Vues, feuilles, nomenclatures et éléments 2D (lignes, textes, cotes, zones remplies avec leurs hachures), motifs de surface des matériaux sur les faces ; arborescence du projet façon Revit ; paramètres (intégrés, de famille, partagés, de projet) rangés par groupe comme la palette de Revit ; GlobalId = IfcGUID de Revit ; coordonnées (emplacements, point de base, nord géographique, lieu), coordonnées partagées du point cliqué. Format : `LISEZMOI-RVT.md` du dossier de décodage (hors dépôt).

## Architecture

Le dépôt est un workspace Cargo de 16 crates dans `crates/` ; le binaire `bimedit` est la crate `app`, la version navigateur la crate `web`. Les dépendances vont de `noyau` vers `app` (une crate n'importe que des crates situées avant elle, vérifié par `cargo test -p bimedit --release --test dependances`) ; seules `moteur3d`, `pilote`, `config`, `interface`, `app` et `web` utilisent egui. Règles, tableau des dépendances autorisées, dette technique et table « où est quoi » : [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). Chaque crate a un `AGENTS.md` court.

| Crate | Rôle |
|---|---|
| `noyau` | Briques sans dépendance au modèle : booléens par arbre BSP, textes en triangles, primitives 2D et export SVG |
| `modele` | Modèle natif (format d'édition) : types, JSON, validation, murs, éléments, volumes, familles, documentation, gabarit ; voir [docs/MODELE.md](docs/MODELE.md) |
| `ifc_base` | Parseur IFC (ISO 10303-21) et couche sémantique (unités, relations, matériaux, styles) |
| `scene` | Scène triangulée, navigateur de projet, sélection par rayon |
| `formats` | Lecture IFC (placements, profils, solides vers triangles) et Revit (conteneur OLE, géométrie, vues, paramètres, maquette) |
| `maillage` | Modèle natif vers scène triangulée |
| `commandes` | Commandes d'édition, historique, verrous, contextes ; voir [docs/EDITION.md](docs/EDITION.md) |
| `moteur2d` | Dessin 2D : coupe, poché, hachures, arêtes vues et cachées, DAO, rendu de vue et de feuille SVG/PDF |
| `moteur3d` | Vue 3D : rendu wgpu, ciel, caméra, repère des plans, sélection à l'écran, shaders |
| `echanges` | Import IFC/Revit, export IFC, enregistrement, rapport |
| `collaboration` | Travail partagé ; voir [docs/COLLABORATION.md](docs/COLLABORATION.md) |
| `pilote` | Serveur MCP (stdio, `bimedit --mcp`), canal de commande local (TCP 127.0.0.1, jeton), registre des instances, commandes en ligne ; voir [docs/PILOTE.md](docs/PILOTE.md) |
| `config` | Options utilisateur, raccourcis |
| `interface` | Interface egui : état et boucle, ruban, panneaux, outils, feuilles, éditeur de familles ; fenêtre native |
| `app` | Binaire `bimedit` : arguments, modes console (`--stats`, `--modele`, `--parametres`…), icône Windows |

## Pilotage par MCP

Le contrat complet est dans [docs/PILOTE.md](docs/PILOTE.md), également accessible
par `application_aide` sans lancer l'application. Les outils MCP couvrent l'édition
native, les propriétés du projet, les fichiers sans dialogue, les exports, les
réservations/conflits collaboratifs et la saisie graphique des outils du ruban.
`python tools/test-pilote.py --exe target/release/bimedit.exe` vérifie le parcours
sur une instance, un port, un cache collaboratif et des documents temporaires isolés.
`python tools/essais_interface.py --exe <bimedit>` lance tous les essais `tools/test*.py`
(sous Linux sans écran : `xvfb-run -a -s "-screen 0 3200x1000x24" …`, comme la CI).

Chaque instance écoute sur `127.0.0.1` (47811, sinon un port libre) des commandes d'une
ligne précédées de son jeton, et s'inscrit dans le registre des instances : le pont
pilote aussi une instance ouverte à la main, et `application_instances` choisit entre plusieurs
(voir [docs/PILOTE.md](docs/PILOTE.md)). `crates/pilote/src/mcp.rs` (mode `bimedit --mcp` du même exécutable) les expose en serveur MCP,
déclaré dans `.mcp.json` sous le nom `bimedit` (lancé par `target/release/bimedit --mcp`, après `cargo build --release` ; chemin sans extension pour valoir sur tous les systèmes, Windows ajoutant `.exe` au lancement) : un agent ouvre un fichier, choisit une
vue Revit, règle la caméra, lit les propriétés, désigne l'objet sous un point et reçoit des
captures PNG. La vue 3D est rendue hors écran (tampon de trame), à la taille demandée, même
fenêtre réduite ; la capture de la fenêtre entière exige qu'elle ne soit pas réduite. Si
aucune instance n'écoute, le serveur lance `bimedit` à côté de lui, sinon `target/release/bimedit`
(`bimedit.exe` sous Windows), ou `BIMEDIT_EXE`. Liste des commandes : description de l'outil `application_commande`.

## Limites connues

Ce qui reste à faire : [docs/ROADMAP.md](docs/ROADMAP.md) ; ce qui est fait : [docs/SUIVI.md](docs/SUIVI.md).

- Les faces B-spline (`IfcBSplineSurfaceWithKnots`, rationnelles) des IfcAdvancedBrep sont échantillonnées sur leur surface quand leurs bornes suivent le bord du domaine ; une face découpée (bornes intérieures au domaine) reste facettisée par ses arêtes.
- La CSG est sautée pour les hôtes de plus de 6 000 triangles ou les ouvertures de plus de 3 000 triangles (performance) ; l'élément est alors affiché plein.
- Revit : surfaces `HermiteSurf`, `ConeSurf`, `OffsetSurf` et courbes `GEllipse` non décodées ; un solide qui en porte est écarté (le reste de l'élément est affiché) et compté dans les entités ignorées. Contenu des nomenclatures et paramètres calculés par Revit (surfaces, volumes) non lus. GlobalId : IfcGUID de Revit pour les formats 2024 et suivants, synthétiques (`RVT` + ElementId) avant.
- Dessin 2D : les coupes natives verticales sont prises en charge ; les limites de fidélité des vues Revit restent distinctes ; pas d’épaisseurs de trait par catégorie ; export DXF d'un dessin ou d'une feuille en ASCII R12 (traits en LINE, arcs et cercles des annotations en ARC et CIRCLE, surfaces pleines et glyphes en SOLID, un calque par rôle) et en DWG 2004 (même contenu, réécrit par la bibliothèque `acadrust`, MPL-2.0 ; vérifié par relecture, pas encore ouvert dans AutoCAD) ; traits fins d'un pixel à l'écran ; export SVG/PDF des vues orthographiques et des feuilles natives ; les feuilles Revit ne sont pas exportées. Textes, cotes et cartouches Revit passent dans l'export en triangles (pas en texte SVG). Arcs et cercles des annotations exportés en vrais arcs (SVG `A`, DXF `ARC`/`CIRCLE`, PDF par le SVG) ; les arêtes issues des maillages et les courbes des vues Revit restent en segments. En OpenGL ES (Raspberry Pi), les parties au-dessus de la coupe ne sont pas retirées, seuls les objets entièrement au-dessus le sont.
- Balayages (`IfcSurfaceCurveSweptAreaSolid`, `IfcFixedReferenceSweptAreaSolid`) : directrice échantillonnée en polyligne (arcs à 32 segments par tour), sections raccordées en onglet ; paramètres de début et de fin lus pour une directrice `IfcPolyline` seulement ; surface de référence plane (autre surface : normale Z). `IfcSectionedSolidHorizontal` : sections sans trou et de même nombre de sommets, placées par distance le long de la directrice (`IfcPointByDistanceExpression`), raccordées linéairement. Non pris en charge : autres `IfcSectionedSolid`, alignements IFC4X3, textures. Les entités ignorées sont listées dans la barre d'état et dans `--stats`.

## Tests

```
cargo test --workspace --release
cargo test -p bimedit --release --test dependances   # sens des dépendances entre crates
cargo run --release -- --stats samples/test_ifc4.ifc
```

`samples/test_ifc4_murs.ifc` couvre la conversion vers le modèle natif : mur à axe et jeu de couches avec une porte, mur courbe, dalle à couches (volumes attendus en commentaire).

`samples/test_ifc4.ifc` couvre mur percé, dalle à profil avec arc indexé, item mappé coloré, faces triangulées et découpe par demi-espace ; les volumes attendus sont en commentaire dans le fichier.

Les tests Revit (`crates/formats/src/rvt/maquette/tests.rs`) lisent des fichiers hors dépôt, avec des valeurs relevées dans Revit 2026 : `essais\2026\E04_mur.rvt` (6,711 562 m³, boîte 12 345,6 × 200 × 2 718,2 mm), `essais\2026\E12_grilles.rvt` (3 grilles), `fichiers\Projet1.rvt` (59 murs, matériaux, sols, escaliers, garde-corps, pièces, instances et géométrie des familles, cotes d'une porte) et `fichiers\Kerreut 2025.rvt`, copie d'un projet du corpus d'agence (10 toits, escalier assemblé, familles). Ces fichiers sont dans le dossier du décodage `C:\Users\theba\Projets code\Decodage RVT` (essais, fichiers de référence, sorties de l'API de Revit, scripts RiveTT ; provenance de chaque fichier dans son `SOURCES.md`), remplaçable par la variable `RVT_ESSAIS` ; fichier absent : test sauté avec un message.

Le décodage RVT est fait dans ce dépôt ; [rvt-rs](https://github.com/DrunkOnJava/rvt-rs) (Apache-2.0) n'a été consulté que partiellement, comme référence de comparaison, sans reprise de code (détail : `LISEZMOI-RVT.md` § 10, dossier de décodage hors dépôt).

## Paramètres personnels

**Début → Paramètres** (Ctrl+, par défaut) ouvre les catégories Général, Dessin et
accrochages, Raccourcis clavier, Graphisme et Gabarit. Les raccourcis de commande
sont personnalisables (touche, combinaison ou séquence de deux à trois lettres),
avec recherche, détection des doublons/préfixes ambigus et remise à zéro. Les
préférences sont mémorisées dans le fichier de configuration du poste.
Le repérage d'un point de référence s'active après **0,8 seconde** par défaut ;
les accrochages aux objets restent immédiats, y compris en déplaçant une extrémité
de mur. La croix et les marqueurs montrent le point retenu.

Fermer le dernier onglet ferme aussi son projet, après la demande d'enregistrement
si nécessaire. Fermer un fichier vide les buffers de rendu avant de revenir à un
autre document ou à l'écran d'accueil.

## Soleil et ciel physique

**Début → Lieu** fixe la position géographique du projet (ville, coordonnées collées
depuis une carte, fuseau, heure d'été). Le menu **Ombres** de la barre de vue règle
la date (sans année) et l'heure du soleil ; **Ciel…** ouvre les réglages du ciel
physique du style Réaliste (ambiance, nuages, brume, intensités, taille du soleil,
sol, exposition). Style, ombres, soleil et ciel sont enregistrés avec chaque vue
(`rendus_vues` du projet, « 3d » pour la vue 3D).

Le ciel (`crates/moteur3d/src/ciel.rs`) suit la méthode de Hillaire (EGSR 2020) et reprend en
la réadaptant l'implémentation du module `atmosphere` de
[Bevy](https://github.com/bevyengine/bevy) 0.20, distribué sous licence MIT ou
Apache 2.0 (Copyright © Bevy Contributors).

Projet de démonstration : `samples/ilot_demo/ilot_demo.bem` (îlot à Rennes :
rue arborée, logements R+3 en brique avec vitrine, bureaux R+4 à mur-rideau sur parvis,
cour-jardin, trois maisons avec jardins ; vues caméra « rue », « cour » et « aérienne » ;
textures dans `textures/`, en chemins relatifs).
Il est produit par `tools/projet_demo_ilot.py` (numpy, Pillow).

**Arbres** (Modéliser › Site › Arbre) : composants d'une famille de la catégorie
Végétation, éditable dans l'éditeur de familles (houppier et tronc en révolution, cercle
en plan ; Largeur = houppier, Hauteur = hauteur totale). Son paramètre texte `Rendu`
(`arbre:feuillu`, `arbre:conifere`, `arbre:fastigie`) désigne la géométrie générée montrée
dans le style Réaliste (branches et plans de feuillage, matériaux « Feuillage » et
« Écorce »). Les familles de l'îlot viennent de `tools/familles_vegetales.json`.

Texture de pelouse de l'îlot (`samples/ilot_demo/textures/herbe_*.jpg`) et du gabarit
(`gabarits/textures/herbe_*.jpg`, réencodée en 1024 px) : « Grass004 »
d'[ambientCG](https://ambientcg.com), licence CC0. Feuilles, rameaux et écorce du gabarit
(`gabarits/textures/feuilles*`, `aiguilles*`, `ecorce*`) : composés à partir de « LeafSet016 »
(chêne), « LeafSet019 » (conifère) et « Bark012 » (écorce de chêne) d'ambientCG, licence CC0.
Feuilles et écorce de l'îlot : textures procédurales (`tools/projet_demo_ilot.py`).

**Apparence avancée** : anti-répétition par texture, parallaxe sur la carte de relief
(profondeur en mm), herbe en volume (hauteur des brins) dans le style Réaliste.

**Raccourcis du soleil** : comme dans Enscape, **U** recule et **I** avance l'heure du soleil
de 15 minutes (maintenir pour faire défiler). Masquer et Isoler passent aux raccourcis de
Revit, **HH** et **HI**. **Nuages** : couche de cumulus procédurale réglée par le curseur
« Nuages » de la fenêtre Ciel ; le soleil n'est voilé que derrière un nuage.
