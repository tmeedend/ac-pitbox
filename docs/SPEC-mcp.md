# Connecteur IA (MCP)

L'utilisateur demande un championnat à son assistant d'IA — « une saison GT3
de huit manches sur des circuits européens, avec les écuries de 2024 » — et
l'assistant le construit dans Pit Box, avec ce qui y est installé. Étiquette
des renvois : `MCP§`.

Ce document décrit ce que Pit Box expose à une IA et ce qu'il en accepte. Le
modèle d'un championnat est au `CHAMP§`, dont ce document est le premier
consommateur extérieur ; la météo au `METEO§` ; les téléchargements au §4.7 et
au §4.8. Les mesures et les pistes écartées sont dans `mcp-research.md`.

**Construit** : les lots 1 à 5 (5.1, 5.2 et 5.3) et le lot 7. Reste à faire :
les essais en vrai des lots 5 et 7 avec un assistant (§9).

## 1. Le principe

- **L'IA propose, l'utilisateur décide.** Tout ce que l'IA écrit est
  **nouveau** et marqué comme venant d'elle : un **brouillon** de championnat
  (`CHAMP§3`) au lot 1, une session, une grille ou un plan météo enregistrés
  aux lots suivants (§9). Elle ne remplace jamais ce qui existe : **la
  classification existante** (marques, pays, familles, catégories, règles) **ne
  change que par un clic de l'utilisateur**, jamais par un appel de l'IA. Une
  traduction de description (lot 7) s'affiche sans attendre, parce qu'elle ne
  remplace rien : le texte du mod reste à un clic. L'activer, le
  lancer, le modifier ou le supprimer restent des gestes de l'utilisateur,
  dans Pit Box.
- **La bibliothèque est la vérité.** L'IA ne connaît pas l'installation de
  l'utilisateur : Pit Box la lui décrit, et la validation du `CHAMP§13` juge
  chaque proposition contre elle. Un championnat qui réclame une voiture
  absente est refusé au lot 1 ; il devient une proposition de téléchargement
  au lot 2 (§8).
- **Données en entrée, données en sortie.** L'IA reçoit des listes et des
  anomalies structurées, jamais des phrases à interpréter ; elle rend un
  brouillon au format du modèle, jamais un fichier du jeu. C'est la raison
  pour laquelle les anomalies n'ont pas de texte (`METEO§10`, `CHAMP§13`).
- **Rien ne sort sans que l'utilisateur l'ait allumé.** Le connecteur est
  éteint par défaut ; tant qu'il l'est, aucune IA ne peut rien lire.

## 2. Qui peut se connecter

Le relevé (`mcp-research.md`) a tranché : **les applis de bureau savent lancer
un serveur MCP local, les versions web n'atteignent qu'une adresse publique.**

| Client | Lot 1 | Comment |
| --- | --- | --- |
| **Claude Desktop** | oui | paquet `.mcpb` posé par Pit Box, installé d'un double-clic |
| **ChatGPT, appli de bureau** | oui | serveur local ajouté dans ses réglages MCP (Pit Box affiche quoi saisir) |
| **Gemini CLI**, Claude Code, autres clients locaux | oui | même serveur local, configuration affichée par Pit Box |
| **ChatGPT web, appli Gemini** | non | exigent une adresse publique en HTTPS et OAuth : écarté (§10) |

L'appli Gemini grand public n'accepte de connecteurs personnalisés qu'aux
États-Unis : hors de ce pays, Gemini n'est atteignable que par Gemini CLI,
quelle que soit l'architecture de Pit Box.

## 3. L'architecture, telle que l'utilisateur la voit

- **Un pont local.** L'appli d'IA lance un petit exécutable livré avec Pit Box
  (`pitbox-mcp.exe`), qui dialogue avec elle en stdio et relaie vers Pit Box
  par un canal réservé à l'utilisateur Windows courant. **Aucun port réseau
  n'est ouvert**, aucun compte n'est créé, aucun secret n'existe.
- **Pit Box répond, le pont ne sait rien.** Les outils, la bibliothèque, la
  validation et l'écriture des brouillons sont dans Pit Box ; une seule base,
  un seul écrivain, et l'écran voit le brouillon arriver.
- **Une nouvelle version de Pit Box arrive seule chez l'assistant.** Le pont
  ne connaît aucun outil : la liste, les descriptions et les réponses viennent
  de Pit Box. Rien n'est à réinstaller côté client pour un outil nouveau.
