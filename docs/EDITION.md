# Éditeur BIM natif

Le document `.bem` reste la source de vérité. Les ajouts de cette itération
utilisent le format v0. Aucun fichier RVT n'est écrit. Pendant l'alpha, le genre
d'ouverture libre est `libre` ; l'ancien nom `baie` n'est plus accepté.

## Parcours disponible

- **Familles → Profils** : ouvrir un profil du projet, en créer un ou ouvrir un
  fichier de famille. Le profil s'ouvre dans l'éditeur commun des familles, sur sa
  vue en plan : la section est la polyligne fermée du plan (choisie dans les
  propriétés s'il y en a plusieurs), pilotée par les plans, cotes et paramètres de
  la famille. Charger dans le projet, ou enregistrer un fichier `.bef`. Le
  gabarit embarqué fournit un rectangle, une cornière, un profilé T et un profilé I.
  Ces familles de profils sont éditables indépendamment ; un type de poteau ou de
  poutre peut en prendre une comme section (`TypeSection::profil`).

- **Début → Phases et variantes**, ou le lien sous les champs de contexte dans
  Propriétés, ouvre le gestionnaire des phases, sous-projets et variantes. Il permet
  d'ajouter et renommer les entrées, de réordonner les phases et de renommer un jeu
  de variantes. Une suppression réaffecte les éléments au choix indiqué ; une
  variante peut être réaffectée au modèle principal. L'ordre ne peut pas placer une
  démolition avant la création de l'élément. Les filtres de la rubrique **Affichage
  temporaire** permettent d'inspecter une phase, un sous-projet ou une variante ; ils
  s'appliquent aux vues pendant la session et ne modifient pas les affectations.
  Sans élément sélectionné, les propriétés de chaque vue proposent aussi **Phase
  affichée** et **Variante affichée** : ces choix sont enregistrés avec la vue et
  repris sur les feuilles. Les filtres temporaires du gestionnaire s'y ajoutent.

- **Gabarit de vue** : dans les propriétés de la vue, le sélecteur attribue un
  gabarit existant et **+** en crée un à partir de la vue. Au survol d'un gabarit,
  le crayon ouvre son éditeur et l'icône **Dupliquer** ouvre une copie qui est
  attribuée à la vue lors de l'enregistrement. La suppression se fait dans l'éditeur. Un
  gabarit partagé pilote l'échelle, le poché de coupe, la phase et la variante ;
  ses modifications se répercutent immédiatement sur toutes les vues liées ;
  leurs dessins sur les feuilles reprennent notamment le poché et les filtres.
  L'échelle d'une vue placée sur une feuille reste réglable sur la feuille.
  Le cadrage, l'orientation et les masquages
  restent propres à chaque vue. Retirer ou supprimer le gabarit laisse aux vues
  leurs derniers réglages ; ceux-ci redeviennent modifiables individuellement.

- Dans un **plan natif**, sélectionner des éléments puis **Modifier → Masquer**
  (ou H) les masque uniquement dans cette vue ; **Tout afficher** les rétablit.
  Les masquages sont enregistrés avec la vue et repris sur les feuilles.
- **Cadrer** dans un plan natif permet de tracer une polyligne fermée, comme pour
  une dalle : seule la partie intérieure reste visible, sur le plan et sur les
  feuilles. **Retirer le cadrage** rétablit la vue entière ; F ajuste toujours le
  zoom. La **zone de coupe** est une boîte disponible dans la vue 3D, réglable par
  ses poignées ou dans les propriétés ; elle ne recadre pas les vues 2D.

- **Modifier → Modifier tracé** permet de sélectionner un trait et de le supprimer
  avec Suppr. Le contour s'ouvre : cliquer une extrémité, tracer le raccord puis
  cliquer l'autre extrémité pour le refermer. Une dalle ne peut être validée que si
  tous ses contours sont fermés. Les accrochages et la saisie près du curseur restent
  disponibles pendant l'édition.

- **Modéliser → Lien IFC** (groupe Références) lie un fichier IFC au projet natif :
  maquette d'un autre intervenant (structure, fluides, existant) affichée en lecture
  seule en 3D, en plan et en coupe, et dans les feuilles et leurs exports. Glisser un
  fichier IFC dans la fenêtre fait de même. Le fichier est lu en arrière-plan (étape et
  Annuler dans la barre haute), puis le lien est ajouté en une transaction annulable.
  Il est placé origine sur origine ; un message signale un lien dont le centre est à
  plus de 2 km de l'origine du projet. Chaque élément lié est rattaché au niveau du
  projet le plus haut sous sa base (tolérance 30 cm), ce qui le montre dans le plan de
  ce niveau. Les éléments liés ne se sélectionnent pas pour l'édition : aucune commande
  ne les modifie. Volumes de pièces, réservations et annotations du fichier lié ne sont
  pas affichés. L'arborescence (rubrique **Liens**) règle pour chaque lien : Visible,
  décalage X, Y, Z (m), rotation (°, autour de l'origine du fichier lié), Recharger
  (relit le fichier s'il a changé sur le disque), Changer de fichier, Retirer (le
  fichier n'est pas touché). Un fichier introuvable est signalé en rouge, et compté
  dans les entités ignorées, sans empêcher d'ouvrir le projet. Le chemin enregistré est
  absolu. Un fichier IFC ne s'ouvre plus seul (Début → Ouvrir, glisser hors d'un projet
  natif, pilote `ouvrir`) : un message renvoie vers le lien ou l'import.
- **Début → Importer**, un IFC choisi alors qu'un projet natif est ouvert : la fenêtre
  propose « Dans le projet ouvert » ou « Nouveau projet ». Dans le projet ouvert, le
  fichier est lu et converti en arrière-plan (étape et Annuler dans la barre haute),
  puis fusionné par la commande `fusionner`, en une seule étape d'annulation :
  - `{"action":"fusionner","projet":{…projet natif…},"decalage":[dx,dy,dz]}`
    (`decalage` en mm, facultatif : origine sur origine) ;
  - niveaux rapprochés d'un niveau existant de même altitude (à 1 cm près), sinon de
    même nom, sinon ajoutés ;
  - matériaux (cités par leur nom), profils, types de murs, dalles, ouvertures,
    poutres, composants et garde-corps réutilisés s'ils sont identiques (même contenu,
    hors identifiant, nom et origine), sinon ajoutés, renommés « … (import) » si le nom
    est pris ;
  - tous les identifiants importés renouvelés (références internes reportées : hôtes,
    assemblages, niveaux, types, implantations) ; sources renumérotées ;
  - repris : éléments du modèle (murs, assemblages, ouvertures, dalles, site, barres,
    escaliers, pièces, composants (dont végétaux), garde-corps, éléments importés,
    quadrillages) ; non repris : vues, feuilles, nomenclatures, liens, phases et
    sous-projets du fichier importé ;
  - refusée si le projet importé ne passe pas `verifier()`.
- **Début → Importer** (nouveau projet) convertit un IFC/RVT/RFA/RTE dans un nouveau document natif,
  conserve les documents ouverts et écrit le rapport `.rapport.md` à côté du JSON.
  Les murs courbes, ouvertures et maillages importés sont maintenant affichables.
  Un élément IFC gardé en élément importé conserve ses jeux de propriétés et de
  quantités (ceux de son type complètent ceux de l'objet), ses matériaux et sa couleur
  (style de sa géométrie ou couleur de son matériau ; pas la couleur par défaut de sa
  classe). Les mesures sont converties en unités SI de base (m, m², m³, kg) selon les
  unités du fichier (`LENGTHUNIT`, `AREAUNIT`, `VOLUMEUNIT`, ou unité propre d'une
  quantité). Les poteaux verticaux et poutres horizontales à section rectangulaire
  extrudée deviennent des poteaux et poutres natifs (sans leurs jeux de propriétés) ;
  les autres restent importés, avec la raison.
  Chaque `IfcSpace` devient une pièce native : numéro = `Name`, nom = `LongName`,
  niveau de son étage, point placé à l'intérieur de son emprise au sol (même en L),
  contour recalculé sur les murs convertis ; ses jeux (`Pset_SpaceCommon`…) sont
  gardés en lecture seule dans Propriétés et réécrits à l'export, avec son GUID. Sans
  contour, ou si l'aire du contour s'écarte de plus de 5 % de l'emprise de l'espace ou
  de `NetFloorArea`, l'espace reste un élément importé transparent, avec la raison.
- **Saisie validée** : un nom ou une valeur tapé dans un champ (propriétés, niveaux,
  matériaux, feuilles…) ou un nombre glissé n'est appliqué au modèle qu'à la fin de la
  saisie (Entrée, clic ailleurs, fin du glisser) : la scène est alors reconstruite et
  la modification forme une seule étape d'historique. Échap abandonne la saisie et
  rétablit l'ancienne valeur (sans quitter l'outil en cours).
- **Modéliser → Niveau** liste les niveaux (nom et altitude modifiables) ;
  « Ajouter un niveau » crée « R+n » au-dessus du plus haut, à la hauteur du
  dernier étage (3 m s'il n'y a qu'un niveau). Dans une coupe ou une élévation, la
  ligne du futur niveau suit le curseur (accrochages, cote arrondie au centimètre) et
  un clic le crée à cette altitude ; l'outil reste actif, Échap ou clic droit le quittent. **Quadrillage** : dans une vue en plan,
  un axe droit se trace en deux clics (accrochages, Maj : orthogonal) avec le repère
  du réglage, ou le suivant libre ; le repère suivant est proposé (A → B, 1 → 2) et
  l'outil reste actif ; Échap ou clic droit reprennent le départ, puis quittent.
  Les axes sont visibles dans les plans natifs. Les dimensions du modèle sont saisies en
  centimètres par défaut ; Début → Options permet de choisir mm, cm ou m. Le JSON,
  les commandes CLI/MCP et les tailles sur papier restent en millimètres.
- **Modéliser → Poteau / Poutre** crée des poteaux et des poutres toujours typés :
  le volet commence par le sélecteur de type commun (types de poteaux et types de
  poutres, deux listes ; détail : profil et dimensions ; Dupliquer au survol,
  « + Nouveau type »), suivi des champs du type choisi (nom, profil ou rectangulaire,
  largeur, profondeur ou hauteur, matériau), qui changent tous les éléments du type.
  Le gabarit fournit des types béton, acier (profilé I, cornière) et bois ; un projet
  sans type de la sorte en reçoit un par défaut. La palette du poteau reprend le
  croquis Haut/Bas du mur. Réglez le niveau et le décalage de base, puis un sommet
  libre (hauteur) ou un niveau haut avec décalage. Le niveau haut est résolu en
  cote au placement du poteau. La rotation se règle sous le croquis ; la
  section est celle du type. Placez le poteau d’un clic dans la vue ou utilisez « Placement par
  coordonnées ». La palette de la poutre montre sa section, l’arase et la
  justification par rapport au tracé. Cliquez le départ puis l’arrivée de la
  poutre avec les accrochages. Maj contraint le tracé aux axes du plan ; Échap,
  comme Entrée, termine (un départ seul ne crée rien). Les poteaux sont
  verticaux et orientables ; les poutres sont horizontales et définies par leur axe.
  Le tracé d’une poutre peut s’accrocher à la ligne d’implantation d’une poutre du
  même niveau. Lorsque leurs hauteurs se recouvrent, deux abouts en angle se rejoignent
  en onglet. En T, la branche s’arrête sur la face de la poutre traversante.
  Après sélection, **Modifier → Propriétés structurelles** permet de les modifier ;
  les commandes de déplacement, rotation, copie, suppression et l'historique leur
  sont applicables. Une poutre seule sélectionnée porte, comme un mur droit, des
  poignées (plan et 3D) : un rond à chaque extrémité (glisser allonge, raccourcit ou
  pivote autour de l'autre extrémité, avec les accrochages, Maj pour les axes et une
  longueur tapée pendant le glissement ou dans la cote affichée ensuite) et un carré
  au milieu (glisser déplace). Les hauteurs des extrémités sont gardées ; chaque
  glissement est une seule étape d'annulation. Leurs quantités et classes `IfcColumn` / `IfcBeam` sont exportées.
- **Modéliser → Terrain** : choisir le type (épaisseur, matériau) dans le sélecteur
  « Terrain · nom » (vignette des couches ; Dupliquer et Modifier au survol d'une ligne :
  Modifier ouvre l'éditeur des types de murs, adapté au terrain — nom, profondeur
  nominale, couches de haut en bas (matériau, épaisseur, glisser-déposer) avec une
  couche variable au plus, enregistrées par « Enregistrer » ; « + Nouveau type de terrain… » ;
  un projet sans type de terrain propose le type par défaut « Terrain naturel », inscrit
  dans le projet à la première utilisation ; les types du gabarit ne sont repris qu'à
  la création d'un projet), tracer un périmètre
  fermé et le fermer par clic droit, F ou en cliquant le premier sommet. Les cotes sont
  **NGF**, dans l'unité du projet, et se règlent à côté de chaque sommet (S1, S2…) et de
  chaque point coté. Glisser un sommet ou un point le déplace ; glisser le milieu d'un
  côté insère un sommet. Cliquer sur un point coté active Déplacer, Copier et Supprimer dans Modifier. La touche Suppr retire le point sélectionné. Le clic droit retire un sommet du périmètre si trois sommets au moins subsistent.
  « Placer des points cotés » ajoute un point à chaque clic, à la cote indiquée. L'aperçu
  se teinte selon la cote, avec ses courbes de niveau. Entrée ou Valider crée le terrain :
  un solide de l'épaisseur du type, triangulé (Delaunay contraint par le contour), à
  l'apparence lissée et sans arête. **Modifier → Modifier tracé** reprend un terrain
  sélectionné dans le même outil. Propriétés : type (Dupliquer pour en créer un),
  épaisseur et matériau du type, cotes extrêmes, surface en plan.
- **Origine et cote NGF** : **Début → Coordonnées**, ou un clic sur l'origine (trait
  invisible d'une vue), règle X, Y et la cote NGF de l'origine du projet (niveau 0).
  Le terrain suit ses cotes NGF : changer celle de l'origine remonte ou descend tout le
  projet par rapport à lui (`editer {"action":"coordonnees_origine","coordonnees":[x,y,z]}`).
- **Modéliser → Limite de propriété** : tracer un ou plusieurs contours fermés par
  polygone, rectangle ou cercle, comme pour les éléments horizontaux, puis valider.
  Chaque contour crée une limite indépendante sur le plan du niveau courant. Le terrain est
  exporté en `IfcGeographicElement` et la limite en courbe `IfcAnnotation`. Terrains et
  limites sont créés dans la phase **Existant**, présente dans tout nouveau projet (et
  ajoutée au besoin).
- **Types de murs** : le sélecteur de l'outil Mur est organisé comme celui des éléments
  horizontaux, avec trois onglets — Mur, Mur composé, Cloison. La catégorie est un
  paramètre du type (`categorie` : `mur`, `compose`, `cloison`), choisi dans l'éditeur de
  type ; absent, il suit le nombre de couches (une : mur, plusieurs : mur composé). Les
  types du gabarit non encore dans le projet figurent dans leur onglet.
- **Quitter une commande** : une barre en haut à droite de la vue porte les boutons
  Valider (✔, Entrée ou Échap) et Annuler (✖, à la souris seulement). Valider termine
  le tracé en cours et ferme l'outil ; Annuler abandonne tout et le ferme. Échap ne fait
  rien perdre : il efface d'abord une valeur en cours de frappe, sinon il a l'effet
  d'Entrée (polyligne, ligne, contour de dalle ou de zone, mur, éditeur de familles). Un
  contour de dalle non fermé n'est pas validé (message) : le refermer, ou ✖ pour
  l'abandonner.
- **Murs** : créés par défaut sur la face extérieure, en chaîne (le mur suivant part de
  la fin du précédent). Espace inverse le sens du mur en cours de tracé (extérieur et
  intérieur échangés).
- **Éléments horizontaux** : un polygone se ferme par F, clic sur le premier sommet ou
  clic droit ; Entrée ne le ferme plus, elle valide la commande. Un nouveau tracé
  continue le même élément : un contour extérieur ajoute une partie, un contour
  intérieur à un autre est une trémie. L'élément est créé à la validation.
  Le sélecteur propose les types du projet de la sorte (onglets Dalle, Sol, Plafond,
  Toiture) ; Modifier, Dupliquer et « + Nouveau type… » ouvrent l'éditeur des types de
  murs (couches du dessus vers le dessous, fonction, matériau, épaisseur, plume,
  ossature). Les éléments du type suivent ses couches.
  **Styles d'objets** (Sortie → Graphisme) : pour chaque catégorie (murs, dalles, sols,
  plafonds, toitures, terre-pleins, portes, fenêtres, poteaux, poutres, escaliers,
  garde-corps, composants, terrain), matériau par défaut, plume et type de trait de
  coupe, plume et type de trait de projection ; « Défaut » garde le réglage du logiciel. Un élément sans
  matériau propre (couche, type, paramètre de famille) prend celui de sa catégorie :
  couleur, motif de coupe et motif de surface. La plume de coupe donne l'épaisseur des
  contours coupés (à l'écran et dans les exports), sauf pour une couche dont la plume est
  réglée dans son type ; le trait de coupe en donne les tirets. Plume et trait de
  projection donnent l'épaisseur et les
  tirets des lignes vues dans les dessins de vue, sur les feuilles et dans les exports ;
  la vue à l'écran trace ses lignes vues à un pixel. Un nouveau projet reçoit les
  matériaux du gabarit (béton pour les dalles, poteaux, poutres et escaliers, mur
  générique, chape, plâtre, étanchéité, remblai, bois et aluminium de menuiserie, acier
  laqué, bois, terre naturelle). Portes, fenêtres et composants prennent la couleur du
  matériau ; leur poché de coupe reste générique.
  Pour les éléments horizontaux et les limites de propriété, **Sélectionner** dans le
  bandeau ou l'onglet **Modifier** interrompt le tracé et permet de choisir un
  sommet ou un segment. **Déplacer** utilise un point de départ et un point d'arrivée ;
  **Décaler** déplace le segment sélectionné perpendiculairement, jusqu'au clic, en
  gardant ses extrémités reliées aux segments voisins. Un contour ouvert se reprend en
  double-cliquant une extrémité ; tous les contours doivent être fermés pour valider.
  La sélection et les commandes Déplacer / Décaler sont également disponibles pour le
  terrain, le cadrage de vue, la ligne d'escalier, le garde-corps et la polyligne
  d'annotation en cours de tracé. Pour le terrain, les altitudes restent associées aux
  sommets déplacés. Pour les lignes d'escalier et de garde-corps, le nombre de sommets
  est conservé pendant cette modification.
- **Ouverture** place une porte, une fenêtre ou une ouverture libre (famille d'un seul
  vide qui coupe le mur ; toute ouverture est une famille) par clic sur un mur ou par
  abscisse depuis son départ. Au survol du mur, la baie s’affiche à ses dimensions de
  pose. Le tracé est rouge si elle dépasse une extrémité du mur. Une ouverture
  d’assemblage perce toutes ses couches. Une
  menuiserie importée conserve son maillage et suit son hôte ; ses dimensions sont
  verrouillées tant qu'elle n'est pas remplacée explicitement par un cadre natif.
- **Sélection** : sélectionner un élément (sans outil en cours) ouvre l'onglet
  Modifier ; tout désélectionner (clic dans le vide, Échap) rend l'onglet d'avant.
  Le panneau Propriétés commence par le sélecteur de type de l'élément : mur composé
  (couches reconstruites d'après le type choisi ; une couche sélectionnée montre le
  type de son mur), mur seul (types à une couche), élément horizontal, porte ou
  fenêtre (dimensions du type), terrain, composant (dont végétal). Tous ces
  sélecteurs ont le même aspect (en-tête « catégorie · nom », liste surgissante,
  vignette du type ; `zones/ruban/selecteur.rs`). Composant : Modifier (famille dans
  l'éditeur), Dupliquer, « + Nouvelle famille de composant… » ; un composant végétal
  (famille de la catégorie Végétation) ne propose que les types végétaux ; poutre : Dupliquer. Plusieurs éléments sélectionnés : un sélecteur par
  sorte d'élément présente (murs, murs composés, éléments horizontaux, portes et
  fenêtres, ouvertures libres, composants, terrains, garde-corps, arbres), même si
  la sélection en mélange plusieurs ; « Types variés » quand les types diffèrent, et
  le type choisi s'applique à tous les éléments de cette sorte. Les dessins 2D
  gardent leur sélecteur de type de trait. Sous les sélecteurs, Propriétés montre le
  premier élément sélectionné ; ce qui y change est reporté sur les autres éléments
  sélectionnés de même sorte (même collection ; un mur seul et une couche de mur
  composé diffèrent, comme deux formes d'annotation), champ par champ, en une seule
  étape d'annulation. Le nom, l'identité, le rattachement et la géométrie propre de
  chacun (axe, contours, tracé, position, sommets…) ne sont jamais reportés. Même
  règle et même code (`commandes::report`) que dans l'éditeur de familles.
- **Modifier** propose déplacement, copie, rotation, alignement des axes et
  ajustement de l'extrémité d'un mur sur l'axe d'un autre. Ctrl+clic constitue une
  sélection multiple, surlignée dans la vue. On peut aussi
  tracer un rectangle en maintenant le bouton gauche et en glissant depuis le vide
  (un clic bref désélectionne seulement) : de
  gauche à droite (bleu), seuls les éléments entièrement inclus sont retenus ; de
  droite à gauche (vert), tous les éléments touchés sont retenus. Ctrl ajoute à la
  sélection ; Échap ou clic droit annule le rectangle. Les objets visibles à travers
  d'autres sont inclus, tandis que les éléments masqués et les parties découpées
  sont exclus. Le glissement sur un objet conserve la navigation 3D. Copier un assemblage recrée les
  identifiants de ses couches et ouvertures. Les repères de coupe/élévation et les
  quadrillages se sélectionnent aussi en plan, ainsi que les annotations dans leur
  vue ; en coupe et en élévation, les niveaux et les limites de propriété se
  sélectionnent sur leur trait ; leurs propriétés sont accessibles dans Modifier.
  **Copier-coller entre projets natifs.** Sélectionner les objets, faire Ctrl+C,
  ouvrir le fichier de destination et faire Ctrl+V. Les copies gardent leur position
  dans le repère du projet et les types nécessaires sont repris. Pour les dessins
  et les annotations, ouvrir la vue 2D de destination avant de coller. Dans le
  fichier d'origine, Ctrl+V propose toujours le niveau de destination.
  **Présélection et Tab** (comme Revit) : au survol, l'élément qui serait pris a ses
  arêtes vues et ses contours coupés surlignés en bleu, sans teinte de ses surfaces
  (pas dans le style Réaliste) ; s'il y en a plusieurs sous le curseur, une bulle « nom · 1/3 ·
  Tab » l'indique, Tab passe au suivant (couche d'un mur composé comprise) et le clic
  prend celui qui est surligné. Un objet se vise à 6 pixels près (rayons lancés
  autour du curseur) ; en plan, un élément horizontal (dalle, terrain, toiture) passe
  après un mur ou un poteau proche : cliquer près d'un mur posé sur une dalle prend le
  mur, Tab donne la dalle. Même cycle dans l'éditeur de familles (textes et traits,
  cotes, formes, volumes, plans de référence). Paramètres → Dessin → « Sélectionner
  par les faces vues » (coché par défaut) : décoché, un élément ne se prend que près
  de ses arêtes vues ou s'il est coupé ; un clic sur la surface vue d'une dalle ou d'un
  terrain sous la coupe ne le sélectionne plus.
  Un élément 2D (trait, polyligne, cote, niveau) se vise à moins de 5 pixels de son
  tracé, un texte dans son cadre : l'intérieur d'une polyligne ou d'une région ne
  vise rien et laisse sélectionner ce qui est dessous ; la fenêtre de sélection
  teste aussi les traits (croisement : un trait touché ; gauche à droite : tous les
  traits dedans). Une coupe ou une élévation sélectionnée montre le sélecteur des
  types de vue de sa sorte (le type choisi règle aussi l'échelle) ; un niveau, son
  en-tête « Niveau · Générique » (pas de type de niveau), son nom et son altitude. Les cotes liées gardent
  leurs références : leur décalage est éditable dans leurs propriétés. Supprimer (icône de
  Modifier, touche Suppr ou Retour arrière hors tracé) agit tout
  de suite, couches et ouvertures hébergées comprises ; les cotes associées et
  étiquettes de l'élément sont conservées, détachées (cote figée en points fixes,
  étiquette devenue texte) ; Ctrl+Z rétablit. Un niveau
  encore utilisé ne peut pas être supprimé.
- **Propriétés du type** : sous les propriétés de l'occurrence, une section montre
  celles du type de la sélection (couches d'un mur composé ou d'un élément horizontal,
  dimensions et matériaux d'une porte ou fenêtre, poutre, composant, garde-corps,
  terrain, type de coupe ou d'élévation). Un type est partagé : la section est grisée ;
  un double-clic la rend modifiable, avec « Modifie les N éléments de ce type » et
  Terminer pour la reverrouiller. La modification touche tous les éléments du type
  (murs composés reconstruits, dimensions des portes et fenêtres, hauteur et
  remplissage des garde-corps recopiés ; ceux-ci sont grisés dans l'occurrence d'un
  garde-corps typé) en une seule étape d'annulation, écrite à la fin de la saisie ou
  du glissement. Sélection de types différents : « Types variés », rien à modifier.
  Sans section, faute de type : ouvertures libres, poteaux, poutres et garde-corps
  sans type, escaliers, pièces, plans et vues 3D, annotations.
- Le panneau Propriétés ne montre que les informations de la sélection (type,
  paramètres, couches, sommets d'un élément horizontal). Les commandes sont ailleurs :
  Cadrer, Isoler et Masquer dans le groupe Visibilité de Modifier (touches F, I, H) ;
  dans la barre d'options en haut de la vue, les réglages de Déplacer, Copier,
  Tourner, Aligner et Ajuster, et les commandes propres à la sélection : dissocier
  une couche ou prendre son assemblage, associer un mur à un assemblage, jonctions
  et haut des murs (attache à une toiture, priorité d'une couche aux croisements),
  mise à jour depuis le type, trémie ou contour rectangulaire d'un élément
  horizontal. Modifier un contour réinitialise ses pentes par arête.
- **Profil d'un mur** (comme « Modifier le profil » de Revit) : sélectionner un mur
  droit (ou une couche : tout l'assemblage), puis **Modifier → Modifier tracé** en vue
  3D, en coupe ou en élévation. Le contour d'élévation apparaît dans le plan du mur,
  à partir du rectangle base-haut ; il se modifie avec les outils de tracé des
  contours (glisser sommets et côtés, Polygone, Rectangle ; un contour intérieur fait
  un vide), accrochages sur la base, le haut, les bouts du mur et les niveaux.
  Entrée valide, **Réinitialiser le profil** rend le rectangle. Côtés droits seulement ;
  refusé sur un mur courbe, ou vu par la tranche. En plan, Modifier tracé garde le
  glissement des extrémités. Le profil reste en place quand le mur est allongé,
  raccourci ou retourné, et suit le mur déplacé ou tourné. Un mur à profil quitte ses
  toitures et ne s'y attache plus ; Scinder est refusé tant que le profil n'est pas
  réinitialisé. Hauteur des nomenclatures et quantités IFC : hauteur nominale
  (base-haut) ; volume : celui du profil.
- **Profilés de mur** (comme « Balayage » et « Profil en creux » de Revit) :
  **Modéliser → Construire → Profilé**. Le volet montre le sélecteur de type commun
  (relief ou creux, profil ou rectangle ; Dupliquer au survol, « + Nouveau type de
  profilé », et sans type « + Bandeau (relief) » ou « + Engravure (creux) »), puis la
  hauteur de pose et « Depuis le haut du mur ». Cliquer un mur (ou une de ses
  ouvertures) : le profilé court sur toute la longueur de la face du côté cliqué ; en 3D,
  en coupe ou en élévation à la hauteur du point cliqué, en plan à la hauteur des
  paramètres. Sans type dans le projet, le premier clic crée « Bandeau 200 × 50 ».
  Propriétés d'un profilé : nom, face, hauteur, depuis la base ou le haut, début, fin
  (« Toute la longueur du mur ») ; Propriétés du type : genre, profil, saillie ou
  profondeur et hauteur du rectangle, décalage, retrait aux bouts, matériau (relief),
  grisées et déverrouillées par double-clic. Un relief se sélectionne comme un
  élément ; un creux, retiré du mur, garde un volume invisible sélectionnable en 3D.
  Le profilé suit son mur (copie, suppression, mur déplacé ou modifié).
- **Raccords des murs droits** : l'onglet se forme quand les extrémités des lignes
  de contrôle se touchent, y compris avec une implantation sur une face et un angle
  aigu. Une tolérance de 0,01 mm absorbe seulement l'arrondi des coordonnées ;
  l'épaisseur ne sert plus de distance d'activation. Une arrivée en T demande le
  contact de l'extrémité avec la ligne de contrôle du mur rejoint. Des points séparés
  n'ajoutent aucun volume de raccord. La fusion des volumes réellement superposés
  reste active et les axes enregistrés ne sont pas déplacés.
- **Propriétés des murs** : le sélecteur de type est commun à la création et à
  la sélection, avec les mêmes catégories, aperçu et types du gabarit. Le nom est
  affiché parmi les propriétés, sous les contraintes de hauteur. La longueur suit
  la ligne d'implantation ; le volume est calculé sur le solide réel, raccords,
  intersections et ouvertures compris.
- **Trajectoires des murs** : la barre propose Sélection, Ligne, Rectangle, Arc
  et Cercle. Sélection reprend un trait existant de la vue en plan avec un aperçu ;
  les arcs restent courbes et le dessin d'origine est conservé. Un cercle sélectionné
  demande ensuite les deux limites du périmètre. Le mode Cercle utilise quatre clics :
  centre, rayon, début et fin du périmètre (sens antihoraire ; recliquer le début pour
  un cercle complet). Le rayon est un guide pointillé, sans volume de mur.
  Les murs courbes sélectionnés montrent leur ligne d'implantation courbe et trois
  poignées : début, point de passage et fin. Les glisser modifie la trajectoire avec
  accrochages, conserve les couches et se rétablit avec Ctrl+Z ; Échap annule le glissé.
- **Thème de l'interface** : le bouton ◐ près de Réduire choisit Clair, Sombre ou
  Système. Le choix est enregistré sur le poste ; Système suit le thème du système.
- **Plage de vue en plan** : les propriétés distinguent Plan de coupe, Limite
  basse et Limite haute (niveau et décalage). Entre le plan de coupe et la limite
  haute, les objets non coupés du niveau de la vue sont représentés en pointillés,
  notamment les poutres et plafonds. Pour un escalier qui traverse le plan de coupe,
  la portion comprise dans la plage haute est également en pointillés. Les objets rattachés à un autre niveau sont
  exclus, même si la limite haute utilise ce niveau comme référence.
- **Barre de vue** : le cube ouvre les styles visuels et l'icône soleil donne accès
  séparément aux ombres du soleil et à l'ombre ambiante. En plan, « Cadre » propose
  Rectangle (par défaut) ou Ligne pour tracer le contour. « Fond » permet de choisir
  une autre vue en plan du projet : ses traits et annotations apparaissent en gris
  derrière la vue courante et sont enregistrés avec celle-ci.
- **Volets latéraux** : glisser directement le titre de Propriétés ou de
  l'Arborescence pour détacher le volet dans une fenêtre native et le déplacer sur
  un second écran. Aucun bouton n'est nécessaire. Relâcher près d'un bord intérieur
  de la fenêtre principale le réancre de ce côté. Une fois détaché, son titre permet
  de le déplacer ; un double-clic sur le titre du contenu ou la fermeture de sa
  fenêtre le réintègre. Un clic droit sur le titre offre les autres emplacements.
  Le contenu reste lié au document et à la sélection courants, y compris dans
  l'éditeur de familles. « Paramètres → Général → Réintégrer les volets latéraux »
  retrouve les deux volets si un écran est débranché.
- **Ajuster / prolonger (`AJ`)** : cliquez un mur droit pour choisir son axe
  comme limite, puis cliquez près de l'extrémité d'un autre mur à modifier.
  La limite apparaît en orange et le résultat au survol en bleu, avant validation.
  La même limite reste active pour les murs suivants. Le mode « Prolonger seulement »
  interdit le raccourcissement. Échap ou clic droit efface d'abord la limite,
  puis termine l'outil ; Ctrl+Z annule une modification. Les assemblages droits
  sont traités avec toutes leurs couches. La case **Prolonger en angle** de la
  barre d'options ajuste les deux murs ensemble : cliquer près de chacune des deux
  extrémités à raccorder à leur intersection. Un cercle orange repère la première ;
  l'aperçu bleu montre les deux murs. Un seul Ctrl+Z annule tout le raccord.
  Les deux murs doivent être au même niveau. Les axes parallèles et les déplacements
  qui inverseraient le mur sont refusés. Le formulaire textuel d'Ajuster est supprimé.
- **Congé entre murs** : en plan, ouvrir **Modifier → Ajuster**, cocher **Congé** et
  saisir le rayon à l’axe, au milieu de l’épaisseur du mur. Cliquer la portion à
  conserver du premier mur, puis celle du second. Le survol montre le raccord
  avant de le poser. Les deux murs droits sont ajustés et un mur courbe tangent
  reprend leur type et leurs limites verticales. Ctrl+Z annule l’ensemble.
  Les murs doivent partager leur type, leurs limites et leur contexte. Pour un
  type composé asymétrique, raccorder une fin à un début pour faire coïncider les
  couches. Une baie qui empiète sur la partie coupée empêche le raccord.
  Pour redimensionner un congé, sélectionner le mur courbe puis glisser une poignée
  ou saisir sa cote de rayon. Le centre et les points de tangence se déplacent
  ensemble sur les deux murs droits.
- **Congé dans un tracé** : ouvrir **Modifier le tracé** sur une polyligne, une zone
  remplie ou une dalle, un sol, un plafond ou une toiture sans pente. Sélectionner
  un sommet entre deux traits droits, saisir le rayon et cliquer **Créer le congé**.
  Pour reprendre un congé, sélectionner son arc et cliquer **Redimensionner le congé**
  après avoir saisi le rayon. Valider le tracé pour appliquer l’opération.
- **Navigation des vues de famille** (toutes catégories) : mêmes gestes que les vues
  de projet — molette pour zoomer vers le curseur, bouton central maintenu pour
  déplacer la vue, double-clic central (ou F, ou Cadrer dans la barre de vue) pour
  retrouver la famille. Le rendu est celui des vues de projet (même moteur, même
  caméra orthographique, même fond, même style visuel, mêmes traits et textes) :
  changer le style ou le fond change aussi les vues de famille.
  La barre sous la vue porte l'échelle de la vue (1:20 par défaut) : les textes des
  familles modélisées ont leur hauteur en mm du papier à cette échelle ; cartouches
  et étiquettes sont dessinés en mm du papier (échelle 1:1, non réglable). Plan,
  Coupe et Élévation conservent chacun leur zoom, leur déplacement et leur échelle ;
  ces réglages ne modifient pas la famille. Les outils de dessin ont le bandeau de
  dessin des vues de projet.
- **Éditeur de familles d'ouvertures (à la manière de Revit)** : portes et fenêtres
  sont le même objet ; la catégorie (Porte / Fenêtre) de la famille range son type
  dans l'onglet voulu du sélecteur. Accès : « Éditer la famille… » (barre d'options
  d'une ouverture sélectionnée) ou, au placement, « Éditer la famille… » /
  « Nouvelle famille… » sous le sélecteur de type (gabarit Porte ou Fenêtre selon
  l'onglet), ou depuis la rubrique Familles de l'arborescence du projet (Portes,
  Fenêtres : clic pour ouvrir ; « Nouvelle porte… », « Nouvelle fenêtre… »,
  « Charger une famille… » pour un fichier `.bef`). L'éditeur s'ouvre dans
  un onglet « Famille … » (« * » : modifications non chargées dans le projet ;
  plusieurs familles s'ouvrent chacune dans son onglet, rouvrir un type déjà ouvert
  active son onglet) : le
  panneau Propriétés montre la famille (type, paramètres, contraintes, plans,
  volumes, extrusions, symboles) et ses commandes (« Charger dans le projet »,
  « Nouveau type », « Enregistrer sous… » un fichier de famille, « Ouvrir… ») ;
  l'arborescence montre ses vues (clic : ouvrir), paramètres, plans, volumes,
  extrusions, symboles (clic : sélectionner) et les familles du projet. Dans
  l'onglet, Ctrl+S charge la famille dans le projet ; Ctrl+Z / Ctrl+Maj+Z et les
  flèches Annuler / Rétablir agissent sur la famille seule (sa propre pile, un
  glissement ou une saisie font une étape) ; un autre onglet ramène aux
  vues sans perdre la famille ; fermer l'onglet avec des modifications demande de
  les charger, de les abandonner ou d'annuler. La famille vit dans un mur générique :
  - plans de référence tracés par deux points (outil « Plan de référence » : le
    plan passe par le premier point, vertical ou horizontal selon la direction
    dominante du tracé), sur trois axes (largeur, épaisseur, hauteur ; « Centre » et
    « Bas » fixes, « Extérieur » et « Intérieur » suivent les faces du mur hôte) ;
  - paramètres à formules (`Largeur - 2 * Dormant`), de portée **Type** (valeur de
    la famille), **Occurrence** (chaque ouverture placée la règle dans Propriétés,
    « Défaut » reprend la formule) ou **Partagé** (valeur commune du projet, table
    « Paramètres partagés du projet » ; « Depuis le projet… » réutilise un paramètre
    partagé existant ; `Largeur`, `Hauteur` : cotes du type, `Epaisseur` : mur) ;
    chaque paramètre est une **longueur**, un **oui/non** (case à cocher ; « Visible
    si » masque un volume ou une extrusion, un vide masqué ne perce plus) ou un
    **matériau** du projet (« Matériau par » donne sa couleur au volume) ; les
    paramètres d'occurrence oui/non et matériau se règlent aussi par ouverture ;
  - contraintes de distance (cote libellée par un paramètre ou une formule ; à la
    pose, le plan visé se colore en bleu, en rouge s'il n'est pas parallèle, et une
    cote provisoire le relie au plan déjà choisi) et
    d'égalité (EQ), résolues axe par axe par priorité décroissante (0 à 9 ; à
    égalité, la plus ancienne) : une contrainte incompatible est écartée et signalée
    en rouge ; un plan non contraint garde sa position dessinée ;
  - volumes rectangulaires (glisser) et extrusions de profils quelconques (cliquer
    les sommets, recliquer le premier ou clic droit pour fermer), pleins
    (menuiserie, vitrage, panneau, appui) ou vides ; chaque sommet ou face se
    verrouille sur le plan le plus proche, avec un décalage au-delà de 7 px ;
  - éléments 2D (polyligne ancrée aux plans, arc par trois points, cercle, spline, texte) en plan ou en élévation,
    affichés dans les vues du projet et sur les feuilles : en plan, ceux des
    ouvertures du niveau ; en coupe ou élévation, ceux des ouvertures vues de face.
  Vues élévation intérieure, plan et coupe, ouvertes depuis l'arborescence. Comme
  dans le projet, la sélection est le mode par défaut : Échap abandonne la saisie
  en cours, puis revient à la sélection, puis vide la sélection ; recliquer l'outil
  actif du ruban y revient aussi.
  Comme dans le projet : Ctrl+clic ajoute ou retire un élément ; glisser hors
  d'un élément trace une fenêtre (gauche → droite : éléments entièrement dedans ;
  droite → gauche : éléments touchés ; Ctrl : ajouter) ; Suppr supprime toute la
  sélection (les plans encore utilisés restent). Les cotes ont le dessin des cotes
  du projet (attaches, traits obliques) ; glisser une cote ou son texte déplace sa
  ligne, enregistrée dans la famille. L'accrochage est le moteur du projet
  (`saisie/moteur_accrochage.rs`), avec les mêmes types de points, marqueurs, guides,
  délai de repérage et saisie au clavier ; les plans de référence y sont des droites
  (croisements, point proche, perpendiculaire), avec les contours des formes et les
  éléments 2D de la vue ; en vue 3D, il travaille dans le repère du plan de dessin
  actif ; la molette zoome du même pas que les vues.
  En sélection, l'élément choisi porte des **poignées** : sommets d'un
  profil ou d'un symbole (glisser : réaccroché au plan le plus proche ; clic droit :
  retirer), milieux d'arêtes (glisser : insérer un sommet), milieux des faces d'un
  volume (glisser : reverrouiller la face). Un clic dans un objet le choisit avant
  les plans qui le traversent (les plans se choisissent hors des objets).
  Plusieurs éléments de même sorte sélectionnés (volumes, formes à profil, éléments
  2D de même forme) : Propriétés montre le premier, et un paramètre modifié l'est sur
  tous (par exemple décocher « Moyen » dans la visibilité de cinq volumes). Seul le
  champ changé est reporté ; le nom et la géométrie de chacun (faces, profil,
  sommets, ancrage) restent. Même règle et même code que dans le projet
  (`commandes::report`).
  Une polyligne a son **type de trait**, comme dans le projet : sélecteur de
  l'outil Polyligne 2D (et Rectangle) pour les tracés créés ; à la sélection, un
  sélecteur pour tous les segments des polylignes choisies (« Types variés » s'ils
  diffèrent) et, pour une seule polyligne, le type de chaque segment.
  **Modifier** (onglet Modifier, groupe Édition) entre dans le tracé de l'élément
  sélectionné seul (polyligne, arc, cercle, spline ou profil d'une forme) : mêmes
  poignées, la sélection ne change plus au clic, un clic sur un segment de
  polyligne le choisit (surligné) et le sélecteur de Propriétés ne change que lui ;
  Échap ou un nouveau clic sur Modifier termine.
  L'**onglet Modifier** agit sur la sélection par points cliqués dans la vue,
  avec l'accrochage, l'aperçu en pointillés et le clic droit (revenir d'un point,
  puis quitter) communs : Déplacer, Copier, Tourner, Symétrie, Échelle,
  **Réseau** (point de base puis deuxième exemplaire, ou dernier exemplaire si
  « longueur totale » est cochée ; nombre, original compris, dans Propriétés) et
  **Réseau polaire** (centre, direction de départ, direction du deuxième ou du
  dernier exemplaire). Un réseau est une seule étape d'annulation ; s'il est refusé
  pour une copie, aucune n'est créée. **Aligner** : cliquer la référence (plan de
  référence de la vue ou arête d'un élément, surlignée au survol), puis, clic par
  clic, l'arête parallèle d'un volume, d'une forme ou d'un élément 2D : l'élément
  glisse perpendiculairement jusqu'à la référence (un alignement = une annulation ;
  clic droit : changer de référence). Limites communes : un volume rectangulaire ne
  tourne que par quarts de tour et ne se reflète que par un axe horizontal ou
  vertical ; une forme esquissée dans une autre vue ou posée sur un plan (`support`) ne
  se transforme pas. Pilote : `famille_outil reseau 5 total` (nombre, `pas` ou `total`),
  `famille_outil reseau_polaire 6`, `famille_outil aligner`, puis des clics `saisie`.
  **Formes guidées** (extrusion par chemin, raccordement, raccordement par chemin) :
  le chemin se règle dans Propriétés (points H, V, D ; case « arc » : le point est
  le passage d'un arc par trois points avec ses deux voisins, discrétisé en cordes de
  5° au plus ; « Chemin fermé » pour l'extrusion par chemin) ou se trace dans la vue :
  « Tracer le chemin dans la vue » (Propriétés de la forme) ou `famille_outil chemin`.
  Le premier clic est l'origine de la section ; les clics suivants, accrochés comme
  ailleurs, donnent H et V dans le plan de la vue (D = 0) ; A : le prochain clic est
  un passage d'arc ; clic sur le premier point : fermer ; Entrée ou clic droit :
  terminer ; Retour arrière : retirer le dernier point ; Échap : terminer, comme Entrée. Le chemin
  tracé remplace celui de la forme (une annulation) s'il est valide, sinon le tracé
  reste et l'erreur s'affiche. Aux changements de direction, les sections sont en
  onglet exact (plan bissecteur) ; un virage de plus de 150° ou un profil trop grand
  pour un tronçon (onglets qui se recouvrent) est refusé. Sur un chemin fermé non
  plan, le vrillage du repère est réparti sur les tronçons. Le profil d'arrivée d'un
  raccordement peut compter un autre nombre de sommets que le profil initial
  (correspondance automatique : centres alignés, premier sommet le plus proche, puis
  abscisse curviligne) et peut être « verrouillé sur les plans » : chaque sommet suit
  un plan de référence et un décalage, donc les paramètres et formules, comme le
  profil initial. Un raccordement ne se ferme pas (ses deux profils diffèrent).
  **Plans tournés** (Propriétés, « Plans tournés ») : un plan de référence d'orientation
  libre part de son hôte et pivote autour de la droite d'appui (hôte ∩ appui) d'un
  angle dessiné ou d'une cote angulaire (bouton ∠) libellée par un paramètre ; ils
  s'enchaînent (hôte ou appui tourné). Dans les vues planes, leur trace est tiretée
  avec l'angle. « Plan par 3 points » (vue 3D) : trois points accrochés (sommets des
  solides, plan actif) ; le plan devient un plan tourné autour de la droite d'appui
  qu'il contient, sinon il est refusé. **Plan de dessin** (barre sous la vue) : Sol par
  défaut, un plan de référence (les formes posées dessus le référencent et le suivent)
  ou « Face d'un solide… » puis clic en vue 3D (repère figé). En vue 3D, le plan actif
  porte une grille ; les outils de formes y saisissent le profil (clics projetés sur le
  plan, accrochage dans son repère ; retour au premier sommet ou clic droit pour fermer).
  Dans une vue plane, seuls Sol et les plans d'axe parallèles à la vue se choisissent
  (refus avec message sinon) ; la profondeur des formes part du plan choisi.
  Les valeurs d'essai font fléchir la famille ; « Enregistrer le type » met à jour
  le type et ses ouvertures (et les paramètres partagés du projet), « Nouveau type »
  l'affecte à l'ouverture (ou au prochain placement). Dans la maquette, les solides
  forment la menuiserie et les vides percent le mur à la place de la baie
  rectangulaire. Une ouverture placée se **retourne** (intérieur ↔ extérieur) ou
  s'**inverse** (main gauche ↔ droite) dans Propriétés. Gabarits : Fenêtre (baie,
  dormant, vitrage, appui en pente esquissé en coupe, triangle d'ouverture) et Porte
  (baie, dormant, vantail, débattement en plan, triangle en élévation). Limites :
  murs droits, profils polygonaux (arcs discrétisés dans les symboles seulement).
- **Nomenclatures** : la ligne « Paramètres » ajoute une colonne par paramètre des
  familles (type, occurrence, partagés) ; pour une ouverture, la valeur tient compte
  de ses valeurs d'occurrence et des paramètres partagés du projet (longueurs en mm,
  oui/non, nom du matériau) ; ces colonnes distinguent les groupes.
- **Choix du type au placement** : l'outil Ouverture affiche en tête de Propriétés
  des onglets Porte / Fenêtre / Libre et le type à placer ; un type impose ses
  cotes, son nom et sa famille ; l'outil garde le dernier type choisi. Onglet
  Libre : « Nouveau type aux cotes du ruban » crée à la pose un type « Ouverture
  L×H » (famille d'un seul vide) ; le gabarit livre « Ouverture libre 90 × 210 ».
  Une commande `ouverture` sans type reçoit le type du genre aux mêmes cotes, créé
  au besoin depuis le catalogue (porte 1 vantail, fenêtre OF 2 vantaux, vide).
- **Escalier** (Modéliser) : la ligne de foulée se trace avec le moteur du dessin 2D
  dans le plan ouvert (départ, un sommet par palier, arrivée ; Entrée ou clic droit
  pour finir) : droit, quart tournant ou demi-tournant selon le tracé, palier carré de
  la largeur à chaque sommet intermédiaire. Il monte du niveau du plan au niveau
  immédiatement au-dessus (sinon 2,80 m) ; le nombre de contremarches suit la
  hauteur de marche visée du ruban, un palier compte pour une marche, le giron
  partage la longueur des volées. Propriétés : niveaux de départ et d'arrivée (ou
  hauteur libre), décalage, largeur, hauteur de marche visée, paillasse et sous-face.
  Le choix **Crantée** ou **Lissée** se règle à la création ou dans les propriétés
  d’un escalier sélectionné. En mode lissé, le dessous monte en continu sous les
  volées, y compris les marches balancées, et reste horizontal sous les paliers.
  Les marches restent en place et le changement est annulable. Le calcul est
  affiché (contremarches, giron, paliers, Blondel 2h + g, signalé hors confort :
  60 à 65 cm, h ≤ 20 cm, g ≥ 22 cm). Le plan représente les marches et les paliers.
  En mode **Marches balancées**, chaque sommet marque un tournant. Le tracé reste
  libre jusqu'à Entrée ou clic droit. L'**usage** (Logement privé, Partie commune,
  ERP) se choisit dans le volet Propriétés (Paramètres de l'escalier) ou la barre
  d'options du tracé, puis dans les propriétés de l'escalier sélectionné : la ligne de foulée,
  sur laquelle le giron est constant et la longueur verrouillée, passe à 0,50 m
  (logement, partie commune) ou 0,60 m (ERP) de la rive intérieure de chaque
  tournant, à mi-largeur si l'emmarchement est plus étroit que le double ; l'aperçu
  la dessine en tirets. Limites signalées : hauteur de marche ≤ 18 cm et giron ≥ 24 cm
  (logement privé), ≤ 17 et ≥ 28 (partie commune), ≤ 16 et ≥ 28 (ERP), Blondel 60 à
  65 cm ; en ERP, volée droite de plus de 25 marches. L'aperçu pose les marches tournantes au giron
  visé le long de la foulée (celles qui tiennent sur le tracé déjà dessiné), compte
  les marches posées sur les marches à poser et la longueur restante, et signale un
  giron de rive inférieur à 100 mm. L'escalier se crée sans garde-corps.
- **Garde-corps** (Modéliser) : élément indépendant, tracé en plan (hauteur,
  décalage, remplissage barreaudage, panneau plein ou vitrage, **hôte**) ; main
  courante, lisse basse, montants aux sommets et tous les 1,5 m au plus, barreaux
  tous les 110 mm. L'hôte (Aucun, Escalier, Terrain, Dalle, Mur) se choisit dans les
  paramètres de l'outil ; l'élément de ce genre est pris sous le milieu du premier
  segment tracé. Sa base suit l'hôte (décalage en plus) : nez de marche de la rive
  de l'escalier, horizontale sur les paliers ; terrain naturel ; dessus d'une dalle,
  d'un sol ou d'un terre-plein ; haut d'un mur (muret, acrotère). Sur un escalier, le
  garde-corps prend le côté le plus proche du tracé à 50 mm du bord : son tracé est
  recalculé depuis l'escalier (largeur, tracé, déplacement) ; côté et retrait se
  règlent dans les propriétés, où l'on peut aussi détacher le garde-corps de son
  hôte. Un escalier seul sélectionné propose aussi, dans la barre d'options, des
  garde-corps Deux côtés, Gauche ou Droite (un par côté au plus). Un garde-corps suit
  son hôte quand celui-ci est déplacé, copié ou supprimé ; posé sur un escalier, il
  ne se déplace ni ne se copie seul. Escaliers et garde-corps s'exportent en IFC
  (IfcStair, IfcRailing) et entrent dans les nomenclatures.
- **Annuler / Rétablir**, Ctrl+Z et Ctrl+Maj+Z, ont un historique propre à chaque
  document. Les flèches après Sortie annulent ou rétablissent une étape ; leurs
  flèches donnent accès à la liste pour remonter ou rétablir plusieurs étapes.
  Les intitulés décrivent les éléments modifiés lorsqu'ils peuvent être identifiés.
  Un glissement est regroupé en une seule modification. L'historique
  retient jusqu'à 100 instantanés, gardés compressés (environ 6 fois plus petits que
  le projet), dans la limite de la mémoire réglée dans Début → Paramètres (64 Mo par
  défaut, de 16 à 4 096) ; les 10 derniers restent toujours, quelle que soit leur
  taille.
- **Enregistrer / Enregistrer sous** valident le modèle et remplacent le fichier
  atomiquement. Sur poste, chaque modification appliquée écrit une copie `.recuperation.bem`.
  À la réouverture, l'application propose de la restaurer. Enregistrer ou fermer
  explicitement sans enregistrer supprime cette copie de récupération.
- **Dessin 2D** (Documenter) : polyligne, spline et cercle se tracent
  directement dans la vue native ouverte, à la manière de CADCraft ou d'AutoCAD.
  Il n'y a plus d'outil Arc : un arc est un segment de la polyligne. Alt+clic donne
  la fin de l'arc (son début est le dernier sommet), puis un clic donne son point de
  passage, ou une valeur tapée suivie d'Entrée son rayon (petit arc, bombé du côté
  du curseur ; au moins la moitié de la distance entre les deux points). La
  polyligne reste un seul objet : contour fermé, remplissage, types de trait,
  accrochage au centre et aux extrémités de l'arc. Remplissage d'une polyligne
  fermée (Propriétés) : motif de coupe d'un matériau, ou motif choisi avec sa
  **couleur** et un **fond** facultatif (aplat ou hachures, et sa couleur) dessiné
  dessous. **Masque les éléments coupés** : cochée, la région est dessinée au-dessus du
  modèle (murs et éléments coupés, poché, arêtes vues, symboles des menuiseries) et
  sous les annotations (textes, cotes, quadrillages, ses propres traits) ; décochée
  (par défaut), elle passe sous les éléments coupés. À l'écran, les traits du modèle
  sont retirés sous une région masquante ; dans les feuilles et les exports, l'ordre
  de tracé suffit. Types de trait **de couleur** (gabarit : Continu rouge, bleu, vert, Axe rouge, Tirets
  bleus ; sélecteur de couleur de la fenêtre des types de trait) : la couleur du type
  est celle des traits à l'écran, dans les feuilles et les exports (SVG, PDF ; DXF :
  indice AutoCAD de base le plus proche) ; noir : suit le thème à l'écran. Type de trait **Lignes invisibles** (gabarit ; case « Invisible » de la
  fenêtre des types de trait) : le segment n'est ni affiché ni imprimé ni exporté,
  mais se sélectionne et apparaît en orange quand sa forme est sélectionnée (le
  remplissage d'une forme sélectionnée est teinté, son motif reste lisible). Dans Modifier le tracé, un arc
  suit ses sommets, se scinde en deux arcs du même cercle, s'inverse par symétrie,
  et Propriétés donne son rayon et permet de le rendre droit.
  Clic : point suivant ; clic droit, Entrée ou Espace : terminer ; F puis Entrée :
  fermer la polyligne ou la spline ; Échap : effacer la saisie, sinon terminer comme
  Entrée et quitter l'outil. La ligne enchaîne les segments ; le cercle
  se donne par centre et rayon ; la spline
  passe par ses points (Catmull-Rom centripète). Accrochages : extrémité, milieu,
  centre, quadrant, intersection, perpendiculaire et point proche, sur les dessins
  de la vue et, en plan, sur les contours et axes des murs, les contours des éléments
  horizontaux du niveau et les quadrillages. Sans accrochage, repérage polaire tous
  les 45° ; Maj force l'orthogonal. Marqueurs, communs aux vues du projet et aux
  familles : carré (extrémité), triangle (milieu), cercle (centre), losange
  (quadrant), croix (intersection), équerre (perpendiculaire), sablier (proche). Au clavier, la ligne de commande en bas de la vue
  reçoit `x,y` ou `x;y` (absolu), `@dx,dy` (relatif), `d<angle` ou `@d<angle`
  (polaire depuis le point précédent) ou une distance seule (dans la direction du
  curseur), dans l'unité d'affichage. Chaque forme achevée devient une annotation
  de la vue. Le même moteur (`dessin2d.rs`) trace les murs (ligne, rectangle, arc,
  cercle ; voir le README) : un arc donne un mur courbe (`axe` en arc), un cercle
  complet deux demi-cercles ; chaque forme constitue une seule étape d'annulation.
  Les éléments horizontaux (dalle, sol, plafond, toiture) l'utilisent aussi :
  polygone, rectangle ou cercle sur le plan de leur altitude.
- **Documenter** crée aussi textes, zones rectangulaires, cotes et étiquettes
  dans la vue native ouverte. **Texte** (Annoter) : un clic sur le point accroché
  aux géométries de la vue (extrémités, milieux, intersections, comme les traits
  d'annotation ; repère orange au survol) ouvre un champ de saisie à cet endroit, à
  la taille du texte imprimé ; on y tape le contenu (Maj+Entrée : nouvelle ligne),
  Entrée ou Valider le crée (une étape d'annulation), Échap ou le clic droit
  abandonnent ce texte, un clic ailleurs le crée et en commence un autre. L'outil
  reste actif ; un second Échap le quitte. Pendant la saisie, Propriétés montre le
  même contenu et « Insérer un champ » ({projet}, {vue}). Un double-clic sur un texte
  existant ouvre le même champ, prérempli ; Entrée remplace son contenu (une étape
  d'annulation) et revient à la sélection. **Étiquette** : un clic
  sur un mur, un élément horizontal, un poteau, une poutre ou un élément importé pose
  son étiquette (son nom) au point cliqué ; le nom de l'élément visé s'affiche au
  curseur ; l'outil reste actif, Échap ou le clic droit le quittent. Avec un mur sélectionné, une cote référence ses
  extrémités ; sinon ses points sont fixes. Une référence supprimée est signalée
  en rouge, sans supprimer silencieusement la cote.
- **Feuilles** (Documenter, groupe Documents, ou l'arborescence) ouvre un jeu de
  feuilles dans un onglet : toutes ses feuilles l'une sous l'autre, comme les pages
  d'InDesign, avec leurs cartouches (projet, nom, cartouche libre, échelles,
  numéro). Glisser un plan, une coupe ou une élévation depuis l'arborescence sur une
  feuille la place, centrée sous le curseur ; glisser une vue placée la déplace ;
  double-clic l'ouvre ; Suppr la retire (ou supprime la feuille choisie). La page en
  pointillés ajoute une feuille. Glisser le titre d'une feuille (au-dessus de la page)
  la remet à un autre rang du jeu (barre bleue d'insertion) ; dans l'arborescence,
  glisser une feuille au-dessus ou au-dessous d'une autre la déplace, la déposer sur
  le nom d'un jeu la met à la fin de ce jeu. Ctrl+Z annule. Molette : zoom ; glisser le fond : défiler. Les
  réglages sont dans Propriétés, sans boîte de dialogue : nom du jeu (Entrée pour
  renommer) lorsque rien n'est sélectionné ; feuille (numéro, nom, format A0 à A4,
  paysage/portrait, dimensions) ; vue placée (échelle et position).
  **Dessiner sur une feuille** : avec un jeu ouvert, les outils du ruban Documenter
  s'appliquent au papier (mm, origine en bas à gauche) ; ceux qui ne s'y appliquent pas
  sont grisés. Leurs réglages sont dans la palette de Propriétés, comme ailleurs ; un
  outil actif ouvre le bandeau de dessin en haut à gauche (polyligne : Fermée ; Valider,
  Annuler), consigne et messages s'affichent dessous. Sans outil, pas de consigne.
  **Texte** : clic, frappe en place, Entrée valide, Maj+Entrée passe à la ligne, Échap
  abandonne ; hauteur réglée dans la palette ; champs `{projet}`, `{feuille}`,
  `{numero}`. **Polyligne** : un clic par sommet, Entrée ou double-clic pour finir, clic
  sur le premier sommet pour la fermer. **Cercle** : centre puis un point. Polylignes et
  cercles prennent le type de trait de la palette. Les points s'accrochent aux coins du
  papier, des marges, des cartouches et aux sommets des annotations ; Maj contraint à
  l'horizontale ou à la verticale. Échap annule le tracé, puis termine l'outil.
  **Cartouche** (groupe Documents) : famille choisie dans la palette, puis chaque clic
  en pose un, centré sur le curseur et aimanté aux marges, aux vues, aux tableaux et aux
  autres cartouches (cadre en tirets sous le curseur) ; l'outil reste actif. Une feuille
  porte autant de cartouches que voulu, aucun possible. Une nouvelle feuille reprend
  les cartouches de la dernière feuille du jeu ; la première feuille d'un jeu reçoit le
  cartouche standard en bas à droite.
  **Modifier** : Déplacer et Copier (point de départ, point d'arrivée), Tourner (centre,
  direction de départ, direction d'arrivée) et Symétrie (deux points de l'axe)
  s'appliquent à l'objet choisi sur la feuille ; sans objet choisi, le premier clic le
  choisit. Vues placées et tableaux se déplacent seulement, cartouches se déplacent et
  se copient, annotations acceptent tout (un texte tourné ou reflété garde son sens de
  lecture). Points accrochés comme pour le dessin, Maj orthogonal, Échap termine.
  En sélection, un cartouche ou une annotation se choisit d'un clic (une annotation par
  son trait, un texte par son cadre), se glisse à la souris, se retire par Suppr ou
  Modifier → Supprimer. Propriétés ne porte que des propriétés : cartouche (famille,
  position du coin bas gauche), annotation (texte, hauteur, points, type de trait,
  fermeture). Double-clic : éditeur de la famille du cartouche (elle lui reste affectée,
  un renommage suit sur tous les cartouches posés), modification d'un texte en place.
  Annotations et cartouches sont dans les exports PDF, SVG, DXF et DWG de la feuille.
  L'arborescence liste tous les jeux, toutes
  leurs feuilles et, sous chaque feuille, ses vues placées (clic : ouvrir la vue) ; clic
  sur une feuille pour l'amener à l'écran. La recherche garde un jeu entier si son nom
  correspond, une feuille si son titre ou une de ses vues correspond. Un fichier
  Revit converti (Début → Importer) apporte ses plans d'étage, coupes, élévations et
  feuilles (voir MODELE.md, conversion depuis Revit).
  L'arborescence propose la création et la duplication de jeux ; ses menus contextuels
  ajoutent une feuille, exportent un jeu ou une feuille et ouvrent l'éditeur de cartouche.
  Le pilote permet de lister les jeux
  (`feuilles`), sélectionner un jeu ou une feuille (`selection_feuille {"jeu":"Plans","feuille":"id"}` ;
  ajouter `"vue":0` pour une vue placée, `"annotation":0` pour une annotation,
  `"cartouche":0` pour un cartouche) et lire la sélection (`proprietes_feuille`).
  L'outil MCP `application_modifier_feuille` ou `editer` permet de modifier les données
  d'une feuille ; enregistrer ensuite le projet pour conserver la modification.
- **Nomenclatures** (Documenter ou l'arborescence) : quantités par catégorie,
  regroupées par type ou détaillées par élément, colonnes au choix (catégorie, type,
  élément, niveau, nombre, longueur, hauteur, largeur, épaisseur, surface, volume net ;
  regroupées, nombre, longueur, surface et volume sont totalisés), export CSV.
  Glisser une nomenclature de l'arborescence sur une feuille y pose son tableau
  (titre, en-tête, lignes ; coin haut gauche sous le curseur), tenu à jour avec le
  modèle, déplacé à la souris, retiré par Suppr ; il est dans les exports PDF/SVG.
  Sous chaque feuille, l'arborescence liste aussi ses nomenclatures. Les
  nomenclatures posées sur les feuilles Revit ne sont pas encore lues à l'import.
- **Sortie → IFC4** (vue ReferenceView, géométrie tessellée, longueurs en mm, aires
  en m², volumes en m³) exporte :
  - la hiérarchie projet → `IfcSite` → `IfcBuilding` → niveaux ; terrains et limites
    de propriété sont contenus dans le site. Le site porte latitude et longitude si
    le projet a un lieu, l'altitude de référence si la cote NGF de l'origine est
    renseignée ; le nord du projet devient le `TrueNorth` du contexte. Les
    coordonnées E/N de l'origine ne sont pas exportées (système de coordonnées non
    connu du modèle) ;
  - les classes architecturales, les compositions et les relations d'ouverture ;
  - un type IFC (`IfcWallType`, `IfcSlabType`, `IfcCoveringType`, `IfcRoofType`,
    `IfcDoorType`, `IfcWindowType`, `IfcBeamType`, `IfcColumnType`,
    `IfcRailingType`) par type du projet utilisé, relié par `IfcRelDefinesByType` ;
  - les jeux `Pset_*Common` réduits aux valeurs que le modèle connaît : `Reference`
    (nom du type), `LoadBearing` faux pour un type de mur de catégorie Cloison,
    contremarches et giron de l'escalier (`Pset_StairCommon`), hauteur du
    garde-corps (`Pset_RailingCommon`). Rien n'est écrit pour une propriété
    inconnue (`IsExternal`, `FireRating`…), ni de `Pset_SpaceCommon` ;
  - les quantités `Qto_*BaseQuantities` (murs, dalles, sols, plafonds, toitures,
    portes, fenêtres, poutres, poteaux, pièces, garde-corps), calculées comme les
    nomenclatures : mêmes valeurs que `--quantites` et les colonnes de nomenclature ;
  - un style de surface par matériau (couleur et transparence de l'apparence), posé
    sur les faces des murs monocouches, de chaque couche des dalles, des poutres
    typées et des parts de composants, garde-corps et menuiseries qui ont un
    matériau ;
  - les jeux de couches des murs et des dalles par `IfcMaterialLayerSetUsage` : axe
    du mur (représentation `Axis`) au milieu de l'épaisseur, couche extérieure à
    gauche, empilement `NEGATIVE` depuis +e/2 ; dalles sans pente depuis le dessus de
    la première couche. Toitures et dalles en pente gardent le jeu de couches seul ;
  - les éléments importés dans leur classe IFC d'origine quand c'est une classe
    d'élément physique à neuf attributs (`IfcBeam`, `IfcColumn`, `IfcMember`,
    `IfcPlate`, `IfcWall`, `IfcSlab`, `IfcRoof`, `IfcCovering`, `IfcRailing`,
    `IfcStair`, `IfcRamp`, `IfcFooting`, `IfcFurniture`…, `PredefinedType`
    `NOTDEFINED`), sinon en `IfcBuildingElementProxy` (portes et fenêtres
    importées, classes Revit), catégorie en `ObjectType` ; leurs jeux lus à l'import
    réécrits tels quels (`IfcPropertySet` : mesures typées selon l'unité, `IfcReal`
    pour un autre nombre, `IfcLabel` sinon ; `IfcElementQuantity` pour un jeu de
    quantités), leur matériau (`IfcMaterial`, `IfcMaterialList` s'il y en a
    plusieurs) et leur couleur (`IfcSurfaceStyle`) ;
  - l'heure UTC de l'export dans l'en-tête (`FILE_NAME`).

  Les GUID IFC valides de la source sont préservés ; les autres sont générés de
  manière stable. `python3 tools/valider_ifc.py --donnees fichier.ifc` contrôle le
  schéma, chaque géométrie et la présence du site, des types, de `Pset_WallCommon`
  et de `Qto_WallBaseQuantities`.

L'exemple `samples/maison_exemple.bem` est construit depuis le gabarit par défaut
(`crates/echanges/examples/maison_exemple.rs`) : volume R+1 en béton et doublage isolé sous
toiture tuiles à deux pans, aile en ossature bois sous toiture végétalisée, auvent sur poteau,
terrasse bois et muret ; quatre types de murs, onze types de menuiseries, cloisons, douze
pièces, escalier et garde-corps, cotes et textes, deux coupes, quatre façades, trois vues
caméra, quatre nomenclatures et trois feuilles A2. `samples/essai_isolants.bem` (`examples/essai_isolants.rs`) sert à contrôler le dessin des isolants en plan et en coupe. L'exemple minimal `samples/maison_native.bem`, utilisé par les tests, contient deux niveaux, huit
murs, des ouvertures, deux planchers, une toiture, des murs attachés, des annotations,
une feuille A3 et une nomenclature. Les fichiers `samples/test_ifc4*.ifc` couvrent
également les conversions et les murs courbes.

## Géométrie et limites explicites

- Les angles droits/en L conservent les onglets existants. Aux croisements et aux
  raccords courbes, les volumes sont répartis par priorité : structure (30),
  isolation (20), finition (10), autre (0), puis identifiant pour départager. Une
  priorité explicite par mur/couche remplace cette valeur. Il ne s'agit pas d'un
  solveur de contraintes équivalent à Revit.
- Les toitures concaves à **pente uniforme sur toutes les arêtes** utilisent un
  squelette droit, y compris les noues. Les combinaisons concaves de pentes
  différentes ou d'arêtes sans pente sont refusées avec un message ; elles doivent
  être décomposées en plusieurs toitures. Les contours convexes gardent le calcul
  par arête existant.
- Sélectionner les murs, cliquer une ou plusieurs toitures, puis choisir
  **Terminer**. Une toiture sans recouvrement avec le mur reste liée, sans modifier
  le mur. Sous plusieurs toitures, le mur suit la sous-face la plus basse. Hors
  des emprises et au droit des trémies, le mur garde sa contrainte haute.
  **Détacher des toitures** retire tous les liens des murs sélectionnés.
  Supprimer une toiture ne retire que les liens vers cette toiture.
  Dans Propriétés, le décalage de la toiture cote le dessus à l’égout.
- Après chaque opération, les opérations booléennes des murs inchangés sont reprises
  de la mémoire (`noyau::csg_memoire`). Les arêtes jointes par matériau et
  l'assemblage de la scène sont recalculés en entier (mesures et suite :
  [SUIVI.md](SUIVI.md) §1 et tâche A8 de [ROADMAP.md](ROADMAP.md)). La copie de récupération n'est pas un journal
  incrémental ; un calcul qui n'a pas encore abouti n'y figure pas.
- L'export IFC utilise des corps tessellés (pas de solides paramétriques ni de
  restitution des familles Revit) et ne porte que les paramètres que le modèle
  connaît : ni phases, ni démolitions, ni classement feu ou acoustique. Un mur
  multicouche est un seul solide non coloré ; ses couches sont décrites par le jeu de
  couches. Les booléens lus à l'import sont réécrits en texte (« Vrai », « Faux »),
  et la valeur prédéfinie (`PredefinedType`) d'un élément importé n'est pas gardée.
- Les textes PDF/SVG sont vectorisés en contours, pas en texte sélectionnable.
  Le PDF d'une feuille respecte son format exact ; l'export d'une vue seule ajoute
  une marge. Imprimer à **100 %**, sans « ajuster à la page ».
- Le cadre de porte/fenêtre natif est une représentation simple. Les escaliers/garde-corps paramétriques par famille, les symboles,
  les légendes, la fusion d'import et la comparaison de réimportations ne sont pas
  disponibles. Les sections circulaires et les poutres inclinées ne sont pas prises
  en charge. Les outils non raccordés sont désactivés. Le reste à faire est tenu
  dans [ROADMAP.md](ROADMAP.md).
- Les feuilles natives s'ouvrent dans le gestionnaire de documents avec un aperçu ;
  elles ne constituent pas encore des onglets de dessin éditables comme les vues.

## Enregistrement et exports en arrière-plan

**Enregistrer** (Ctrl+S) un projet natif, **Sortie → IFC4**, **Sortie → Dessin PDF**,
l'export d'une feuille depuis l'arborescence et l'export multiformat d'un jeu de
feuilles travaillent en arrière-plan : la fenêtre reste utilisable, la barre haute
montre l'étape (« Feuille 3/12 », « Fichier 2/8 ») et le temps écoulé, avec un bouton
**Annuler**. Le travail porte sur l'état du projet au moment de la demande : une
modification faite pendant l'enregistrement reste à enregistrer (le document reste
marqué modifié et sa copie de récupération est gardée). L'annulation agit avant
l'écriture du fichier suivant ; un fichier n'est jamais écrit à moitié, et un export
de plusieurs fichiers annulé dit combien sont déjà écrits. Un seul travail à la fois ;
quitter l'application est refusé tant qu'il n'est pas fini. L'enregistrement demandé
à la fermeture d'un document, l'enregistrement d'un fichier Revit en v0 (qui a son
propre suivi) et les commandes du pilote restent synchrones.

