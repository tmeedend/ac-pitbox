# Pit Box — grille de la bibliothèque

## Spécification d'implémentation

*Lisibilité des cartes, affichage du nom, et régénération des vignettes. Ni les filtres (§7.1 de `SPEC.md`), ni la fiche d'un mod.*

> **État.** La partie A (§2 à §4 : la carte, le nom, la densité) et la partie B (§5 à §8 : les vignettes régénérées) sont **livrées et visibles**. La partie B est une option que l'utilisateur coche (`Réglages › Vignettes`, ou le profil « Soigné » de l'assistant) : sans elle, les cartes gardent la `preview.png` du mod. `FEATURE_GRID_THUMBS` (`src/lib/features.ts`) reste l'interrupteur qui la retirerait d'un build.

---

# 1. Diagnostic

« Les voitures sombres sont indiscernables » recouvre **deux problèmes distincts**, et les confondre conduit à régler le mauvais :

**A — Les cartes ne se détachent pas de la page.** Un problème de contenant, réglé par le §2.

**B — Deux voitures sombres se ressemblent.** Les `preview.png` portent leur propre fond, cuit dans l'image, et viennent de sources hétérogènes : aucun réglage du contenant n'agit derrière la voiture. Réglé en partie par le §3 (identifier plutôt que voir), en entier par le §5 (régénérer).

**Contrainte permanente** : certaines voitures sont chiffrées et ne seront **jamais** régénérables (§7). La grille reste donc mixte pour toujours, et le traitement du contenant est requis dans tous les cas.

---

# 2. Traitement de la carte

## 2.1 Ce qui change

La carte a un fond au-dessus de celui de la grille, une bordure visible, une élévation (liseré clair en haut, ombre portée), et l'image posée **en retrait sur un mat neutre**. Les valeurs sont celles du design system (`global.css`).

## 2.2 Le mat

L'image est posée sur un rectangle **au rapport 16:9** — celui des previews d'AC —, un **dégradé radial** clair au centre et sombre aux bords, avec sa bordure. Il fait trois métiers :

- **il unifie deux sources** : les `preview.png` opaques le recouvrent, les vignettes transparentes le laissent voir ; c'est ce qui rend les deux comparables dans une grille mixte ;
- **il porte le fond des vignettes transparentes**, en CSS, donc il suit le thème, la densité et les états de carte sans jamais régénérer une image ;
- **il absorbe les formats inattendus** : l'image est en `contain`.

## 2.3 Ce qu'on ne touche pas

**Les images elles-mêmes** : aucun filtre, aucune correction de luminosité, aucun masque. Le gain vient du contenant, ou de la source (§5).

## 2.4 Marqueurs d'état : suppression

**On joue dans la grille, on gère dans le tableau.** Les marqueurs d'état d'installation ont quitté les cartes : ils vivent dans la vue tableau, la fiche et les filtres (`État`, `Déjà essayé`). **Il ne reste qu'un marqueur dans la grille, le badge `SESSION`** — la sélection courante, pas un état de mod (niveau 2 du barème d'accent, §7.2ter de `SPEC.md`).

## 2.5 L'exception : ce qui empêche de jouer

Un mod cassé, incomplet, privé d'une dépendance ou désactivé change la décision. **La carte entière est éteinte** (opacité réduite, nom en gris) : ça se comprend au premier regard, sans légende ni traduction. La **raison** est dans l'infobulle et la fiche, pas dans la grille. **Ces cartes ne sont jamais masquées** : elles restent sélectionnables et consultables, seul le lancement est bloqué, avec l'explication à ce moment-là.

---

# 3. Affichage du nom

## 3.1 Le problème réel

Sur une ligne, trois Skyline s'affichaient à l'identique — `Nissan Skyline GT-R R3…` —, la troncature tombant juste avant ce qui les distingue.

## 3.2 Deux lignes : obligatoire