- **Pit Box fermé en cours de route ne coupe pas le connecteur** — une mise à
  jour le ferme, l'utilisateur aussi. Le pont garde la poignée de main du
  client ; à la requête suivante, il attend le tube (sans jamais rouvrir Pit
  Box lui-même : un Pit Box fermé par une mise à jour serait relancé sous les
  pieds de l'installateur), rejoue la poignée de main au nouveau Pit Box, et
  **dit au client que la liste d'outils a pu changer**
  (`notifications/tools/list_changed`, annoncé par Pit Box dans ses
  capacités) — le client qui sait l'entendre la relit sans redémarrage. Tant
  que Pit Box ne revient pas, chaque requête reçoit une erreur que l'IA peut
  dire : Pit Box est fermé, il faut le rouvrir. Valable pour tout client, pas
  seulement Claude Desktop.
- **Un pont plus ancien se signale.** Claude Desktop garde sa propre copie du
  pont, faite avec le paquet ; un pont plus ancien marche, sans ce qui est
  venu depuis (suivre Pit Box à travers une mise à jour, d'abord). Pit Box
  compare l'exécutable qui se connecte à celui qu'il livre, et Réglages ›
  Connecteur IA le dit, avec le remède : refaire le paquet et l'installer.
- **Le pont est installé à côté de `pitbox.exe`, et ne parle qu'à lui.** Avant
  de relayer quoi que ce soit, il vérifie que le tube est servi par ce
  `pitbox.exe`-là ; sinon il refuse, sans rien envoyer.
- **Pit Box fermé** : le pont l'ouvre, comme un lien `acmanager://` ouvre CM,
  et l'attend moins de dix secondes (le délai que ChatGPT de bureau laisse à
  un serveur pour démarrer). Pit Box ouvert sans tube, c'est le connecteur
  éteint : le pont n'en ouvre pas un second. Dans les deux cas où il ne peut
  pas relayer, le pont répond à chaque requête que le connecteur est éteint,
  et l'IA le dit à l'utilisateur.
- **Réglages › Connecteur IA** : l'interrupteur (éteint par défaut), ce qui
  part chez l'éditeur de l'IA (§6), de quoi brancher chaque client, et l'état
  (allumé ou éteint, et les clients qui ont appelé depuis le démarrage, sous
  le nom qu'ils se donnent, avec l'heure de leur dernier appel).
  - **L'interrupteur s'applique tout de suite**, sans attendre le bouton
    Enregistrer de l'écran : une case cochée qui attendait se lisait comme un
    connecteur en panne. Allumé sans tourner, le connecteur le dit (il n'a
    pas pu démarrer). **L'éteindre coupe aussi les sessions en cours** :
    un assistant connecté perd l'accès tout de suite, pas à sa prochaine
    connexion.
  - **Claude Desktop** : un bouton écrit un paquet `.mcpb` et le montre dans
    l'Explorateur ; on le glisse dans la fenêtre de Claude Desktop (ou on
    l'installe depuis ses réglages d'extensions), qui demande confirmation.
    Le paquet n'est pas ouvert directement : la version de Claude Desktop du
    Microsoft Store n'associe pas l'extension `.mcpb`, et Windows demande
    alors avec quel programme l'ouvrir.
  - **ChatGPT de bureau, Gemini CLI** : les lignes à coller dans leur
    configuration, avec un bouton pour les copier.
  - **Chaque client lance le pont avec le chemin de ce Pit Box** : c'est le
    seul qu'il ouvre et le seul auquel il se fie au bout du tube. Claude
    Desktop range la copie du pont dans son propre dossier, sans `pitbox.exe`
    à côté : le chemin passe par le paquet.
  - Le pont introuvable à côté de Pit Box est signalé, et l'installation dans
    Claude est alors impossible.
- **Sans les championnats, le connecteur reste, mais n'en dit rien.** Tant
  que `FEATURE_CHAMPIONSHIPS` les cache dans les builds livrés, leurs outils
  (championnats, écuries, règlements, formats de week-end), leur modèle de
  demande et leurs consignes sont retirés ; un appel par leur nom est refusé
  comme un outil inconnu. Restent la bibliothèque, les sessions, les grilles,
  les plans météo, le classement et la traduction des descriptions.

## 4. Ce que l'IA peut lire

Des **requêtes à facettes**, paginées et compactes, plutôt qu'un inventaire
d'un bloc : une bibliothèque de mille voitures ne tient pas dans le contexte
d'un modèle, et l'IA n'a besoin que de ce qui répond à la demande.

| Outil | Rend |
| --- | --- |
| `library_overview` | le nombre de voitures et de circuits, et les valeurs de chaque facette : marques, familles de voitures (identifiant, nom, nombre de voitures), classes de voitures (leur nom anglais), catégories de circuit, pays, décennies, tags |
| `search_cars` | les voitures d'après marque, famille, classe (identifiant ou nom anglais ; `category` reste lu comme son ancien nom), pays, années, tags, puissance, masse, texte libre ; chaque voiture rend `class_id`, `class_label` et `car_type` (route ou course) |
| `get_car` | une voiture : fiche technique (`FICHE§`), classe, et ses livrées (nom, numéro, pilote, pays) |
| `search_tracks` | les circuits d'après pays, longueur, places au départ, tags, texte libre |
| `get_track` | un circuit : ses layouts, avec longueur, places au départ et position connue ou non (météo réelle, `CHAMP§5.5`) |
| `list_teams` | les écuries de la bibliothèque (`CHAMP§4`) |
| `list_rulesets` | les règlements livrés et ceux de l'utilisateur (`CHAMP§9.1`) ; pour chacun, discipline, saison, barème, résultats retenus, longueur de référence, réglages conseillés, règles arbitrées, prérequis et fiche d'explication (`DISC§2`, lot 6) |
| `list_weekend_formats` | les modèles de week-end (`CHAMP§6.1`) |
| `list_weather` | les plans météo nommés, les intentions de plan généré, la météo réelle (`METEO§`) |
| `list_saved_grids` | les grilles enregistrées, avec leurs voitures (`SESSION§`) |
| `list_saved_sessions` | les sessions enregistrées, avec leur circuit et leur format |
| `list_championships` | les championnats existants : nom, état, nombre de manches |
| `get_championship` | un championnat, au format du brouillon (pour « le même que X, mais… ») |
| `get_taxonomy` | une table de classement, au choix : marques, pays, familles ou catégories de circuit (lot 5, §9) |
| `list_unresolved` | ce que le classement n'a pas su ranger (lot 5, §9) |
| `explain_classification` | d'où vient le rangement d'une voiture ou d'un circuit (lot 5, §9) |
| `list_rules` | les règles de classement, avec le nombre de mods que chacune touche (lot 5, §9) |
| `get_display_language` | la langue affichée par Pit Box, et si elle suit Windows (lot 7, §9) |
| `list_descriptions_to_translate` | les prochaines descriptions sans texte dans une langue, dans toute la bibliothèque ou parmi les mods demandés (`ids`) (lot 7, §9) |

Les identifiants rendus sont ceux de la bibliothèque (`ks_nordschleife`,
`rss_gtm_lanzo_v8`) : ce sont eux que le brouillon référence.

**Ce qui est lu est ce que l'utilisateur verrait.** Une voiture désactivée,
en vitrine (`ESPACE§`) ou masquée par un filtre de l'utilisateur figure avec
son état ; une proposition qui engage une voiture ou un circuit en vitrine est
refusée, puisqu'ils ne peuvent pas rouler.

## 5. Ce que l'IA peut écrire

Au lot 1, trois outils d'écriture, et seulement trois (les lots suivants en ajoutent, §9) :

| Outil | Effet |
| --- | --- |
| `validate_championship` | juge un brouillon sans rien écrire ; rend les anomalies du `CHAMP§13`, météo comprise (une validation par lancement) |
| `create_championship_draft` | valide, puis enregistre un **brouillon** ; rend son identifiant et les anomalies restantes |
| `update_championship_draft` | remplace un championnat encore en brouillon, qu'il vienne du connecteur ou de l'utilisateur |

