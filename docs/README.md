# docs/ — Index

Documentation de conception de Pit Box (gestionnaire de mods Assetto Corsa).
Ce fichier liste **tout** le contenu de `docs/` : si un fichier est là, il est
dans cette liste. Un fichier ajouté sans sa ligne d'index est un fichier que
personne ne retrouvera.

## Comment le code renvoie ici

Le code porte près de 2 800 renvois `§` vers ces documents. Un numéro seul ne
dit pas lequel — le numéro `5.3` existe dans quatre specs à la fois — donc **un `§` nu
désigne `SPEC.md`** et les autres documents portent une étiquette :

| Étiquette | Document |
| --- | --- |
| *(rien)* | `SPEC.md` |
| `SESSION§` | `SPEC-session.md` |
| `METEO§` | `SPEC-meteo.md` |
| `CHAMP§` | `SPEC-championnats.md` |
| `MCP§` | `SPEC-mcp.md` |
| `DISC§` | `SPEC-disciplines.md` |
| `GRILLE§` | `SPEC-grille.md` |
| `PILOTE§` | `SPEC-ecran-pilote.md` |
| `WIKI§` | `SPEC-wikipedia-fiche-detail.md` |
| `PREVIEW§` | `SPEC-preview-3d-kn5.md` |
| `FMOD§` | `SPEC-engine-sound-fmod.md` |
| `MUSIQUE§` | `spec-module-musique_2.md` |
| `IMPORT§` | `SPEC-import.md` |
| `REFONTE§` | `SPEC-refonte-navigation-et-fiches.md` |
| `TEXTURE§` | `SPEC-texture-update.md` |
| `INDEX§` | `SPEC-index-bibliotheque.md` |
| `TAXO§` | `SPEC-taxonomies.md` |
| `REGLES§` | `SPEC-regles.md` |
| `DOSSIER§` | `SPEC-etat-dossier.md` |
| `ESPACE§` | `SPEC-sans-fichiers.md` |
| `EXPORT§` | `SPEC-export-bibliotheque.md` |
| `PITBOX§` | `SPEC-pitbox.md` |
| `FICHE§` | `SPEC-fiche-technique.md` |
| `RESULTAT§` | `SPEC-resultats.md` |
| `SETUP§` | `LOT-session-setup.md` |
| `CIBLE§` | `CIBLE-reglages-session.md` |
| `L1§` | `LOT1-forme-ecran-session.md` |
| `L2§` | `LOT2-selection-adversaires.md` |
| `L4§` | `LOT4-etat-de-piste.md` |
| `L5§` | `LOT5-refonte-ecran-session.md` |

`npm run check` vérifie que chaque renvoi tombe sur une section qui existe
(`scripts/check-refs.mjs`). **Conséquence pour qui édite un document ici :
renuméroter une section casse le contrôle**, et c'est voulu — c'est la seule
chose qui rendait jusqu'ici une renumérotation invisible au code.

### L'histoire du contrôle, et ce qu'il ne voit pas

*Sorti de `CLAUDE.md`, où il était relu à chaque session sans y servir de consigne.*

`npm run check` vérifie que chaque renvoi **du code** tombe sur un titre qui
existe, et **tous y tombent** : le socle (`scripts/refs-baseline.json`) est
vide. Le contrôle est donc strict — le moindre renvoi sans cible fait échouer
`npm run check`. Il a démarré avec 348 renvois cassés hérités de
renumérotations successives ; ils ont tous été repris.

**Les renvois de `docs/` sont un rapport, pas une porte — et leur règle n'est pas
celle du code.** Le contrôle n'a longtemps regardé que `src/` et `src-tauri/` :
les documents qui *définissent* les sections n'avaient jamais eu leurs propres
renvois vérifiés. Dans un document, **un `§` nu vaut d'abord le document
lui-même** — une spec qui écrit « voir §7.2 » parle de son §7.2, et c'est le cas
le plus courant de loin (401 des 679). Appliquer la règle du code les
condamnerait tous. L'ordre est : le document, puis l'étiquette, et un défaut
seulement quand ni l'un ni l'autre ne répond.