Le nom tient sur **deux lignes au plus**, tronqué en fin de seconde, et **la hauteur des deux lignes est réservée** même pour un nom court : sans quoi les cartes n'ont pas la même hauteur et la grille se déchire.

## 3.3 Hiérarchie typographique

Trois niveaux de gris : le **nom**, puis la **marque**, puis le séparateur et l'**année** — l'identité se sépare de la métadonnée, et la grille se balaie sans lire.

## 3.4 Retrait de la marque — option

Quand le nom commence par sa marque, ce préfixe peut être retiré **à l'affichage de la grille seulement**. **Désactivé par défaut** : la troncature est déjà réglée par les deux lignes, et les voitures se désignent par leur nom complet. Le réglage, *Masquer la marque dans le nom*, vit dans le **menu d'affichage** accroché à la bascule de vue (§4) : il faut en voir l'effet pour le juger.

**Règle** : si le nom commence, sans la casse ni les tirets, par la marque ou l'un de ses **alias** (`Alfa`, `Mercedes`, `Chevy`, `VW`…) suivi d'une espace, et qu'il reste quelque chose, on affiche le reste ; sinon le nom entier. La table d'alias reste courte : un alias trop gourmand amputerait une identité (`displayName.ts`).

## 3.5 Portée du retrait — trois interdits

- **Le tri porte toujours sur le nom complet** : c'est ce qui garde les Nissan sous N. Le tri par nom complet *est* le tri par marque.
- **L'index de recherche contient le nom complet** : « nissan skyline » trouve une carte qui affiche « Skyline GT-R R34 ».
- **Le nom stocké n'est jamais modifié** : retrait au rendu, réversible instantanément.

Ils valent aussi pour la vue tableau, qui affiche le nom entier.

---

# 4. Densité

La bascule de vue porte **l'index** (INDEX§3), **grille dense**, **grille confortable** et **liste**. Les deux grilles ne diffèrent que par la largeur minimale d'une carte. **Le choix est persisté par type** (voitures et circuits ne se regardent pas pareil). Un chevron accolé à la bascule ouvre le **menu d'affichage** : la densité (nommée) et le retrait de la marque.

---

# 5. Vignettes régénérées

## 5.1 Principe

Le moteur qui rend la voiture en 3D sur la fiche produit aussi les vignettes de la grille : **même cadrage, même éclairage, même fond pour toute la bibliothèque**. Une fois les fonds homogènes, l'œil compare les *formes*, ce qu'il ne peut pas faire quand il se réadapte à chaque carte.

## 5.2 Coût disque — deux caches distincts

| | Contenu | Ordre de grandeur | Éviction |
|---|---|---|---|
| **Cache 3D** | modèles convertis des voitures consultées | ~20 Mo par voiture | plafonné (PREVIEW§5.3) |
| **Vignettes** | images finies (`app_cache_dir()/gridthumbs/`) | ~150 Ko par voiture et par jeu d'images | jamais — le balayage efface ce qu'aucun preset vivant ne réclame |

## 5.3 Le pipeline de vignettes ne passe pas par le cache LRU

**Point critique** : le réutiliser le remplirait de voitures que personne n'ouvrira, en évinçant celles qu'on consulte. La conversion écrit dans un **brouillon** (`previews/scratch/`, `preview::prepare_scratch`), vidé avant chaque conversion et jeté aussitôt l'image rendue — pic disque d'une voiture à la fois. Ni l'éviction ni la mesure d'occupation ne le regardent.

## 5.4 Génération au fil de l'eau