**Le format du brouillon est celui du modèle** (`CHAMP§3`) : saison, manches,
sessions — chacune avec son jour et son heure facultatifs —, surcharges par
jour, engagés, écuries, règlement, plans météo. Les lancements ne s'écrivent
pas : Pit Box les déduit (`CHAMP§6`). Un brouillon à l'ancienne forme, en
lancements de sessions, est encore accepté et aplati en sessions et en jours.
Son schéma est servi par le connecteur, et un exemple vivant et testé le
montre : pas de second format à maintenir.

**Règles d'écriture :**

- **Une anomalie bloquante refuse la création.** L'IA reçoit la liste et
  corrige ; rien n'est enregistré. Avertissements et informations passent,
  rendus avec l'identifiant ; les consignes du connecteur obligent l'IA à
  répéter chaque avertissement à l'utilisateur.
- **Le brouillon dit d'où il vient.** Un champ `notes`, libre, porte ce que
  l'IA veut que l'utilisateur sache de la saison : d'où viennent le
  calendrier, le barème et le plateau, et les libertés prises. Il s'affiche
  dans l'onglet Réglages, sous la description, et se modifie comme elle ; vide,
  il ne s'affiche pas. Un championnat d'avant n'en a pas.
- **Toujours un brouillon.** L'état est forcé à `brouillon`, quel que soit ce
  que dit la proposition ; aucun outil n'active, ne lance ni ne supprime.
- **Le brouillon porte son origine** : « proposé par » et le nom du client.
  Il apparaît dans la liste des championnats, groupé avec les brouillons,
  avec cette marque, et une notification dans la pile (`§4.2bis`) annonce son
  arrivée avec « Ouvrir ».
- **Tout brouillon se modifie par l'IA**, qu'elle l'ait créé ou non, et même
  après une modification de l'utilisateur : c'est un jeu, rien n'y est
  critique. Le brouillon réécrit porte alors la marque du client. Un
  championnat commencé ne se modifie jamais par elle.
- **Le joueur est une ligne marquée, sans nom.** Pit Box y met le pilote de
  l'utilisateur ; l'IA ne le connaît pas et n'a pas à le connaître.
- **Les écuries et le règlement peuvent être neufs.** Une écurie proposée qui
  n'existe pas encore est créée avec le brouillon, un règlement neuf devient
  un règlement de l'utilisateur. Le rapport de création les compte. **Rien ne
  se crée en double** : une écurie qui porte le nom d'une écurie de la
  bibliothèque est celle-là, un règlement identique à un règlement de
  l'utilisateur est celui-là — une réécriture qui les nomme à nouveau ne
  remplit pas la bibliothèque. La même écurie deux fois dans une proposition
  est refusée. Un règlement livré ne se modifie pas (`CHAMP§9.1`).
  **Un règlement neuf porte tout ce qu'un règlement de l'écran porte** :
  barèmes et leur portée, bonus, étapes (`DISC§4.8`), résultats retenus par
  classement, catégorie en fond de grille, phase finale (`DISC§4.9`),
  réglages conseillés, règles arbitrées et leurs paramètres (`DISC§6`),
  départ lancé compris ; un conseil qui nomme un week-end ou une grille inconnus est
  refusé plutôt que lu comme un Grand Prix ordinaire. Ses prérequis, eux,
  n'existent pas encore (`DISC§2`).
- **La météo** : une météo simple, un plan de la bibliothèque (Pure compris)
  ou la météo réelle d'une date. Pit Box tire la graine de chaque manche
  (`CHAMP§13.1`) ; une manche que la proposition reprend d'un brouillon garde
  la sienne. Un plan absent de la bibliothèque est refusé, comme une météo
  réelle sans jour fini à lire (`AAAA-MM-JJ`, avant aujourd'hui) : le
  lancement les perdrait en silence. La météo réelle elle-même se lit après
  l'enregistrement, comme pour une manche saisie à la main (`CHAMP§5.5`),
  jamais pendant l'appel ; son absence ne refuse donc pas la création.
- **Un horaire que l'IA change est un horaire réglé à la main**, même quand
  elle a recopié la séance d'une lecture : il s'applique, que la saison étale
  son week-end ou non. Une séance recopiée telle quelle garde l'origine de son
  horaire (`CHAMP§6.3`).
- **Ce que l'IA n'envoie pas** : identifiants, graines, état, lecture de la
  météo réelle. Pit Box les tire ou les lit ; une proposition qui les
  inventerait n'a pas où les mettre.
- **Ce qui n'est pas choisi se dit.** Avant de proposer un championnat, l'IA
  est invitée par les consignes du connecteur à demander ce que la demande
  laisse ouvert : longueur des courses (distance réelle ou fraction), météo
  (réelle à la date ou choisie), livrées, niveau des IA, dégâts, consommation
  et usure. Elle ne pose pas la question quand l'utilisateur a déjà répondu
  ou lui a laissé le choix. **Une session isolée, une grille ou un plan
  météo se proposent directement**, l'IA choisissant elle-même type,
  longueur, force des IA, plateau, météo et heure : elle ne questionne que
  si la demande est vraiment ambiguë. Les consignes lui donnent aussi la
  règle d'une course raccourcie d'un facteur k : `time_multiplier` k et
  l'usure qui suit le temps. Pit Box ne lit rien sur le web : règlement,
  calendrier et plateau d'époque viennent de l'IA. Quoi qu'elle fasse,
  **chaque outil d'écriture** rend dans `defaulted` ce que la proposition
  laisse aux défauts de Pit Box, et l'IA doit le signaler à l'utilisateur :
  un défaut ne passe jamais pour un choix.
  - un **championnat** : une condition réglée nulle part (saison, manche,
    jour, ni durée propre d'une séance), le niveau des IA, le règlement
    par défaut, un adversaire sans livrée ;
  - une **session** : la livrée du joueur, l'heure et la météo ; pour une
    course, sa longueur, les essais et la qualification (aucune quand ils
    manquent) et la position de départ ; pour une course ou une journée
    piste, la force et les livrées du plateau ;
  - une **grille** : sa force et les livrées de ses adversaires ;
  - un **plan météo** : ce que font ses créneaux une fois le dernier passé,
    ou la durée tirée par une recette.

  La force des IA compte comme choisie quand chaque adversaire a la sienne,
  et les adversaires d'une grille enregistrée sont un choix de
  l'utilisateur. La température ne se signale jamais : elle suit la météo.
- **Une erreur propose une solution.** Un identifiant que la bibliothèque
  n'a pas — voiture, circuit, layout, livrée, ou un mod pour
  `explain_classification` — revient avec les trois identifiants les plus
  proches (`closest`), comparés sur l'identifiant et sur le nom affiché ;
  rien quand aucun n'est assez proche, plutôt que du bruit. Une anomalie de
  championnat dit aussi de quoi elle parle dans l'ordre où l'IA l'a envoyée :
  la manche et l'engagé comptés à partir de 1 (les identifiants sont ceux de
  Pit Box), la voiture d'une livrée absente, le circuit d'un layout absent.
- **Un championnat se résume.** Les trois outils de championnat rendent un
  `summary`, que les consignes font répéter à l'utilisateur en une phrase :
  le nombre de manches, le temps de jeu (toutes les séances, la course
  estimée par le temps au tour ; un plancher quand une course n'a pas de
  temps au tour connu), les manches qui roulent de nuit (une séance avant
  le lever ou après le coucher du soleil, le temps accéléré compris, sur un
  circuit dont la position est connue), celles sous la pluie, et celles
  dont la météo ne se connaît qu'après coup (météo réelle, recette tirée au
  lancement). Pit Box rend des chiffres, pas une phrase (§1). **Pas
  d'arrêts au stand** : le réservoir se lit, la consommation au tour non, et
  rien n'est estimé à la place.