**Les 76 renvois sans cible ont été repris, et cette moitié est donc devenue une
porte** — un renvoi mort dans `docs/` fait désormais échouer `npm run check`, au
même titre qu'un renvoi mort dans le code. Trois familles y étaient : des
sections déplacées (le §9 de `SPEC.md` est parti dans `SPEC-session.md` et a été
renuméroté, d'où onze renvois morts dans le seul `LOT1`), des renvois vers une
autre spec écrits sans étiquette, et sept sous-sections de `REFONTE§14` écrites
**en gras au lieu de titres** — elles existaient, aucun outil ne les voyait.

**Les 137 `§` nus qui sortaient de leur document ont été relus un par un**
(2026-09-16) : **75 visaient une autre spec** et portent désormais leur
étiquette — un document compagnon (`kn5-format.md`, le plan de refonte) renvoie
à la spec qu'il accompagne, et une entrée de `CHANTIERS.md` renvoie à la spec de
son chantier. Les **62 restants sont corrects** : un `§` nu vaut `SPEC.md`,
c'est la convention.

Ce second compteur **n'a donc pas vocation à tomber à zéro** — il est un
**fil-piège** : s'il bondit, quelqu'un a écrit des renvois sans se demander vers
quel document ils pointaient. Aucune règle mécanique ne sépare les deux cas, il
faut lire la phrase. `node scripts/check-refs.mjs --docs` liste le détail.

**Deux angles morts découverts en le vidant.** Une section peut exister sans
qu'aucun outil la voie : `REFONTE§14.1` à `14.7` étaient en **gras**, pas en
titres. Et un `§` nu peut être **avalé comme auto-renvoi** — le `§4` du plan de
refonte se résolvait sur son propre « 4. Les lots » alors qu'il visait
`REFONTE§4`, donc il paraissait juste tout en étant faux.

Le mécanisme du socle reste, pour le jour où une refonte en casse trente d'un
coup : `node scripts/check-refs.mjs --update` les gèle et on les reprend par
lots. **Mais on ne grossit pas le socle pour faire taire une erreur** — il est
là pour se vider, et il est vide.

## Référence principale

- **`SPEC.md`** — spécification de référence, organisée par domaine
  (architecture, identité/import, tags, fiche technique, bibliothèque,
  skins/sons/apps, lancement de session, maintenance, config, conventions).
  **Point d'entrée** : commencer ici. Décrit l'app telle qu'elle fonctionne.

## Les gros domaines, sortis dans leur fichier

- **`SPEC-session.md`** — **lancement de session** : la bibliothèque comme
  sélecteur, le pilotage par preset Quick Drive, l'écran de réglages avec le
  plateau et les conditions, la coexistence des deux aperçus 3D. Extrait du §9
  de `SPEC.md`. Le code y renvoie par `SESSION§`. Ce qu'on a lu dans le code de
  CM pour en fixer les règles est dans `L4-cm-launch-research.md`.
- **`SPEC-resultats.md`** (`RESULTAT§`) — **les sessions roulées** : le journal
  des lancements, l'historique tiré du fichier du jeu et des copies de Content
  Manager sans doublon ni prise de vue, l'écran du retour du jeu (Again,
  replay, screenshots), et le retrait des copies de vignettes dans CM. Un
  document à part parce qu'il traverse la session, les vignettes, les médias et
  la Maintenance.

- **`SPEC-meteo.md`** (`METEO§`) — **la météo** : le `WeatherPlan` comme entité
  nommée de la bibliothèque, les cinq contrôleurs météo de CSP et ce qu'on en
  expose, les plans Pure lus en lecture seule, et les plans générés par
  intention (beau temps, couvert, pluie, imprévisible) tirés par Pit Box à
  partir d'une graine. Porte les deux règles qui tiennent le reste : **un plan
  couvre un lancement, jamais un week-end** — contrainte du moteur, démontrée au
  METEO§1 — et **une manche stocke une graine dont chaque lancement dérive la
  sienne**, sans quoi la météo incertaine est incompatible avec la compétition.
  Contrat commun à l'écran de session et à l'éditeur de championnat.

- **`SPEC-championnats.md`** (`CHAMP§`) — **les championnats** : créer une
  saison, la courir, en tenir le classement, et lire celles que la communauté
  publie au format de CM. Porte la règle qui tient le reste : **une manche est
  un événement, pas un démarrage du jeu** — elle contient un ou plusieurs
  lancements, sinon un week-end sprint devient deux manches et le calendrier
  ment. Ajoute au format de CM les écuries (avec la hiérarchie par ballast et
  restrictor, convention relevée dans les championnats publiés), les formats de
  week-end libres, les règles de grille et l'arbitrage manuel. **Import à sens
  unique** : aucun export `.champ`. Mesures sur six championnats téléchargés,
  qui servent de corpus de test. Maquette :
  `maquettes/pitbox-championnats.html`. **Spécifiée, pas encore construite.**