**Une carte demande sa vignette quand elle entre dans le champ de vision**, jamais au chargement de la liste : la bibliothèque se normalise pendant qu'on l'utilise. Ce qui devient visible passe devant la file, et changer de filtre la réordonne. **Une vignette déjà sur disque s'affiche aussitôt**, sans attendre son tour derrière les rendus ; tant que le disque n'a pas répondu, la carte reste sur son fond, et la photo du mod ne s'affiche que s'il n'y a pas de vignette — jamais la photo d'abord, remplacée un instant plus tard. **La génération rend la machine pendant une session** : elle se suspend **dès le clic** sur « Démarrer » et reprend à la fermeture du jeu ; hors session, elle tourne sur un pool borné à la moitié des cœurs, pour que l'interface ne saccade pas. **Au lancement, le disque est interrogé d'abord** : seules les vignettes manquantes entrent dans la file, et une bibliothèque déjà complète ne fait apparaître aucune génération.

**Une vignette est rendue dans la livrée choisie pour les vignettes**, pas dans celle de la session : sinon choisir une autre livrée pour une course changeait la carte, et une voiture protégée retombait sur sa photo. Par défaut, c'est la livrée par défaut de la voiture (la première de son dossier `skins/`) ; la fiche permet d'en choisir une autre, au clic droit sur une livrée de la grille dépliée, et marque celle des vignettes d'une petite icône. Le clic gauche reste le choix de la session.

**L'identité d'une vignette** est le nom de l'entrée de cache de la voiture (`.kn5` et sa date, livrée, `ext_config.ini`, version du convertisseur) **plus l'empreinte du gabarit** et `RENDERER_VERSION` (`gridthumbs.rs`) : un mod mis à jour, un gabarit changé ou une correction du code de rendu se régénèrent d'eux-mêmes, sans invalidation à écrire. `RENDERER_VERSION` s'incrémente dès qu'une correction change les pixels produits.

## 5.5 Profils à l'installation

**Le choix se pose à l'installation, chiffré sur sa propre bibliothèque**, en deuxième page de l'assistant — après les chemins, quand le contenu de base est indexé et que « 312 voitures détectées » veut dire quelque chose :

- **Léger** — pas d'aperçu 3D, pas de vignettes régénérées ;
- **Normal** (présélectionné) — aperçu 3D sur la fiche, vignettes d'origine, cache de 2 Go ;
- **Soigné** — aperçu 3D et vignettes régénérées, cache de 4 Go, plus le poids des vignettes.

Nommés **par leur résultat**, chiffrés sur la bibliothèque scannée, avec la phrase « Modifiable à tout moment dans les réglages ».

**Qui vient d'une version sans vignettes** ne voit jamais cette page : une notification les lui propose au démarrage — les activer, garder celles d'origine, ou ouvrir les réglages. Chacune des deux réponses est écrite et la question ne revient plus ; « Plus tard » la repose au lancement suivant. Le signe qui la déclenche : le réglage des vignettes n'a jamais été écrit, ce que l'assistant fait toujours, quel que soit le profil. Activer depuis la notification ne touche ni à l'aperçu 3D ni au plafond du cache, que le profil « Soigné » règle aussi.

## 5.6 Paramètres de rendu — le gabarit

**Il n'y a pas un gabarit mais trois presets embarqués**, parce que la preview d'AC est plus *jolie* que notre rendu et le nôtre plus *lisible* — deux objectifs, pas deux qualités d'exécution :

| Preset | Ce qu'il cherche | Ce que porte l'image |
|---|---|---|
| **Catalogue** | identifier vite | la voiture seule, détourée, sur fond transparent |
| **Vitrine** | avoir envie de regarder | + une flaque de lumière et un reflet coupé court |
| **Officiel** | être **indiscernable** d'une `preview.png` du jeu | + son fond entier, cuit dans l'image |

**La propriété non négociable** : dans un preset, toute valeur est **identique pour toute la bibliothèque**. Elle porte sur un jeu d'images, pas sur le nombre de jeux possibles.