- **Deux modèles de demande** (des *prompts* MCP), que l'utilisateur choisit
  dans son application d'IA : « Create a historical championship » (série et
  saison en option) et « Quick race » (une envie en option). Le premier porte
  les questions qui changent une saison, le second demande de proposer sans
  questionnaire et d'enregistrer une session : la conduite attendue voyage
  dans la demande elle-même, sans dépendre de la lecture des consignes. Leurs
  titres sont en anglais, comme ceux des outils.
- **Des bornes** : au plus 50 manches et 100 engagés par brouillon, et
  dix écritures par minute, tous clients confondus. Une IA qui boucle ne
  remplit pas la base ; une personne qui demande des brouillons ne le voit
  jamais.

## 6. Ce qui part chez l'éditeur de l'IA

Tout ce que l'IA lit part chez son éditeur (OpenAI, Google, Anthropic) : c'est
le prix du service, et l'écran Connecteur IA le dit avant l'allumage.

**Part** : le catalogue de ce qui est installé (identifiants, noms, marques,
années, tags, fiche technique, noms et pilotes des livrées), les écuries, les
règlements, les plans météo, les grilles et sessions enregistrées, les
championnats ; et, depuis le lot 5, **ce qui explique le rangement** : les
valeurs brutes que les fichiers des mods déclarent (marque, pays, classe,
tags), les alias de marque et de pays, les familles et leurs tags, les règles
de classement avec leur compteur d'effet, et les décisions de l'utilisateur
sur le classement (une classe forcée, une marque corrigée à la main, ce
qu'il a choisi d'ignorer).

**Ne part jamais** : un chemin de la machine, le nom du joueur, son
identifiant Steam, les notes de l'utilisateur sur un mod, l'historique des
sessions et les résultats, les réglages — sauf la langue affichée (lot 7).

**Les descriptions des mods** (`ui_*.json`) ne partent que pour être
traduites, à la demande de l'utilisateur, par le seul outil fait pour ça
(lot 7, §9) ; aucune autre lecture ne les rend.

## 7. Sécurité

- **Le dépôt est public, et le connecteur n'a aucun secret** : pas de jeton,
  pas de clé, pas de compte. Le seul contrôle d'accès est celui de Windows sur
  le canal local, ouvert à l'utilisateur courant et à personne d'autre.
- **Ce que l'IA ne peut pas faire, par construction** : écrire hors des
  brouillons du §5, lancer le jeu ou CM, activer, importer ou supprimer un
  mod, toucher un fichier du jeu ou de la bibliothèque, modifier un réglage,
  lire hors du catalogue du §6, faire faire une requête réseau à Pit Box au
  lot 1. Il n'y a pas d'outil pour ça, et la limite tient au serveur, pas à
  la bonne volonté du modèle ni aux confirmations du client.
- **Les données de la bibliothèque sont écrites par des inconnus.** Un nom de
  mod ou une livrée peut contenir une instruction déguisée, que le modèle
  lirait. D'où trois règles : les champs envoyés sont courts et tronqués, les
  textes libres des auteurs ne partent que pour être traduits (§6) — décidé
  avec l'utilisateur le 2026-12-28 : il a choisi d'installer ces mods, et un
  assistant qui lit une page web s'expose bien davantage —, et surtout aucun outil n'a d'effet
  qu'on ne puisse pas défaire d'un clic — le pire qu'une injection obtienne
  est un brouillon de trop, et, au lot 5, **une mauvaise ligne dans un lot en
  attente** (§9, 5.2) : rien ne change tant que l'utilisateur ne l'a pas
  acceptée, ligne par ligne ou d'un coup.
- **Les annotations MCP sont posées** : lecture seule pour le §4 (les quatre
  lectures du lot 5 comprises) et pour `validate_championship`, écriture non destructive pour la création et la
  réécriture, monde fermé partout (aucune requête ne sort), pour que le client
  demande confirmation où il le fait. Elles ne servent pas de sécurité : c'est le serveur qui refuse.
- **Le connecteur éteint, le canal n'existe pas.**

## 8. Lot 2 : proposer des téléchargements

Quand la demande réclame un contenu absent — « la saison 1967 de Formule 1 »
sans les voitures —, l'IA peut le proposer au lieu d'abandonner.