- **`LOT-refonte-championnats.md`** — **la refonte des écrans de championnat**
  (2026-12-11), à construire : un championnat a trois temps (brouillon, lancé,
  couru) et l'écran montre celui où l'on est ; un seul geste principal par
  écran, la séance suivante. L'assistant de création en cinq étapes, la frise
  du week-end qui remplace l'agenda, la barre d'action et ses états (en piste,
  interrompue), le plateau groupé par écurie, les données qui manquent aux
  règlements (durées réelles, plateau, calendrier). Pas d'étiquette tant que le
  code n'y renvoie pas. Maquette : `maquettes/pitbox-championnats-refonte.html`.

- **`SPEC-disciplines.md`** (`DISC§`) — **les disciplines et leurs
  règlements** : un règlement par saison réelle, groupé par ère, avec ce qui
  fait foi (barème, résultats retenus, transposés quand le calendrier diffère),
  des réglages conseillés copiés dans la saison, l'arbitrage en trois moments
  et l'app Lua CSP de Pit Box qui juge en jeu. Une seule discipline pour
  l'instant, Grand Prix ; ses 78 saisons et leurs sources sont dans
  `src-tauri/crates/championship/data/grand-prix.json`. **Spécifiée, pas
  construite.**

- **`SPEC-mcp.md`** (`MCP§`) — **le connecteur IA** : un serveur MCP par lequel
  Claude, ChatGPT ou Gemini lisent la bibliothèque en requêtes à facettes et
  proposent des championnats, toujours en **brouillon** validé par le
  `CHAMP§13`, jamais activés ni lancés. Lot 1 local (un pont stdio, aucun port
  ouvert, aucun secret), lot 2 les téléchargements proposés par la liste de
  liens. Le relevé qui a décidé de l'architecture est dans `mcp-research.md`.
  **Spécifié, pas construit.**

## Import (le domaine le plus dense)

- **`SPEC-import.md`** — l'arbre de décision de l'import et la table des
  mécanismes de pose, sur une page. **Il ne double pas `SPEC.md` §4, il le rend
  vérifiable** : le §4 énonce les règles une par une avec le *pourquoi* de
  chacune, celui-ci les montre **ensemble** — la seule façon de voir qu'une
  règle en contredit une autre. C'est ainsi que `mods/` a pu figurer des mois
  dans la liste des dossiers qu'AC lit : personne ne pouvait voir la liste et
  ses conséquences en même temps. À lire **avant** de toucher à une règle
  d'import, et à rejouer contre les six archives de référence qu'il liste.
  En cas d'écart, `SPEC.md` fait foi, et la relecture se fait en même temps que
  la modification de la règle — jamais après. Le code y renvoie par `IMPORT§`.

## Instructions par lot — livrées, gardées pour leurs arguments

Cinq instructions ont piloté la construction de l'écran de session, dans cet
ordre. Toutes **livrées**. On les garde parce que le code y renvoie et parce
qu'elles portent les *arguments* derrière les choix — la partie qu'on ne
retrouve pas deux fois. `SPEC-session.md` décrit ce que l'écran **est**
aujourd'hui ; celles-ci disent ce qui a été demandé et pourquoi. En cas
d'écart, `SPEC-session.md` fait foi.

- **`CIBLE-reglages-session.md`** (`CIBLE§`) — la cible de l'écran : le bloc
  Adversaires où **le filtre remplace les onglets**, le plateau, les grilles
  enregistrées, l'import Content Manager. C'est lui qui porte « le filtre
  définit le vivier, jamais le plateau ».
- **`LOT-session-setup.md`** (`SETUP§`) — corrections et réorganisation de
  départ, SETUP§1.1 à SETUP§1.9 puis SETUP§2.1 à SETUP§2.11. C'est à ces deux moitiés que le lot 5
  renvoie quand il écrit « la règle 1.2 du lot 1 » et « le 2.6 du lot 2 ».
- **`LOT1-forme-ecran-session.md`** (`L1§`) — la forme de l'écran de réglages.
- **`LOT2-selection-adversaires.md`** (`L2§`) — la sélection d'adversaires.
- **`LOT4-etat-de-piste.md`** (`L4§`) — les presets d'état de piste de Content
  Manager.