- **Les embarqués sont en lecture seule, et se dupliquent** : une copie de Vitrine est à un réglage d'être la sienne. Les embarqués évoluent avec l'app ; une copie ne bouge jamais.
- **Un preset par densité de grille** : dense → Catalogue, confortable → Vitrine par défaut. Les deux jeux d'images **coexistent** sur disque, donc rebasculer est instantané une fois les deux produits.
- **Et un pour la voiture de session**, celle de la colonne de session (SESSION§1) : Officiel par défaut, n'importe quel preset embarqué ou de l'utilisateur au choix. Elle suit les mêmes règles qu'une carte : sa vignette sous ce preset quand elle existe ou se génère, sa photo quand il n'y en aura pas (voiture protégée, contenu de base laissé tel quel), rien tant que le disque n'a pas répondu. Vignettes éteintes, c'est la photo. Cette photo est celle de sa livrée dans la version installée du mod, à défaut l'image du mod.
- **Le fond de carte (le mat) fait partie du preset.** Il n'entre dans l'empreinte d'une vignette **que lorsqu'il est cuit** dans l'image : sinon un changement de thème régénérerait toute la grille, ou un fond peint ne correspondrait plus à sa carte.
- **Le sol appartient au preset, et il décide de la transparence** : Catalogue n'a pas de sol ; Vitrine allume flaque et reflet, ceux de l'aperçu de la fiche (`studioFloor.ts`, `floorMirror.ts`), et cuit donc une part de son fond ; Officiel cuit le sien entier. La flaque est soit une **lueur diffuse** (celle de l'aperçu de la fiche), soit un **cercle de lumière** à bord réglable — le plateau du studio du jeu, Officiel le prend ; avec un fond cuit, le sol autour du cercle est plus sombre que le mur, ce qui le dessine comme chez le jeu.
- **Officiel** a pour critère « est-ce indiscernable », que mesure la bascule *comparer à l'image d'origine* de l'atelier — la `preview.png` réelle à côté du rendu, sur le même mat. Son cadrage est **mesuré sur les 178 voitures officielles** (§11.4), et ses valeurs arrêtées en rendant des voitures de base à côté de leur propre `preview.png`. Il porte **« laisser le contenu de base tel quel »** : les voitures Kunos ont déjà ce rendu.
- **Format** : 16:9, PNG à canal alpha prémultiplié (sans quoi un liseré clair borde les carrosseries sombres), une **ombre de contact** cuite (sans elle la voiture flotte).
- **Caméra** : trois-quarts avant, **l'angle relevé sur les previews Kunos**, jamais inventé (une grille mixte où la moitié des voitures pointe à l'opposé fatigue l'œil) ; la voiture **centrée à l'image** — sa boîte englobante telle qu'elle est projetée, la perspective tirant sinon chaque silhouette vers son nez —, roues droites. Le cadrage est **ajusté** à chaque voiture (elle remplit le cadre) ou, case « Taille réelle », **à la même distance pour toutes** comme dans le jeu, où une petite voiture paraît petite ; une voiture plus grande que la référence est alors ajustée plutôt que coupée. Catalogue et Vitrine prennent l'ajustement. Case « Cadrage du jeu » : **la caméra avec laquelle Kunos a photographié ses propres voitures**, relevée dans le SDK, la même pour toutes et placée par rapport à l'origine propre de chaque voiture — l'angle sous lequel on la voit varie donc d'une voiture à l'autre, comme dans le jeu ; les réglages de cadrage ne s'appliquent plus. Une voiture de taille aberrante (mod à la mauvaise échelle) retombe sur l'orbite. **Un véhicule trop long pour le cadre** (camion, bus) garde la caméra du jeu, reculée sur son propre axe juste assez pour qu'il tienne avec une petite marge : même angle, même point visé, même champ ; une voiture qui tient ne bouge pas d'un pixel. Rendu par Pit Box comme dans le jeu. Les vignettes déjà faites ne se refont pas d'elles-mêmes : « Régénérer » sur la fiche. Officiel la coche.
- **Éclairage** : **le studio seul**, comme l'aperçu 3D, dosé par la lumière ambiante — sans lampe ajoutée ni dominante colorée. Trois lampes (clé, complément, contre-jour) s'y ajoutaient : comparées à l'écran, elles ne changeaient presque rien aux valeurs des presets et ont été retirées. Le rendu dans le jeu, qui ne reçoit aucune lumière, en garde trois fixes pour remplacer celle du studio (§7.1). **Exposition fixe, aucune auto-exposition par voiture**, qui ramènerait voitures noires et blanches au même gris — **sauf** pour un preset qui coche « Exposition automatique » : Officiel seul la coche, parce que son but est d'être indiscernable des images du jeu et qu'elle rattrape une partie de ce qui sépare notre studio du sien (le jeu, lui, expose ses previews à exposition fixe).
- **Ce que l'utilisateur règle** (`Réglages › Vignettes`) : angles, champ, marge, taille réelle, cadrage du jeu, cercle de lumière et son bord, lumière ambiante, reflets des vitres et ceux des chromes (les trois presets livrés éclaircissent les chromes, que le studio sombre rendait noirs), saturation et teinte froide, exposition automatique, ombre, sol et mat. Le format ne se règle pas, ni aucun traitement qui dépendrait de la voiture : c'est ce qui garantit la comparabilité. Seule exception de traitement, la saturation et la teinte froide : un étalonnage **le même pour toutes les voitures**, qu'Officiel règle sur celui des images du jeu.

## 5.7 Versionnage du gabarit d'origine

Aucun : les presets embarqués évoluent avec l'app et les copies ne bougent jamais, donc il n'y a rien à deviner. C'est `RENDERER_VERSION` (§5.4) qui périme les images quand le code de rendu change.

---

# 6. Réglage du gabarit des vignettes

## 6.1 Séparé de l'aperçu 3D

| | Portée | Conséquence d'un changement |
|---|---|---|
| **Aperçu 3D de la fiche** (`Réglages › Aperçu`) | une vue | aucune, jamais |
| **Presets des vignettes** (`Réglages › Vignettes`) | toutes les images de la grille | régénération |

C'est cette séparation qui rend acceptable qu'un écran affiche une facture et que l'autre n'avertisse jamais.

## 6.2 L'aperçu de réglage est une grille, pas une voiture

Régler l'angle sur une seule voiture l'optimise pour elle et massacre les autres : **l'aperçu est une grille de six voitures**. La **voiture de la session** occupe la première case (l'utilisateur sait à quoi elle doit ressembler) ; les cinq autres sont prises une par catégorie distincte. Elles sont chargées une fois et gardées en mémoire : bouger un curseur redessine, ne reconvertit jamais.