- **Un brouillon peut référencer du contenu absent**, à condition que chaque
  absence soit accompagnée d'une **source proposée** : type (voiture ou
  circuit), identifiant une fois installé, nom, et une adresse. Les anomalies
  `CarMissing`, `TrackMissing` et `LayoutMissing` couvertes par une source
  ne bloquent plus la création ; les autres, si. Elles restent dans la liste
  des anomalies : le brouillon ne se lance pas tant que le contenu manque.
  Une source pour un circuit couvre aussi un layout absent de ce circuit.
- **Une source inutilisable refuse la proposition** : une adresse qui n'est
  pas `http(s)`, ou que la liste de liens refuserait (machine, réseau local,
  identifiant dans l'adresse). Au plus cent sources par brouillon.
- **Les sources sont gardées avec le brouillon**, avec le nom de l'assistant
  qui les a écrites, et remplacées quand il le réécrit.
- **Les adresses passent par la liste de liens** (§4.8), sans aucune règle
  nouvelle : mêmes états (refusée, page, à télécharger, déjà importée), même
  refus de tout ce qui vise la machine ou son réseau, **rien ne part sans un
  clic**, et tout ce qui arrive passe par l'import ordinaire. Sur l'écran
  du championnat, chaque source s'affiche sous le contenu manquant qu'elle
  couvre, avec d'où elle vient (« proposé par Claude », « registre de Content
  Manager ») ; « Récupérer avec la liste de liens » les y charge toutes et
  ouvre Fichiers › Import. Une source dont le contenu est arrivé disparaît.
- **Le registre CUP d'abord.** Quand un identifiant proposé est connu du
  registre des mises à jour (§4.7), sa ligne passe avant celle de
  l'assistant — plus sûre qu'une adresse écrite par un modèle — sauf quand
  l'auteur l'a réservée (`limited`). Le registre n'a pas de copie gardée :
  c'est une requête, la même que la vérification des mises à jour (une liste
  pour tout le monde, rien de la bibliothèque n'est envoyé), et seulement
  quand cette vérification est autorisée dans les réglages.
- **L'IA ne télécharge rien et ne fait rien télécharger.** Elle propose ; le
  téléchargement est un geste de l'utilisateur dans Pit Box, comme pour une
  liste de liens reçue d'un ami.
- **Une adresse inventée** finit en page ou en erreur, jamais en import : la
  règle des premiers octets du §4.7 s'applique.

## 9. Les lots

| Lot | Contenu |
| --- | --- |
| **1** | le pont local, Réglages › Connecteur IA, le `.mcpb` de Claude Desktop, la configuration affichée pour ChatGPT de bureau et les clients locaux, la lecture (§4), la validation et les brouillons (§5) |
| **2** | les sources proposées et leur passage par la liste de liens (§8) |
| **3** | les sessions et les grilles enregistrées |
| **4** | les plans météo nommés, durées inégales et recettes comprises |
| **5** | le classement : le lire (5.1, construit), proposer des corrections en lot (5.2), proposer des règles et des familles (5.3) |
| **6** | les règlements des disciplines (`DISC§8`) |

**Lot 3 : sessions et grilles.** L'IA crée une session enregistrée ou une
grille enregistrée (`SESSION§`) avec les mêmes règles que le brouillon :
validée contre la bibliothèque, refusée sur une anomalie bloquante, créée
**à côté** de ce qui existe, jamais par-dessus, marquée « proposée par », et
modifiable par l'IA seulement tant que l'utilisateur n'y a pas touché. **Une
grille sert aussi aux championnats** : un brouillon peut prendre ses engagés
dans une grille enregistrée, existante ou créée dans la même conversation,
pour qu'une grille construite une fois serve à la saison comme à une session
seule.

Les grilles, telles que construites :

- **Créer une grille** (`create_saved_grid`) : un nom, des adversaires (voiture,
  livrée, pilote, nationalité, force, agressivité, lest, bride) et la
  fourchette de force du plateau. Un nom déjà pris reçoit un numéro, comme à
  l'import des grilles de Content Manager. Une voiture absente ou en vitrine
  refuse la grille ; une livrée absente est retirée avec un avertissement, et
  le jeu en choisit une. Au plus cent adversaires.
- **Réécrire une grille** (`update_saved_grid`) : seulement une grille du
  connecteur que l'utilisateur n'a pas enregistrée à nouveau. L'enregistrer
  depuis l'écran de session la refait sans la marque : elle est à lui.
- **Un brouillon de championnat** prend les adversaires d'une grille par son
  nom (`grid`), en plus des engagés qu'il nomme lui-même.
- La grille porte « Proposée par » dans la liste des grilles de l'écran de
  session, et son arrivée se signale dans la pile de notifications.

Les sessions, telles que construites :

- **Créer une session** (`create_saved_session`) : un nom, la voiture du
  joueur (et sa livrée), le circuit et son layout, le type (essais, hotlap,
  course, journée piste), et ce que l'écran de session règle d'habitude :
  plateau (adversaires, ou une grille enregistrée par son nom), force et
  agressivité, tours, heure de départ, météo simple, température, essais et
  qualification avant la course, position de départ. Ce qui n'est pas donné
  prend les défauts de l'écran. Elle est enregistrée comme les autres, en
  preset de Content Manager dans le dossier de Pit Box (`SESSION§3.6`) ;
  un nom pris reçoit un numéro.
- **Refusée** quand elle ne peut pas rouler : voiture, circuit ou layout
  absents ou en vitrine, météo inconnue, adversaires dans des essais ou un
  hotlap (seules la course et la journée piste ont un plateau). Un plateau
  sur un layout sans tracé IA passe, avec l'avertissement `NoAiLine` du
  `CHAMP§13`, que l'IA répète.
- **Réécrire une session** (`update_saved_session`) : seulement une session
  du connecteur que l'utilisateur n'a pas enregistrée à nouveau depuis
  l'écran, qui la réécrit sans la marque.
- La session porte « Proposée par » dans la liste des sessions enregistrées,
  et son arrivée se signale dans la pile de notifications.

**Lot 4 : plans météo.** Au lot 1, l'IA choisit déjà un plan de la
bibliothèque, généré compris, ou la météo réelle d'une date. Elle peut
désormais en créer un, avec les mêmes règles que les grilles et les sessions :