- **`LOT5-refonte-ecran-session.md`** (`L5§`) — la refonte : le type devient la
  navigation, le repli `Performance`, le bloc `CONDITIONS` unique, la page
  adversaires. Il porte le principe directeur de l'ensemble — « un réglage se
  range selon sa portée, jamais selon sa fréquence d'usage ».

## Chantiers en cours

- **`CHANTIERS.md`** — le journal de bord : où en est chaque chantier, ce qui
  reste, et surtout **les pièges déjà payés une fois**. Il vivait dans
  `CLAUDE.md`, où il pesait 55 % du fichier relu à chaque session pour un
  contenu qui n'est pas une consigne. Son index en tête (une ligne par
  chantier) a quitté `CLAUDE.md` à son tour ; celui-ci n'y garde qu'un renvoi.
  **Point d'entrée pour reprendre un chantier à froid.**

Chacun porte en plus sa propre spec, et c'est elle qui décrit ce que l'app
fait — en cas d'écart, la spec fait foi.

- **`SPEC-refonte-navigation-et-fiches.md`** — rail à deux rangs, inventaire
  unique des compléments, anatomie de fiche commune. **Livrée, gardée en
  archive** pour ses arguments et parce que le code y renvoie : ce que l'app
  fait est dans `SPEC.md`. Ses questions encore ouvertes sont à son §14.
- **`PLAN-refonte-navigation.md`** — le plan de livraison en lots, et surtout
  les **mesures faites sur la bibliothèque réelle avant de commencer** : elles
  ont supprimé un lot entier (la détection CSP des voitures existait déjà) et
  démenti le fourre-tout redouté au REFONTE§14.4.
- **`SPEC-index-bibliotheque.md`** (`INDEX§`) — l'état par défaut des écrans
  Circuits et Voitures devient un **index** de tuiles (pays ; familles puis
  marques). Porte la règle qui tient tout le reste : la tuile **pose une
  puce**, elle n'ouvre pas un second mécanisme. Livrée.
- **`SPEC-etat-dossier.md`** (`DOSSIER§`) — l'écran **Dossier du jeu** : le
  dossier Assetto Corsa tel qu'il est sur le disque, et pour chaque chemin
  d'où il vient (posé, remplace le jeu, en attente, dérive, à personne), avec
  une recherche qui couvre aussi la bibliothèque. **Lecture seule** au lot 1 ;
  les tailles sont collectées dès le lot 1 et affichées au lot 2. Porte la
  règle qui tient le reste : **un seul arbre, la provenance est un filtre**.
  Maquette : `maquettes/pitbox-etat-dossier.html`. Lot 1 livré ; le lot 2,
  les tailles, reste.
- **`SPEC-play-online.md`** — la page **Online** : rejoindre vite le bon
  serveur multijoueur, avec la bibliothèque qui juge chaque serveur (prêt,
  un clic, contenu à télécharger, bloqué). Organisée autour de deux cas —
  rejoindre un serveur connu, réussir à y entrer — les filtres venant après.
  Le lancement par CM a été vérifié en jeu avant de construire
  (`online-join-research.md`, qui garde aussi les relevés du lobby et les
  pistes écartées). Livrée, v1 et v2 ; ce qui reste est dans `CHANTIERS.md`.
- **`SPEC-sans-fichiers.md`** (`ESPACE§`) — **supprimer sans tout perdre** :
  « Supprimer » propose par défaut de garder le mod **en vitrine** (fichiers
  lourds supprimés, squelette de quelques dizaines de Ko, saisies et fiche
  technique gardées), et la suppression complète en second choix. Un mod en
  vitrine ne va plus dans le jeu et se **récupère en réimportant son archive**
  (l'import le réhydrate au lieu de le ranger en doublon). Note aussi l'origine
  des archives (`Zone.Identifier`). **Livré** ; ses écarts assumés et ses
  pièges sont à son §10.
- **`SPEC-export-bibliotheque.md`** (`EXPORT§`) — **exporter et importer une
  bibliothèque** dans un fichier `.pitbox` (`PITBOX§`) de quelques Mo : base, squelettes,
  classement, sessions, profils, préférences ; aucun fichier jouable, aucun
  chemin de la machine d'origine. Import dans une installation vide seulement,
  tous les mods en vitrine, apps et autres mods compris. Repose sur
  `ESPACE§`. **Construit, derrière un interrupteur** (visible sous `tauri
  dev` seulement) ; ses écarts assumés et ses pièges sont à son §10.
- **`SPEC-pitbox.md`** (`PITBOX§`) — **le fichier `.pitbox`** et les archives
  `.zip` de mods exportées par Pit Box, qui partagent sa fiche : un
  manifeste qui dit ce qu'il contient, un dossier par élément (championnat,
  règlement, plan météo, règles, grille, session, profil, preset de vignettes,
  mods joints avec l'accord de qui partage, et la bibliothèque, seule dans son
  fichier), des refus francs pour un fichier d'une version plus récente, et un
  import qui ne remplace jamais rien (copie numérotée en cas de conflit).
  **Livré.**