**L'écran a la forme de celui de l'aperçu 3D** : à gauche, qui ne bouge pas, le preset édité, l'aperçu, puis les vignettes de la bibliothèque (génération, preset de chaque densité et de la voiture de session) ; à droite, seuls à défiler, les réglages de l'image dans les mêmes groupes et le même ordre — cadrage, lumière, sol — puis le fond. On ne perd jamais de vue l'effet du curseur qu'on bouge. Trop étroit pour deux colonnes, l'écran les empile et l'aperçu reste collé en haut.

## 6.3 Rien ne s'applique avant « Appliquer »

Manipuler les réglages ne régénère rien. Le pied de l'écran affiche la facture en continu (« Appliquer régénérera 298 vignettes · environ 6 min »), et Annuler ne coûte rien. L'original d'un preset embarqué est toujours là, à côté de sa copie.

## 6.4 Changement de gabarit en cours de génération

Appliquer un preset change l'empreinte de ses vignettes (§5.4) : celles de l'ancien ne correspondent plus, et chaque carte redemande la sienne au fil de l'eau, dans l'ordre habituel ; les anciennes sont remplacées au fur et à mesure.

## 6.5 Régénération sur mise à jour de l'application

Un preset embarqué qui change périme ses images, qui se régénèrent au fil de l'eau (§5.4) ; la grille reste utilisable entre-temps.