- **Créer un plan** (`create_weather_plan`) : un nom, une description
  facultative, et soit des **créneaux** (condition et durée, de 1 à 1440
  minutes chacun, au plus 200), soit une **recette** tirée à chaque lancement
  (intention et variabilité, `METEO§5`). Un nom déjà pris reçoit un numéro.
  Le plan est rangé avec ceux de l'utilisateur (`METEO§4`) et sert ensuite à
  une session comme à une manche, par son identifiant.
- **Jugé contre cette installation**, par la validation du lancement
  (`METEO§10`) : une anomalie bloquante le refuse, rien n'est écrit ; les
  autres reviennent avec lui. **Les durées inégales sont acceptées** comme le
  modèle les accepte (`METEO§6`) : refusées seulement quand rien d'installé ne
  les joue — ni `base-schedule` une fois coupées par leur PGCD, ni Pure par le
  plan de session (`METEO§4.2`, `METEO§11`). La réponse dit ce qui le jouera
  (`base_schedule` ou `pure`).
- **Ce qui ne sert qu'à juger** : l'IA peut nommer le circuit visé (sa pluie
  est alors vérifiée) et la durée de la course (un plan plus court est
  signalé). Ni l'un ni l'autre n'est gardé : un plan n'appartient à aucun
  circuit.
- **Réécrire un plan** (`update_weather_plan`) : seulement un plan du
  connecteur que l'utilisateur n'a pas enregistré depuis. Tout enregistrement
  hors du connecteur — l'éditeur de plans, l'import d'un championnat — retire
  la marque : le plan est à lui.
- Le plan porte « Proposé par » sous le sélecteur de plan quand il est choisi,
  `list_weather` dit lesquels le connecteur a proposés, et son arrivée se
  signale dans la pile de notifications.

**Lot 5 : le classement.** L'IA lit comment la bibliothèque est rangée, puis
propose de mieux la ranger. Trois sous-lots, dans cet ordre : lire (5.1),
proposer des corrections en lot (5.2), proposer des règles et des familles
(5.3). Les trois sont construits.

**Le constat qui l'a ouvert.** Le §4 disait que `library_overview` rend les
familles ; il rendait les tags `#` bruts des voitures. Une IA qui ne voit pas
les familles ne peut ni dire qu'un tag n'en a pas, ni proposer de l'y
rattacher.

**5.1 — Lire le classement.** Quatre lectures nouvelles et une corrigée, au
régime du §4 : paginées, courtes, tronquées (§7), en lecture seule. Aucune
n'écrit, aucune ne modifie la bibliothèque.

- **`library_overview`** rend désormais les **familles de voitures** (leur
  identifiant, leur nom et leur nombre de voitures) à côté des catégories de
  circuit et des tags. Une voiture compte dans chacune de ses familles
  (`TAXO§7.3`) ; une voiture sans famille ne compte nulle part, et
  `list_unresolved` la liste.
- **`get_taxonomy(kind)`**, `kind` valant `brand`, `country`, `family` ou
  `track_category` : le nom canonique de chaque entrée, ses alias (chacun avec
  son origine), le nombre de mods qui la portent, et son **origine** —
  `catalog` quand l'entrée est celle que Pit Box livre, `user` quand
  l'utilisateur l'a créée, et `edited` quand il a modifié une entrée livrée
  (alias ajouté, nom changé, tag déplacé). Une famille dit aussi son icône et
  ses tags ; un pays, les tags qui le donnent. La réponse porte en plus **ce
  que l'utilisateur a choisi d'ignorer** pour ce type (fusions de marque, pays
  laissés tels quels) : l'ignorer est définitif (`TAXO§7.2`), l'IA ne le
  repropose pas.
- **`list_unresolved`** : ce que le classement n'a pas su ranger, en quatre
  groupes — les **pays inconnus de la table du jeu** (sans ceux que
  l'utilisateur a choisi de laisser, et seulement quand la table du jeu est
  chargée : sans elle, Pit Box ne peut pas dire qu'un pays est inconnu, et la
  réponse le dit), les **tags rattachés à aucune famille**, avec le nombre de
  voitures qui les portent, les **voitures qu'aucune famille n'atteint**, en trois listes comme à l'écran (`TAXO§6.1`) — classe route (« Autres · route »), classe course (« Autres · course »), sans classe (« Non classé ») —,
  et les **marques à une seule voiture** (souvent une variante
  d'orthographe). Les familles sont celles que Pit Box livre (dont les onze
  ajoutées après Street et Race : muscle, supercar, touring, offroad, kart,
  GT, hatchback, cup, stock car, tuner, divers) et **Classic se déduit de
  l'année** (`TAXO§7.3`), pas d'un tag : un tag « vintage » ne rattache plus à
  rien tout seul.
- **`explain_classification(id)`** : pour une voiture ou un circuit, la **trace**
  de la cascade (`REGLES§3`) de chaque valeur rangée — marque, type (route ou
  course), classe du catalogue (identifiant et nom anglais) ou catégorie de
  circuit, pays, année, tags — d'où elle vient : `raw` (le fichier du mod),
  `catalog` ou `user` (une règle, avec son identifiant), `manual` (une
  décision de l'utilisateur sur ce mod, avec ce que les règles auraient
  donné). Un mod dont les fichiers ne se lisent pas (contenu de base,
  bibliothèque déplacée) n'a que ses valeurs rangées, sans les valeurs brutes :
  la réponse le dit. Un pays ou une fiche technique saisis à la main ne sont
  pas tracés.
- **`list_rules`** : les règles de classement dans l'ordre où elles
  s'appliquent — identifiant, section, origine (`catalog`, `fork` ou `own`),
  allumée ou non, ce qu'elle reconnaît et ce qu'elle produit — avec le
  **compteur d'effet** (`REGLES§8.3`) : combien de mods elle touche, et parmi
  eux combien une décision de l'utilisateur masque. Filtrable par section.

**5.2 — Proposer des corrections.** `propose_classification` ne
corrige rien : il crée un **lot en attente**.

