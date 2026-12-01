# Connecteur IA (MCP)

L'utilisateur demande un championnat à son assistant d'IA — « une saison GT3
de huit manches sur des circuits européens, avec les écuries de 2024 » — et
l'assistant le construit dans Pit Box, avec ce qui y est installé. Étiquette
des renvois : `MCP§`.

Ce document décrit ce que Pit Box expose à une IA et ce qu'il en accepte. Le
modèle d'un championnat est au `CHAMP§`, dont ce document est le premier
consommateur extérieur ; la météo au `METEO§` ; les téléchargements au §4.7 et
au §4.8. Les mesures et les pistes écartées sont dans `mcp-research.md`.

**Spécifié, pas construit.** Rien n'est implémenté.

## 1. Le principe

- **L'IA propose, l'utilisateur décide.** Tout ce que l'IA écrit est
  **nouveau** et marqué comme venant d'elle : un **brouillon** de championnat
  (`CHAMP§3`) au lot 1, une session, une grille ou un plan météo enregistrés
  aux lots suivants (§9). Elle ne remplace jamais ce qui existe. L'activer, le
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
- **Le connecteur suit les championnats** : tant que `FEATURE_CHAMPIONSHIPS`
  les cache dans les builds livrés, le connecteur l'est aussi.

## 4. Ce que l'IA peut lire

Des **requêtes à facettes**, paginées et compactes, plutôt qu'un inventaire
d'un bloc : une bibliothèque de mille voitures ne tient pas dans le contexte
d'un modèle, et l'IA n'a besoin que de ce qui répond à la demande.

| Outil | Rend |
| --- | --- |
| `library_overview` | le nombre de voitures et de circuits, et les valeurs de chaque facette : marques, familles, pays, décennies, tags |
| `search_cars` | les voitures d'après marque, famille, catégorie, pays, années, tags, puissance, masse, texte libre |
| `get_car` | une voiture : fiche technique (`FICHE§`), classe, et ses livrées (nom, numéro, pilote, pays) |
| `search_tracks` | les circuits d'après pays, longueur, places au départ, tags, texte libre |
| `get_track` | un circuit : ses layouts, avec longueur, places au départ et position connue ou non (météo réelle, `CHAMP§5.5`) |
| `list_teams` | les écuries de la bibliothèque (`CHAMP§4`) |
| `list_rulesets` | les règlements livrés et ceux de l'utilisateur (`CHAMP§9.1`) |
| `list_weekend_formats` | les modèles de week-end (`CHAMP§6.1`) |
| `list_weather` | les plans météo nommés, les intentions de plan généré, la météo réelle (`METEO§`) |
| `list_saved_grids` | les grilles enregistrées, avec leurs voitures (`SESSION§`) |
| `list_saved_sessions` | les sessions enregistrées, avec leur circuit et leur format |
| `list_championships` | les championnats existants : nom, état, nombre de manches |
| `get_championship` | un championnat, au format du brouillon (pour « le même que X, mais… ») |

Les identifiants rendus sont ceux de la bibliothèque (`ks_nordschleife`,
`rss_gtm_lanzo_v8`) : ce sont eux que le brouillon référence.

**Ce qui est lu est ce que l'utilisateur verrait.** Une voiture désactivée,
en vitrine (`ESPACE§`) ou masquée par un filtre de l'utilisateur figure avec
son état ; une proposition qui engage une voiture ou un circuit en vitrine est
refusée, puisqu'ils ne peuvent pas rouler.

## 5. Ce que l'IA peut écrire

Trois outils, et seulement trois :

| Outil | Effet |
| --- | --- |
| `validate_championship` | juge un brouillon sans rien écrire ; rend les anomalies du `CHAMP§13`, météo comprise (une validation par lancement) |
| `create_championship_draft` | valide, puis enregistre un **brouillon** ; rend son identifiant et les anomalies restantes |
| `update_championship_draft` | remplace un brouillon que le connecteur a créé et que l'utilisateur n'a pas touché depuis |

**Le format du brouillon est celui du modèle** (`CHAMP§3`) : saison, manches,
lancements, sessions, engagés, écuries, règlement, plans météo. Son schéma est
servi par le connecteur, et un exemple vivant et testé le montre : pas de
second format à maintenir.

**Règles d'écriture :**

- **Une anomalie bloquante refuse la création.** L'IA reçoit la liste et
  corrige ; rien n'est enregistré. Avertissements et informations passent,
  rendus avec l'identifiant pour que l'IA les mentionne.
- **Toujours un brouillon.** L'état est forcé à `brouillon`, quel que soit ce
  que dit la proposition ; aucun outil n'active, ne lance ni ne supprime.
- **Le brouillon porte son origine** : « proposé par » et le nom du client.
  Il apparaît dans la liste des championnats, groupé avec les brouillons,
  avec cette marque, et une notification dans la pile (`§4.2bis`) annonce son
  arrivée avec « Ouvrir ».
- **Un brouillon touché par l'utilisateur n'appartient plus à l'IA.** Dès que
  l'utilisateur le modifie dans Pit Box, `update_championship_draft` est
  refusé : l'IA en crée un autre. Ce que Pit Box écrit de lui-même dans la
  saison, la météo réelle lue après l'enregistrement, ne compte pas comme
  une modification. Un championnat qui ne vient pas du
  connecteur ne se modifie jamais par lui.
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
- **La météo** : une météo simple, un plan de la bibliothèque (Pure compris)
  ou la météo réelle d'une date. Pit Box tire la graine de chaque manche
  (`CHAMP§13.1`) ; une manche que la proposition reprend d'un brouillon garde
  la sienne. Un plan absent de la bibliothèque est refusé, comme une météo
  réelle sans jour fini à lire (`AAAA-MM-JJ`, avant aujourd'hui) : le
  lancement les perdrait en silence. La météo réelle elle-même se lit après
  l'enregistrement, comme pour une manche saisie à la main (`CHAMP§5.5`),
  jamais pendant l'appel ; son absence ne refuse donc pas la création.
- **Ce que l'IA n'envoie pas** : identifiants, graines, état, lecture de la
  météo réelle. Pit Box les tire ou les lit ; une proposition qui les
  inventerait n'a pas où les mettre.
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
championnats.

**Ne part jamais** : un chemin de la machine, le nom du joueur, son
identifiant Steam, les notes de l'utilisateur sur un mod, l'historique des
sessions et les résultats, les réglages. Les descriptions longues des mods
(`ui_*.json`) non plus : elles sont écrites par des tiers (§7).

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
  textes libres des auteurs ne partent pas, et surtout aucun outil n'a d'effet
  qu'on ne puisse pas défaire d'un clic — le pire qu'une injection obtienne
  est un brouillon de trop.
- **Les annotations MCP sont posées** : lecture seule pour le §4 et pour
  `validate_championship`, écriture non destructive pour la création et la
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
  hotlap (seules la course et la journée piste ont un plateau).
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