**Une nouvelle version du moteur ne refait rien d'elle-même** (convertisseur ou `RENDERER_VERSION`). La carte garde l'image de la version précédente, et la pile bas-droite le dit une fois : « Le moteur des vignettes a changé », avec le nombre d'images concernées, « Les régénérer » ou « Plus tard ». « Plus tard » vaut jusqu'au prochain lancement. « Régénérer » sur la fiche d'une voiture refait ses images tout de suite, sans attendre cette réponse. Après « Les régénérer », toutes les images anciennes se refont, celles déjà vues comme celles rencontrées ensuite. L'image d'une voiture protégée, faite par le jeu, n'est jamais refaite par Pit Box : elle reste à l'écran et compte parmi les rendus à faire dans le jeu (§7.1).

Une image ancienne n'est retrouvée que jusqu'à cinq versions en arrière, du convertisseur comme du moteur de rendu ; au-delà, la carte montre la photo du mod jusqu'à la nouvelle image. Un preset dont on change les valeurs n'a pas d'image ancienne : ses images se refont au fil de l'eau.

---

# 7. Voitures chiffrées et autres échecs

Une voiture qui ne peut pas être rendue **garde sa `preview.png`**.

- **Pas de badge sur la carte** : un marqueur d'erreur salirait une carte utilisable. Pour une voiture protégée, le seul recours est au clic droit (§7.1).
- **Le décompte se dit une fois, à la fin**, dans le rapport de génération (`298 générées · 14 protégées, à générer dans le jeu`), sans tonalité d'échec : une voiture protégée n'est pas impossible, le jeu la rend (§7.1).
- **L'échec est mémorisé avec l'empreinte du mod** : la tentative ne se refait que si le mod change.

C'est ce cas qui rend le §2 obligatoire pour toujours.

**Une voiture sans modèle** — une variante qui emprunte les siens à une voiture absente (SESSION§2.5) — garde sa photo, une fois pour toutes dans la session : elle n'est pas redemandée en boucle, et le rendu dans le jeu ne lui est pas proposé, le jeu ne la chargerait pas non plus.

**Une voiture en vitrine** (sans ses fichiers, ESPACE§3.3) n'est pas un échec : elle ne se rend pas, mais elle montre la vignette figée au moment où elle a perdu ses fichiers, ou celle venue avec un export de bibliothèque (EXPORT§4.3). Elle n'entre ni dans la file ni dans le décompte du rapport.

## 7.1 Une voiture protégée, rendue par le jeu

Un modèle protégé ne se lit que dans le jeu : c'est donc le jeu qui le photographie, avec le gabarit de la vue. Recherche et mesures : `docs/csp-shot-research.md`.