## Messages et journal

Le bandeau de dessin montre les réglages de l'outil actif : formes de tracé (mur,
dalle, polyligne…), options de Modifier, et pour les autres outils les mêmes valeurs que
Propriétés sur une ligne (cotes, altimétrie, hauteur du texte ou de l'étiquette, repère du
quadrillage, dimensions du poteau, rotation et décalage du composant ou de l'arbre, nom de la pièce, type de trait de la spline ou du cercle).
Les messages s'affichent en haut de la vue, sous le bandeau de dessin. Une information
disparaît après 3 s. Une erreur reste affichée jusqu'à sa fermeture (×) ou jusqu'à
l'erreur suivante, même si les commandes suivantes réussissent ; une information
s'affiche alors en dessous. Le bouton **Journal** de la barre haute ouvre le journal
des 200 derniers messages (erreurs, confirmations, étapes des chargements), avec
**Copier** et **Vider** ; il compte en rouge les erreurs arrivées depuis sa dernière
ouverture. Y entrent aussi l'échec d'écriture d'une copie de récupération, des options
illisibles ou non valides (remplacées par les valeurs par défaut) et un gabarit
illisible au démarrage.

## Raccourcis clavier

Sans champ de texte actif, taper deux lettres à la suite : `CS` créer à l'identique,
`MU` mur, `PO` poteau, `PP` poutre, `OU` ouverture, `MV` déplacer, `CO` copier,
`RO` tourner, `AL` aligner, `AJ` ajuster. `Ctrl+A` sélectionne les éléments visibles ;
Suppr demande confirmation de suppression. `CS` reprend les paramètres des murs,
éléments horizontaux à pente uniforme, poteaux, poutres, ouvertures natives simples,
escaliers, garde-corps, composants (un végétal ouvre l'outil Arbre), pièces, terrains, limites de propriété,
profilés (type, face imposée, hauteur, depuis le haut ; cliquer le mur hôte),
niveaux (dans une coupe ou une élévation ouverte), quadrillages, coupes, élévations et
annotations. Il ouvre l'outil correspondant pour
un nouveau placement ou tracé ; les garde-corps d'un escalier se posent ensuite avec
l'outil Garde-corps ou la barre d'options de l'escalier sélectionné. Les éléments
importés (IFC, Revit), les liens IFC, les feuilles, les nomenclatures et les vues autres
que coupes et élévations n'ont pas d'outil de création à recopier : `CS` le dit et
indique la commande à utiliser. Chaque genre d'élément du modèle (`GenreElement`) est
classé dans la table de `CS` : un genre ajouté ne compile pas tant qu'il n'y est pas
traité ou refusé avec une raison.
Les commandes Créer à l'identique et Supprimer sont aussi accessibles par leurs icônes dans l'onglet Modifier.
Le sous-projet de base est `A` et la variante par défaut est `Principale` ; le contexte
de la sélection est affiché dans Propriétés.

## Interfaces et commandes

La commande `scinder_surface` reçoit l’identifiant `id` et une polyligne `trace` (points XY en mm). Dans Modifier → Scinder, choisir la surface, tracer de bord à bord, puis valider avec Entrée. Les dalles, sols, plafonds, toitures planes indépendantes, terre-pleins sans talus, terrains et limites de propriété peuvent être découpés. Les nouveaux éléments sont enregistrés en une opération annulable.

Les commandes UI et MCP passent par les mêmes transactions. Une erreur de commande,
validation ou reconstruction conserve le modèle précédent.

`projet_natif` renvoie le document JSON et ses identifiants natifs. `editer <JSON>`
utilise ces identifiants, **pas** les identifiants numériques de la scène.

```text
editer {"action":"niveau","nom":"Étage","altitude":3000}
editer {"action":"barre","barre":{"id":"","nom":"Poteau","genre":"poteau","niveau":"rdc","debut":[0,0,0],"fin":[0,0,2800],"type_barre":"<id d'un type de poteau>","rotation":0}}
editer {"action":"barre","barre":{"id":"","nom":"Poutre","genre":"poutre","niveau":"rdc","debut":[0,0,2600],"fin":[3000,0,2600],"type_barre":"<id d'un type de poutre>"}}
editer {"action":"deplacer","ids":["rdc-m0"],"delta":[1000,0,0]}
editer {"action":"copier","ids":["rdc-m0"],"delta":[0,3000,0]}
editer {"action":"tourner","ids":["rdc-m0"],"centre":[0,0],"angle":90}
editer {"action":"ouverture","mur":"rdc-m0","genre":"porte","abscisse":2000,"largeur":900,"hauteur":2100,"allege":0}
editer {"action":"attacher","ids":["etage-m0"],"toiture":"toiture"}
editer {"action":"type_modenature","type_modenature":{"id":"","nom":"Bandeau 200 × 50","creux":false,"largeur":50,"hauteur":200}}
editer {"action":"modenature","modenature":{"id":"","nom":"Bandeau","mur":"rdc-m0","type_modenature":"<id du type>","hauteur":1000}}
editer {"action":"profil_mur","id":"rdc-m0","profil":{"contours":[[[0,0],[4000,0],[4000,2700],[2000,4000],[0,2700]]]}}
editer {"action":"supprimer","ids":["porte"]}
annuler
retablir
enregistrer /chemin/projet.bem
```

Une deuxième commande `attacher` avec une autre toiture ajoute une jonction.
Passer `"toiture":null` retire toutes les jonctions des murs indiqués.

Le type `modele::commandes::Commande` décrit aussi `modifier_niveau`, `quadrillage`,
`aligner`, `ajuster`, `conge_murs`, `actualiser_type`, `priorite_jonction`, `contour`, `tremie`,
`annoter`, `feuille` et `nomenclature`. Les trois derniers acceptent respectivement
un objet `annotation`, `feuille` ou `nomenclature` ; identifiant vide = création,
identifiant existant = modification.

`conge_murs` prend `murs` (deux identifiants de murs ou d’assemblages), `fins`
(deux booléens, `true` pour modifier la fin, `false` pour modifier le début)
et `rayon` (en millimètres, au milieu de l’épaisseur). `rayon_conge_mur` prend
l’identifiant `id` du mur courbe et le nouveau `rayon`. Pour une dalle plane,
`contour` accepte un `croquis` facultatif avec les sommets et courbures
correspondant aux contours développés.

Sans fenêtre, les mêmes documents peuvent être traités en ligne de commande :

```sh
cargo run -- --editer projet.bem commande.json sortie.bem
cargo run -- --export-ifc projet.bem sortie.ifc
cargo run -- --export-vue projet.bem plan-rdc plan.pdf
cargo run -- --export-feuille projet.bem A01 feuille.pdf
cargo run -- --quantites projet.bem quantites.csv Murs
```

La sortie de dessin accepte `.svg` ou `.pdf`. `--editer` remplace le fichier d'entrée
si la destination est omise. Les commandes renvoient un code non nul en cas d'erreur.

Collections v0 ajoutées : `quadrillages`, `annotations`, `feuilles`, `nomenclatures`.
Tables facultatives : `attaches_toitures` (id du mur/assemblage → tableau d’identifiants de toitures),
`priorites_jonction` (id du mur/couche → entier). Les annotations appartiennent à une
vue ; leurs formes : `texte`, `ligne`, `polyligne` (`points`, `fermee`, `courbures`), `spline`
(`points` de passage, `fermee`, `type_trait`), `cercle` (`centre`, `rayon`, `type_trait`), `arc` (`points` :
départ, passage, fin), `zone`, `cote`, `etiquette`, en mm dans le repère 2D de la vue ; les positions et tailles des feuilles sont en mm papier. Aucun historique
Undo/Redo n'est sérialisé dans le projet.

`remplissage` d'une polyligne fermée : `{"source": "materiau", "materiau"}` ou
`{"source": "motif", "motif", "couleur", "arriere_plan": {"motif", "couleur"}}`
(`couleur` [r, g, b] du motif, absente : gris foncé ; `arriere_plan` : le fond,
facultatif) ; les deux portent `masque` (facultatif, faux : sous les éléments
coupés ; vrai : au-dessus du modèle). Ajouts du 25/11/2026, les fichiers antérieurs
restent lisibles. Type de
trait : `invisible: true` pour des lignes invisibles et `couleur` [r, v, b] (champs
facultatifs, noir par défaut).

`type_trait` d'une spline ou d'un cercle (champ ajouté le 20/11/2026, facultatif : les
fichiers existants restent valides) : identifiant d'un type de trait du projet, absent pour
le continu fin ; un identifiant inconnu est refusé. Il se choisit à la création (outils
Spline et Cercle, comme la polyligne) et sur la sélection.

`courbures` d'une polyligne (changement de format : champ nouveau, absent des fichiers
antérieurs, qui restent lisibles) : une valeur par segment, le segment `k` allant du
sommet `k` au suivant et le dernier d'une polyligne fermée revenant au premier. La
valeur est la tangente du quart de l'angle au centre de l'arc, positive dans le sens
trigonométrique (1 : demi-cercle, 0 : segment droit). Champ absent ou vide : tous les
segments sont droits. Sont refusés : un nombre de courbures différent du nombre de
segments, une valeur non finie, un arc entre deux sommets confondus. La forme `arc`
(trois points) reste lue et dessinée ; l'interface du projet ne la crée plus.

## Vérifications

```sh
cargo test --locked
cargo run -- --export-ifc samples/maison_native.bem target/maison.ifc
cargo run -- --export-feuille samples/maison_native.bem A01 target/maison.pdf
python tools/valider_ifc.py target/maison.ifc
```

Le dernier contrôle nécessite IfcOpenShell et pytest, seulement pour la validation
indépendante (`python -m pip install ifcopenshell pytest`). Les tests essentiels
utilisent les exemples du dépôt ; les tests du corpus RVT externe continuent à être
sautés lorsque ce corpus n'est pas disponible. Pour un serveur graphique de test
sans multiéchantillonnage, `BIMEDIT_MSAA=0` désactive l'anticrénelage de la vue 3D.

## Éditeur de hachures dessinées

Les motifs de hachures sont rangés dans l'arborescence (« Motifs de hachures », comme les
matériaux) ; leurs réglages sont dans Propriétés. « Dessiner un motif… » (bas de la
branche), « Redessiner… » ou un double-clic sur un motif ouvre la vue de dessin du motif
(« Motif — nom », branche « Vues de dessin »). Le carré central de 400 mm (la tuile, cadre
en tirets) se dessine ; le reste de la vue, grisé, en répète le dessin. Les traits se
tracent avec les outils ordinaires (Documenter › Ligne de dessin, Polyligne : le bandeau
de dessin n'apparaît qu'avec l'outil lancé) et se modifient par le ruban Modifier
(déplacer, copier, supprimer…). Les points s'accrochent au cadre (coins, milieux des
bords, sur un bord), au centre du carré et aux traits déjà tracés ; pas de grille.
Pour un motif paramétrique, la vue charge un échantillon carré du
motif. Les modifications du dessin sont enregistrées sous forme de tuile répétée.
Si le dessin, le genre et le côté sont conservés, **Terminer** garde la définition d’origine.
Propriétés de la vue : nom, genre (Dessin ou Modèle), côté du carré (mm du papier, ou mm réels pour un motif de modèle), **Terminer** et **Annuler**.
Terminer ramène les extrémités au 1/240 du carré, redresse un trait dont la direction
serait trop fine pour être dessinée vers la direction exacte la plus proche (le message
le dit), ajoute ou remplace le motif (matériaux suivis s'il
est renommé) et retire la vue ; Annuler retire la vue sans rien enregistrer. Un trait posé
sur un bord est partagé avec le carré voisin : le tracer aussi sur le bord opposé ne
l'ajoute pas deux fois. Un trait peut déborder du carré : ses répétitions se recouvrent.
Seuls les traits droits sont admis (pas d'arc ni de texte). Un seul motif à la fois :
rappeler l'éditeur rouvre la vue du motif en cours. Défaire après Terminer remet la vue,
qui n'est plus alors qu'une vue de dessin ordinaire.

L’aperçu et le rendu de surface 3D répètent les segments de la tuile. Sur une face plane,
Alt + clic sélectionne un trait de motif de modèle. Déplacer, Tourner et Aligner utilisent
le même placement pour la tuile et la texture du matériau.