- **`SPEC-fiche-technique.md`** (`FICHE§`) — la **fiche technique** d'une
  voiture passe en base, une source par valeur (modifié par vous › physique du
  mod › `ui_car.json` › tags), lit la physique déchiffrée au lieu de deviner
  (transmission, turbo, rapports, réservoir), affiche l'**électronique**
  (ABS, antipatinage, EDL, DRS, KERS, ERS) et devient **éditable**. Mesures
  sur 104 voitures, refaites sur 397. Maquette
  d'origine : `maquettes/archive/pitbox-fiche-technique.html`. **Livrée.**
- **`SPEC-taxonomies.md`** (`TAXO§`) — marques, pays et familles de catégorie
  sont des **termes** (nom canonique, alias, emblème), curés dans les onglets
  Marques, Familles et Pays de Classement. **Livré** ; ce qui reste est dans
  `CHANTIERS.md`.
- **`SPEC-regles.md`** (`REGLES§`) — livrer des règles par défaut et les faire
  évoluer sans jamais écraser le travail de l'utilisateur : un **catalogue**
  en lecture seule, remplacé à chaque mise à jour, et une **surcouche** des
  décisions de l'utilisateur. **Livré** : tables de taxonomie et règles en
  liste, identifiants, rapport de mise à jour, écran Règles, export et import
  des décisions.
- **`SPEC-grille.md`** — lisibilité des cartes, affichage du nom, et
  **régénération des vignettes**. Porte la distinction qui structure le reste :
  « les voitures sombres sont indiscernables » recouvre deux problèmes — la
  carte qui ne se détache pas de la page (§2) et deux voitures sombres qui se
  ressemblent (§5). Les confondre conduit à régler le mauvais. La carte et le
  nom sont livrés ; les vignettes régénérées, construites, sont éteintes.
- **`SPEC-ecran-pilote.md`** — le corps (mannequin 3D) et la tenue en trois
  pièces, choisis par voiture et posés en jeu. Porte l'asymétrie fondatrice :
  le corps est désigné par la physique de la voiture, la tenue par sa livrée.
  La seule description de l'écran (SESSION§5 y renvoie).
- **`SPEC-wikipedia-fiche-detail.md`** — l'article Wikipédia du
  véhicule ou du circuit réel, en entier, dans un onglet distinct de la description de
  l'auteur. Deux contraintes commandent tout le reste : la fonctionnalité est
  **décorative** (l'ambiguïté n'affiche rien, l'absence n'est pas une erreur),
  et l'affichage doit rester une **collection** au sens du droit d'auteur —
  jamais fusionné avec la description, jamais reformulé ni traduit.
- **`SPEC-preview-3d-kn5.md`** — le rendu 3D natif : parsing KN5 en Rust →
  glTF → three.js dans la webview. Décision d'architecture, layout binaire du
  format, et ce que l'aperçu fait : greffes CSP, pilote, braquage, cache,
  réglages. Les mesures et les pistes écartées sont dans
  `preview3d-research.md`.
- **`SPEC-engine-sound-fmod.md`** — écouter le vrai moteur d'une voiture en
  passant par les DLL FMOD livrées avec Assetto Corsa, au lieu de deviner le
  ralenti par analyse du signal. Contient la position prise sur la licence
  FMOD et les règles tirées des **écarts d'ABI mesurés** (FMOD§2bis) ; la
  démonstration de chacun, les mesures et le journal des lots sont dans
  `fmod-research.md`.

## Pistes instruites, pas encore ouvertes