- **Au clic droit d'une carte**, « Générer la vignette dans le jeu », seulement si les vignettes sont allumées, et que la voiture est protégée (son rendu a échoué pour le preset de la vue). Tous les presets se rendent dans le jeu, Catalogue, Vitrine et Officiel compris. Sur une sélection, l'entrée porte sur ses voitures protégées.
- **En une fois** : là où l'utilisateur apprend qu'il a des voitures protégées — le rapport de génération et `Réglages › Vignettes` —, un bouton met en file toutes celles à qui il manque une image sous le preset d'**une vue quelconque** (grilles dense et confortable, voiture de session). **Une voiture protégée sous un preset l'est pour tous** : un preset choisi après une génération dans le jeu est donc couvert lui aussi. Une voiture que la génération n'a encore essayée sous aucun preset n'y figure pas.
- **Chaque vue dit ce qui lui manque**, sous le preset choisi pour elle dans `Réglages › Vignettes` : « Complet », ou ce qui reste à générer par Pit Box et par le jeu. « Générer pour toutes les vues » met en file les presets de toutes les vues, voiture de session comprise.
- **Une session de jeu pour douze voitures au plus**, en file, suivie dans la pile bas-droite : une séance d'essais au stand sur Magione pour une voiture seule, une journée piste pour plusieurs, les autres en IA. Le jeu est mis en pause avant que rien ne bouge, chaque voiture est prise avec son modèle détaillé et sans pilote, sans rien afficher, et le jeu se ferme seul. Une session coûte environ 25 s quel que soit le nombre de voitures, une voiture environ 3 s de plus. Refusé tant que le jeu tourne déjà ; la session suivante attend que Content Manager ait lâché la précédente (SESSION§2.7).
- **Une session sert tous les presets en usage** : la vignette est aussi rendue pour le preset de l'autre densité et pour celui de la voiture de session, puisque la voiture est déjà chargée.
- **L'image prend la place de la vignette Pit Box** : même nom, donc même péremption — elle se refait quand le mod change, et le marqueur d'échec disparaît.
- **Une voiture rendue par le jeu reste connue comme protégée** : une marque est posée à côté de son image. `Réglages › Vignettes` compte ainsi les voitures protégées **par voiture**, sous les presets en usage — « 77 voitures protégées · 71 rendues dans le jeu · 6 à faire ».
- **La fiche d'une voiture montre ses vignettes**, en tête de Médias et documents : l'image que le mod (ou le jeu) livre pour cette livrée, pour comparer, puis une par preset en usage, dans la livrée des vignettes, sous le nom du preset et des vues qui l'emploient. **Un seul bouton pour les refaire, celui qui marche pour cette voiture** : « Régénérer » par Pit Box, ou, pour une voiture protégée, « Régénérer dans le jeu », qui refait tous ses presets, même ceux qui ont déjà une image ; son infobulle dit pourquoi c'est le jeu. Un clic sur une image l'ouvre en grand, dans la même visionneuse que les captures.
- **Une voiture revenue sans image est relancée une fois**, en fin de file : Content Manager écarte parfois des voitures d'une journée piste et comble leur place avec un doublon d'une autre, et une session suivante les prend sans difficulté. Chaque voiture ainsi écartée est notée au journal, avec la grille demandée et celle que CM a lancée. Seul un second échec compte comme échec.
- **Un échec ne se mémorise pas** : la carte garde sa photo, la pile dit pourquoi, et l'entrée reste au menu. Les voitures de la dernière génération restées sans image sont listées dans `Réglages › Vignettes`, jusqu'à la génération suivante ou la fermeture de l'app, chacune menant à sa fiche ; le rapport de la pile y renvoie. Aucune version minimale de CSP n'est exigée : un CSP qui ne sait pas faire produit un échec dit comme tel.
- **Rien du jeu n'est modifié** : l'app de prise de vue est liée dans `apps/lua` le temps de la session, retirée ensuite, et un balayage au démarrage retire celle qu'une fermeture brutale aurait laissée. Un vrai dossier du même nom n'est jamais touché : la session est refusée.
- **Le rendu suit le gabarit** : cadrage (orbite, taille réelle, cadrage du jeu), lumière ambiante (et trois lampes fixes, qui rendent à la voiture la lumière du studio que le jeu ne lui donne pas), étalonnage, l'ombre de contact que livre le mod, le sol du preset quand il en a un (flaque ou disque de lumière, assombrissement sous la caisse, reflet flouté, sol sombre du studio), le fond cuit et l'exposition automatique, posés et mesurés comme le fait Pit Box. L'intensité de l'ombre et les « reflets des vitres » et « des chromes » ne sont pas repris. Les reflets sont ceux du showroom du jeu, pas ceux de Pit Box : un chrome tourné vers la caméra peut sortir plus sombre qu'en rendu Pit Box.
- **Le cadrage part de la boîte que le jeu donne à la voiture, sauf quand elle est aberrante** : au-delà de 7,5 m de long ou de 3,5 m de haut, certains mods en annoncent une de plus de dix mètres, et la voiture sortait minuscule. On prend alors la boîte de son modèle, ramenée aux roues : son bas au contact des pneus avec le sol, ses flancs à 35 cm au-delà de la voie.
- **Une vignette refaite s'affiche aussitôt**, sans redémarrer l'app.