- **Une correction d'année change peut-être de famille.** Une voiture de 1989
  corrigée en 1995 sort de Classic ; l'inverse y entre. La proposition
  l'annonce dans sa ligne (« quitte la famille Classic ») et l'effet mesuré du lot la
  compte, puisque la voiture est reclassée.

- **Un lot, jamais une écriture directe.** Il est marqué « proposé par »
  suivi du nom du client, et s'affiche dans le bandeau des fusions proposées
  de Classement (`TAXO§7.2`) avec son **effet mesuré** (« 23 corrections · 41
  voitures reclassées ») et son détail par type de ligne. L'utilisateur accepte
  ou ignore **ligne par ligne**, ou fait « Tout appliquer » ou « Tout ignorer ». Les lignes
  appliquées deviennent des décisions de l'utilisateur dans sa surcouche
  (`REGLES§2`), avec leur provenance, et **le lot s'annule d'un clic**. Une
  notification dans la pile (`§4.2bis`) annonce son arrivée.
- **Les types de ligne** : `brand_alias` ; `country_alias` ; `family_tag`, le
  rattachement d'un tag à une famille ; `mod_fix`, une correction sur un mod
  précis (marque, pays, année, classe forcée, catégories de circuit ajoutées
  ou retirées). Le rangement d'un pays sous « Fictif » — `TAXO§7.5` refuse de
  le présélectionner, et une proposition que l'utilisateur valide est
  exactement ce qu'il faut — est un `country_alias` dont la cible est
  « Fictional » : la même décision, le même retour en arrière.
- **Ce que l'IA reçoit** : le lot s'enregistre ligne par ligne. Une ligne
  refusée revient avec son code (`UnknownBrand`, `UnknownCountry`,
  `UnknownFamily`, `UnknownClass`, `NotACar`, `UnknownTag`, `TagOwned`, `UnknownId`, `SameValue`,
  `AlreadyDone`, `Ignored`, `Duplicate`, `CountryTableNotLoaded`…) et ses
  voisines sont gardées ; seul un lot de plus de 200 lignes est refusé en bloc.
  Sans aucune ligne valable, rien n'est enregistré.
- **Ignorer se retient**, comme dans l'onglet Marques : une ligne de marque
  ou de pays ignorée entre dans les listes d'ignorés du classement, et toute
  ligne ignorée — de n'importe quel type — est refusée (`Ignored`) si l'IA la
  repropose.
- **Validation — les leçons des relevés, écrites comme règles** :
  - **aucune ligne n'ajoute un tag de famille par effet de bord** : un tag
    rattaché à une famille ne rattache pas aussi les voitures qui le portent
    pour une autre raison (leçons `gra`, `rally gr4`, `lmgt`) — la ligne dit
    les voitures qu'elle fait entrer, et une famille que le rattachement
    gonfle de voitures sans rapport est refusée ;
  - **la marque d'un préparateur** (un ABflug sur une base Kunos) se corrige
    **sur le mod**, jamais par une règle de marque, qui l'imposerait à toutes
    les voitures dont le nom contient le mot ;
  - des vocabulaires fermés (la cible d'une ligne doit
  exister : une famille, un pays de la table, une marque de la bibliothèque) ;
  un identifiant inconnu refuse la ligne ; une proposition que l'utilisateur
  avait ignorée est refusée, et la réponse le dit ; pas de doublon avec une
  ligne d'un lot en attente. Au plus 200 lignes par lot, et le plafond de dix
  écritures par minute du §5, partagé avec tous les autres outils d'écriture.
- **`update_classification_proposal`** réécrit un lot que le connecteur a créé
  et que l'utilisateur n'a pas touché (accepter ou ignorer une ligne le
  touche).
- **Pourquoi proposer plutôt qu'appliquer puis rendre compte**, comme le font
  les mises à jour du catalogue (`REGLES§6.2`) : le catalogue est écrit et testé
  par l'auteur de l'application, alors que l'IA lit des noms écrits par des
  inconnus (§7) ; et un « oui » dit dans la conversation n'est pas visible du
  serveur. L'utilisateur, lui, a sous les yeux la conversation **et** l'effet
  mesuré de chaque ligne.

**5.3 — Règles et familles.**

- **`preview_rule`** : simule une règle sans rien écrire et rend son compteur
  d'effet, comme `validate_championship` juge un brouillon sans l'enregistrer.
  Une règle de nom y précise `whole_word` (le mot entier, pas la chaîne) et la
  simulation le respecte : c'est ce qui sépare « gra » de « grand ».
- **Proposer une règle de l'utilisateur, ou une famille nouvelle** — avec ses
  tags et une icône du jeu embarqué (`TAXO§3.2`) — dans le même lot en attente
  que les corrections : deux types de ligne de plus, `name_rule` (règle de nom
  seulement : ni règle de marque, ni de classe) et `new_family` (un
  identifiant libre, un nom, une icône du jeu embarqué, des tags qu'aucune
  famille ne possède). Une règle de nom de quatre lettres ou moins doit être
  en mot entier ; ses tags sont ceux que les règles produisent déjà ; son effet
  nomme les familles où ses voitures entrent ou dont elles sortent.
- **Une règle acceptée finit dans le catalogue.** `rules:promote` livre la
  surcouche entière de l'auteur : une règle proposée par une IA et acceptée
  sur son poste part avec la prochaine promotion si le `rules:diff` n'est pas
  lu. L'écran du lot le dit à l'acceptation d'une règle (pas d'une
  correction de mod).

**Exclu du lot 5, et le restera :**

- **Les logos** : choisir une image est un jugement visuel, qui revient à
  l'utilisateur.
- **Toute valeur numérique de la fiche technique** (puissance, masse…) : la
  règle déjà posée tient — Pit Box ne reçoit pas de données de simulation
  inventées par une IA.