- **`SPEC-classes.md`** — **document de travail**, pas encore une spec : la
  correction du classement des mods. Un catalogue fermé de classes réelles
  (les voitures qui courent ensemble) contre lequel les règles classent, au
  lieu d'une bibliothèque qui n'est qu'un échantillon ; le vocabulaire classe
  / famille / type ; des libellés neutres, sans nom protégé ; les types et le
  niveau des circuits. Une fois validé, il se fond dans `SPEC-taxonomies.md`,
  `SPEC-regles.md`, `SPEC-championnats.md` et `SPEC-disciplines.md`.
- **`SPEC-texture-update.md`** — les *texture updates* (un dossier de textures à
  copier dans **chaque** livrée d'une voiture), qui ne sont ni une livrée ni une
  couche telle qu'on les pose. Contient la **règle de détection mesurée** —
  100 % des fichiers du mod sont des textures de son `.kn5`, contre 58 % au
  maximum pour 75 livrées réelles ; 0 livrée sur 3585 dépourvue des quatre
  marqueurs de livrée — et les deux points de conception à trancher avant de
  coder. Rien n'est implémenté.
- **`windows-code-signing.md`** — signature Authenticode de l'installateur
  (écran SmartScreen « Éditeur inconnu »). À lire **avant** d'acheter un
  certificat : deux pièges y sont documentés, dont l'impossibilité depuis
  juin 2023 de mettre un `.pfx` dans les secrets de la CI.

## Formats de fichiers, mesurés sur des fichiers réels

Ce ne sont pas des specs mais des relevés : ce que le format fait *vraiment*,
avec la méthode de vérification. Toute découverte s'écrit là, pas seulement
dans un commentaire de code.

- **`kn5-format.md`** — le format des modèles 3D d'Assetto Corsa : écarts
  constatés avec la spec, réponses à ses questions ouvertes.
- **`fmod-research.md`** — l'écoute par FMOD au fil de sa construction : les
  écarts d'ABI de la DLL 1.08 (dont une structure dont la disposition
  documentée est fausse d'une manière qui ressemble à un succès), les mesures
  au banc et sur le corpus, le déchiffrement de `data.acd`, les pièges payés.
- **`fsb5-format.md`** — le format des banks de son FMOD (`.bank`) : conteneur
  FSB5, codec FADPCM, hypothèses écartées. **Son heuristique de ralenti est une
  impasse assumée** (40 sur 91) : elle ne sert plus que de repli et ne doit pas
  être retouchée — le paragraphe « Trouver le ralenti » explique pourquoi.

## Recherches préalables — pourquoi une piste a été abandonnée

À lire **avant** de retenter quelque chose dans ces directions.

- **`csp-driver-research.md`** — appliquer le pilote en jeu : ce qui marche
  (`[DRIVER3D_MODEL]` d'un `ext_config.ini` pour le corps, le `skin.ini` de la
  livrée pour la tenue), ce qui ne marche pas, et les quatre pistes écartées.
- **`csp-shot-research.md`** — rendre dans le jeu la vignette d'une voiture
  protégée (`ac.GeometryShot`) : ce qui marche (rendu, cadrage, transparence,
  sortie du jeu) et l'éclairage, qui reste le point bloquant.
- **`preview3d-research.md`** — l'aperçu 3D intégré, au fil de sa
  construction : diagnostics, bancs de mesure (anticrénelage, reflet,
  scintillement, poids du cache), et les pistes essayées puis retirées (sol
  brillant, VSM, SMAA, WebP sans perte…). À lire avant d'y retoucher.
- **`showroom-3d-preview-research.md`** — les trois pistes explorées pour
  l'aperçu 3D (fenêtre Content Manager, parser maison, `acShowroom.exe`), et
  pourquoi l'intégration de la fenêtre native a été abandonnée.
- **`L4-cm-launch-research.md`** — pilotage de Content Manager, mené sur la
  source primaire AcTools. Dit pourquoi `race/config`/`PreparedConfig` a été
  abandonné : il ne déclenche pas le téléchargement CSP automatique, bug
  confirmé empiriquement et cause trouvée dans `GameWrapper.StartAsync`.
- **`youtube-music-research.md`** — jouer de la musique depuis YouTube : le
  lecteur intégré officiel comme seule voie, ce que l'essai a établi (lecture
  en dev et dans l'app construite, volume, connexion), les pièges payés.
- **`online-join-research.md`** — rejoindre un serveur online via CM avec la
  voiture choisie : `race/online` plutôt que `race/online/join`, la
  réinjection de `__FEATURES` indispensable sur AssettoServer, le skin imposé
  par le serveur. Six essais réels, un refus encore inexpliqué.
- **`overtake-updates-research.md`** — savoir qu'un mod d'overtake.gg a une
  mise à jour sans rien télécharger : pages et flux RSS derrière un défi
  anti-robot, le sitemap seul ouvert et porteur de la date de dernière
  version, et les deux questions à poser à Overtake avant de coder.
- **`mcp-research.md`** — comment ChatGPT, Gemini et Claude atteignent un
  serveur MCP sur un PC Windows : le stdio des applis de bureau, l'adresse
  publique en HTTPS et OAuth des versions web, l'appli Gemini réservée aux
  États-Unis ; et pourquoi ni serveur HTTP local ni tunnel fourni par Pit Box.
- **`mcp-banc-essai.md`** — quatorze demandes types à passer à la main dans Claude
  Desktop après chaque changement des consignes du connecteur, avec le
  comportement attendu de chacune et le relevé des passages.
- **`essais-championnats/`** — **les essais en jeu des règlements** : l'app Pit
  Box qui arbitre en course (DISC§6) ne se prouve qu'en jeu, et une trentaine
  de disciplines ne demandent qu'une poignée d'essais.
  - **`essais-championnats/README.md`** — le plan : les essais à passer, dans
    quel ordre, ce que chacun doit montrer, le mode test, le relevé des passages ;
  - **`essais-championnats/csp-en-jeu.md`** — **la référence de ce qu'on a
    constaté en jeu** : ce que fait vraiment chaque appel de CSP, et ce que le
    jeu fait seul (essence, gommes, IA, stands, résultats, séances, affichage,
    lancement), avec l'essai et l'origine de chaque constat ; à lire avant
    d'appeler une fonction de `physics` jamais vue marcher ;
  - **`essais-championnats/matrice.md`** — générée par `npm run referee:race` :
    les règlements livrés regroupés en profils (le même travail pour l'app), le
    plus petit jeu d'essais qui voit toutes les règles ;
  - **`essais-championnats/ux/referentiel-hud-par-epoque.md`** — ce que le
    joueur voyait et subissait à chaque époque (HUD, TV, sanctions), et les
    décisions qui en découlent ;
  - **`essais-championnats/ux/audit-ux-ui.md`** — l'audit UX/UI des fenêtres
    de l'app en jeu sur le banc (Super Touring 1998), avec ses maquettes
    (`ux/maquettes/`, HTML et PNG) ; les captures et les prompts de travail
    restent hors du dépôt ;
  - `essais-championnats/apercu/` — générée, non versionnée : le travail de
    chaque profil, que lisent la course de contrôle et le banc en direct
    (`npm run referee:live`).
- **`qa/plan-de-test-qa.md`** — le plan de test QA des fenêtres de l'app en
  jeu : des scénarios sur le banc d'essai (la logique), puis dans le vrai jeu
  (le rendu, le masquage, la place des fenêtres).
- **`qa/synthese-2026-12-19.md`** — la synthèse des sessions du 19/12 (TV
  d'époque, sanctions d'époque, échelle, voie des stands) : livré, décidé
  sans consigne, contradictions, reste à confirmer en jeu.
- **`rules/sanctions-par-saison.md`** — ce que l'app en jeu juge, saison par
  saison, et comment (DISC§6.6) : un tableau généré depuis les données
  livrées et tenu par un test, qui ne s'écrit pas à la main.
- **`controller-onboarding-design.md`** — choix du périphérique de contrôle.
  Part d'un bug réel (des éléments d'interface se déplaçaient seuls, volant
  branché) : `mapping === "standard"` est *déclaré* par le périphérique, pas
  vérifié, et un volant en mode Xbox s'annonce standard.

## Données embarquées

- **`kunos_content_dates.json`** — table statique du contenu officiel Kunos
  (178 voitures + 21 circuits, tirés des dossiers réels). Pour chaque entrée :
  `year` (année du modèle) et `release` (date de sortie dans AC via son pack).
  Section `packs` = dates des DLC. **Le seul fichier de `docs/` que l'app lit
  vraiment** : `kunos_dates.rs` l'embarque par `include_str!`.
- **`src-tauri/rules/taxonomy-catalog.json`** (hors `docs/`, cité ici parce
  qu'on le cherche) — le catalogue des familles, alias et tags de pays, livré
  à tous les utilisateurs, et **`src-tauri/rules/default-tag-rules.json`**, celui
  des règles en liste. **Ne s'éditent pas à la main** : on cure dans l'app,
  puis `npm run rules:promote` (REGLES§2, `SPEC.md` §5). À côté,
  `rules/manifests/pre-layer-tables.json` est une photo **figée** qui ne sert
  qu'à la migration : ne jamais la mettre à jour.
- **`default-tag-rules-enriched.json`** — ontologie de tags (vocabulaire fermé
  + règles fusion/suppression/déduction/extraction/brand_fix). ⚠️ **Ce n'est
  pas le fichier que l'app charge** : elle sème
  `src-tauri/rules/default-tag-rules.json` dans le dossier de config au premier
  démarrage. Les deux ont divergé — celui-ci porte un groupe de règles de plus.
  L'éditer ne change rien au comportement de l'app.

## Story Mode — un chantier long, dans son propre dossier

- **`story/`** — **Story Mode et Create Your Own** : jouer des histoires
  entre deux courses, et l'éditeur qui sert à les écrire. Un chantier de
  plusieurs mois, développé sur `main` derrière un drapeau (`CLAUDE.md`,
  « Chantiers longs derrière un drapeau »). Le dossier a son propre
  `README.md`, qui dit ce qui y est et surtout **ce qui n'y est pas** :
  - **`story/SPEC-story-mode.md`** — la spec du moteur et de l'éditeur,
    **générique et en anglais** : ce que Pit Box doit faire pour n'importe
    quelle histoire. Ses titres ne sont pas numérotés, d'où l'absence
    d'étiquette `§` : le code y renvoie par le nom du fichier et le titre de
    la section (« SPEC-story-mode.md, *Events, retries and failure* »).
  - **`story/authoring/`** — le **guide d'auteur**, en anglais : donner son
    aspect à une histoire, pas à pas, sur une copie de l'exemple.
    - **`story/authoring/README.md`** — l'index, le kit de départ, les
      fichiers et leurs licences.
    - **`story/authoring/frames-and-skins.md`** — les téléphones, leurs apps,
      les habillages, ce qu'un Beat change dans le téléphone.
    - **`story/authoring/scenes.md`** — les lieux, leurs variantes, le flou et
      le son, où se trouve l'histoire.
  - **Rien de ce qui appartient à une histoire n'entre dans ce dépôt
    public** — personnages, intrigue, dialogues, lieux, réglages choisis par
    un auteur. Le document de conception complet et les maquettes d'écran,
    qui en sont pleins, restent sur la machine dans `story/private/`, exclu
    par `.gitignore`.

## Maquettes et captures

- **`maquettes/`** — les maquettes HTML, **datées**, avec leur propre index
  (`maquettes/README.md`) qui dit pour chacune ce qu'elle a servi à décider et
  si elle fait encore autorité. Les périmées vivent dans `maquettes/archive/` :
  gardées pour le *pourquoi* qu'elles portent, jamais pour savoir à quoi
  ressemble l'app. Une maquette apporte l'**UX**, jamais l'UI — voir
  `CLAUDE.md`, « Le design system fait foi, pas la maquette ».
- **`screenshots/`** — trois captures de l'app réelle (grille, tableau, fiche).

## Historique

- **`README-livrables.md`** (2026-06-29) — doc d'amorçage du projet, **périmée**
  (elle renvoie à `acmm-spec.md`, devenu `SPEC.md`). Gardée pour la trace ;
  `SPEC.md` fait foi en cas d'écart.
- **`spec-module-musique_2.md`** (2026-08-09) — spec de référence du module
  musique (§16 de `SPEC.md`), écrite pour une **autre stack** (C#/NAudio). Les
  écarts de transposition vers Rust/`rodio` sont documentés en tête de
  `src-tauri/src/music/engine.rs`, pas ici.

## Méthode de travail

- **`PIEGES.md`** — les bugs réels qui ont fait naître les conventions de
  `CLAUDE.md` et de `.claude/rules/` : le symptôme, la cause, pourquoi il ne se
  voyait pas en développement. Sortis des consignes, qui n'en gardent que la
  règle, pour alléger ce que chaque session relit.
- Le SPEC décrit *ce que l'app est*. Les **bugs** se corrigent directement avec
  Claude Code (pas dans le SPEC). Les **consignes d'implémentation** ciblées se
  donnent par sujet, en pointant la section concernée — jamais tout le SPEC en
  demandant « construis l'app ».
- Langue de travail : français. Thème Rosso Corsa (§12 de `SPEC.md`).