---

# 8. Suivi de la génération

## 8.1 Ce n'est pas un toast

Trois cents voitures à environ une seconde font cinq minutes : **une tâche de fond persistante** (`GridThumbToast`), dans la pile en bas à droite, qui ne se ferme pas seule, survit à la navigation, se réduit au lieu de disparaître et porte une annulation.

**Un lot de cinq voitures au plus ne dit rien**, ni pendant ni après : l'image qui apparaît suffit. Choisir une voiture dont le preset de session n'est pas encore rendu n'en demande qu'une, et laissait à chaque fois un rapport à fermer. Un lot qui dépasse cinq en cours de route s'affiche à ce moment-là. Les voitures protégées d'un petit lot ne sont donc pas annoncées ; le clic droit et `Réglages › Vignettes` les proposent toujours (GRILLE§7.1).

## 8.2 États

- **Déplié** : le titre, la barre et `47 / 312`, la voiture en cours, le temps restant et « Annuler ».
- **Réduit** : une barre d'une ligne — la pile n'a qu'une forme (§4.2bis de `SPEC.md`) —, **sans le nom de la voiture**, qui ferait clignoter le coin de l'écran.
- **Terminé** : le rapport reste jusqu'à fermeture explicite.

## 8.3 Trois règles de comportement

- **Le temps restant n'apparaît qu'après une dizaine de voitures** : avant, l'estimation est fantaisiste.
- **Annuler conserve ce qui est fait, et le dit** (« 148 vignettes générées · reprendre plus tard »).
- **Les cartes se remplissent une par une**, sans recharger la grille ni perdre le défilement.

## 8.4 Génération et navigation

Elle ne bloque rien : filtres, tri, navigation et lancement restent disponibles ; changer de filtre réordonne la file.

---

# 9. Repères visuels

Les valeurs (fonds, bordures, gris, largeurs minimales des deux grilles, gouttière, rayon) sont celles du design system et des composants de la grille. Seule règle propre à l'écran : **le rouge n'y paraît que sur la carte en session** (bordure et badge `SESSION`).

---

# 10. Hors périmètre

- **Aucune vignette du contenu de base n'est embarquée** : les previews Kunos sont des œuvres protégées, et un rendu des modèles Kunos une œuvre dérivée. Le contenu de base passe par la génération sur la machine de l'utilisateur, comme le reste.
- **Le traitement des images d'origine** (correction, détourage, harmonisation automatique) est écarté : on garde la source ou on en change.
- La vue tableau n'est concernée que par les trois interdits du §3.5.

---

# 11. Ce que l'implémentation a changé

Le plan d'origine décrivait **un** gabarit transparent et son versionnage ; l'implémentation en a fait trois presets (§5.6), a cuit le fond quand le preset le demande (§5.6), et a ajouté la version du code de rendu à l'identité d'une vignette (§5.4). Le texte ci-dessus est l'état actuel ; `CHANTIERS.md` garde le reste à faire.

## 11.4 Deux mesures qui ont corrigé la spec

Relevées sur les 178 voitures officielles :

- **le fond des previews Kunos est plat et quasi noir** : ce qu'on prend pour un halo derrière la voiture est la flaque au sol devant elle. Un dégradé radial derrière la voiture aurait été une erreur ;
- **la voiture n'occupe que 66 % de la largeur** du cadre, et elle y est basse (33 % de marge en haut, 17 % en bas).

**Les deux côtés se mesurent avec le même instrument** : à marge nulle, notre cadrage n'occupe déjà que ~75 % de la largeur, parce qu'il ajuste la boîte englobante projetée en 3D, plus grande que la silhouette.

---

*Pit Box · spécification grille · maquette de référence `pit-box-barre-et-grille.html`*