- **Affirmer l'identité réelle d'une voiture sous licence fictive** : une
  voiture dont le nom est d'emprunt reste ce que ses fichiers disent ; une IA
  qui croit reconnaître la voiture réelle le propose (une ligne d'un lot),
  jamais comme un fait.

**Lot 6 : les règlements.** Pour que l'IA s'appuie sur les règlements
livrés plutôt que sur sa mémoire. Sans eux, elle fabrique un barème à la
main : le championnat « F1 1991 » créé par le connecteur portait un règlement
« F1 1991 (10-6-4-3-2-1) », sans résultat écarté, pénalités du jeu allumées —
juste pour 1991 par chance, faux pour 1988 (11 meilleurs résultats sur 16).

- `list_rulesets` rend tout ce qu'un règlement porte (§4), fiche comprise.
- **Le brouillon** nomme un règlement et dit s'il en applique les réglages
  conseillés (`DISC§3`) ; il peut nommer sa discipline, ce qui permet à la
  validation de reconnaître la saison qui lui correspond.
- **La validation** rend les réglages qui s'écartent du conseillé, les
  prérequis manquants, et un règlement fait à la main là où un règlement
  livré correspond à la discipline et à l'année de la première manche
  (`CHAMP§13`). Ce n'est qu'une information : le brouillon est créé.
- **Les consignes**, pour un championnat historique : choisir le règlement
  livré de la discipline et de l'année, ou dire qu'aucun ne correspond ;
  proposer une fraction de la longueur de référence, temps accéléré et usure
  suivant ; appliquer les réglages conseillés et dire ceux qu'elle change, et
  pourquoi ; signaler les prérequis manquants ; s'appuyer sur la fiche pour
  répondre aux questions sur le règlement.

**Lot 7 : traduire les descriptions des mods.** L'utilisateur demande à son
assistant de traduire les descriptions ; elles arrivent sur les fiches
(§5bis.3) sans validation, puisqu'elles ne remplacent rien.

- **La langue cible se confirme.** L'IA lit d'abord la langue de Pit Box
  (`get_display_language`), la dit à l'utilisateur et attend son accord. Elle
  reçoit une vraie langue, jamais « système » : **celle que la fenêtre
  affiche**, avec le fait qu'elle suit Windows ou qu'elle a été choisie. Une
  langue de Windows que Pit Box ne parle pas donne l'anglais, comme à l'écran.
  Que l'IA pose vraiment la question dépend d'elle : le serveur exige
  seulement une langue explicite. **N'importe laquelle** : celles de
  l'interface, ou une autre, qui se choisit alors sous la description d'un mod
  (§5bis.3). Une variante régionale est rangée avec sa langue (`pt-BR` → `pt`).
- **Les descriptions viennent par lots**
  (`list_descriptions_to_translate`), entières, avec le nombre qui reste. Ce
  qui est enregistré quitte la liste : une traduction interrompue reprend où
  elle en était. N'y figurent ni un mod sans description, ni un mod que
  l'utilisateur a décrit lui-même.
- **On peut ne traduire que certains mods** (une marque, une classe, une
  voiture) : l'IA cherche leurs identifiants et les passe dans `ids`, 200 au
  plus. La liste et le nombre qui reste ne portent alors que sur eux, et les
  mêmes `ids` donnent la suite après chaque enregistrement. Un identifiant
  demandé qui n'est pas listé revient dans `not_listed` avec sa raison :
  `UnknownId` (avec les plus proches), `NoDescription`, `AlreadyTranslated`,
  `AlreadyInLanguage`, `UserDescription` ou `DescribedByPitBox` (un circuit
  Kunos, que Pit Box décrit lui-même dans cette langue). Une liste vide est refusée
  (`EmptyIds`), une liste trop longue aussi (`TooManyIds`) : ni l'une ni
  l'autre ne vaut « toute la bibliothèque ».
- **Une traduction déjà faite reste**, d'où qu'elle vienne : elle n'est ni
  listée, ni remplacée par un enregistrement (`AlreadyTranslated` s'il
  n'apporte rien d'autre). **Sur demande explicite de l'utilisateur**, l'IA la
  refait : `redo` la liste, pour des mods nommés seulement (`RedoNeedsIds`), et
  `replace` l'écrase. Cela vaut aussi pour le texte de Pit Box d'un circuit
  Kunos, sauf l'anglais, dont les autres sont traduits.
- **L'IA dit la langue d'origine** de chaque texte
  (`save_description_translations`). Un texte déjà dans la langue cible, ou
  sans rien à traduire, est noté comme tel et n'est plus proposé. Un texte qui
  n'est pas en anglais reçoit aussi une version anglaise, qui sert de repli
  aux autres langues.
- **Une traduction ne s'enregistre que sur le texte lu** : un mod mis à jour
  entre la lecture et l'enregistrement refuse la ligne, et revient dans la
  liste.
- **Une ligne refusée revient avec son code**, ses voisines sont gardées ; au
  plus 50 mods par appel, et le plafond d'écritures du §5.
- **Aucune traduction ne porte le nom de l'assistant.** Une seule notification
  compte celles qui arrivent. Réglages › Connecteur IA dit combien de mods sont
  traduits et les supprime toutes, après confirmation : les textes des mods et
  ceux de l'utilisateur restent.

## 10. Décisions arrêtées

Trois choix tranchés avec l'utilisateur le 2026-11-28, avant toute ligne de
code.

- **Pas de distant** (ChatGPT web, appli Gemini) : **la mise en place doit
  rester simple**, donc seulement les clients locaux. L'atteindre demanderait
  une adresse publique (un tunnel), Pit Box en serveur d'autorisation OAuth,
  et qu'une requête venue d'Internet atteigne le PC. ChatGPT est couvert par son
  appli de bureau ; l'appli Gemini resterait fermée hors des États-Unis même
  avec tout ça, et Gemini passe donc par Gemini CLI. À rouvrir si Gemini ouvre
  ses connecteurs ailleurs, ou si un tunnel d'éditeur devient accessible aux
  particuliers.
- **Les téléchargements du lot 2 viennent du registre CUP et des adresses de
  l'IA**, par la liste de liens (§8) ; aucun catalogue de site n'est
  interrogé. Une adresse écrite par l'IA est montrée comme telle, pour qu'on
  sache d'où elle vient. Overtake attend son accord
  (`overtake-updates-research.md`).
- **Pit Box fermé, le pont l'ouvre** (§3). Refuser obligerait à quitter la
  conversation pour ouvrir l'app, et la notification d'un brouillon n'a de
  sens que fenêtre ouverte.
