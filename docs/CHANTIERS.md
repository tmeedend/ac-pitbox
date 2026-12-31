# Chantiers en cours

**C'est ici que vit le travail non terminé.** Chaque entrée porte trois choses :
ce qui est fait, **ce qui reste**, et les pièges déjà payés une fois. Une case
`- [ ]` non cochée = un chantier ouvert. L'index ci-dessous en donne une ligne
par chantier, pour savoir lequel existe sans lire tout ce fichier ; `CLAUDE.md`
y renvoie.

Le mot « journal » n'en dit que le tiers : on n'y écrit pas que ce qu'on a
appris, on y écrit aussi ce qu'il reste à faire. C'est le document qu'on ouvre
pour reprendre un chantier à froid.

Deux règles, et la seconde est la raison d'être du fichier :

1. **Retirer une entrée dès qu'elle est faite.** Une liste qu'on n'élague pas
   cesse d'être lue.
2. **Ce qui s'écrit ici, c'est ce qu'on ne retrouverait pas deux fois** — une
   mesure faite sur la bibliothèque réelle, une piste essayée puis abandonnée
   et pourquoi, un bug qui se reproduira à l'identique si personne ne l'a noté.
   L'avancement pur (« lot 3 fait ») vieillit tout seul ; la mesure qui a
   décidé du lot 3, non.

Quand un chantier a sa propre spec dans `docs/`, c'est **elle** qui décrit ce
que l'app fait ; l'entrée d'ici dit où on en est et ce qu'il faut savoir avant
de reprendre. En cas d'écart, la spec fait foi.

## Index

Une ligne par chantier. Une entrée se retire **des deux endroits** (cet index
et le détail plus bas) dès qu'elle est faite.

| Chantier | Où il en est | Où lire |
| --- | --- | --- |
| **Lancements qui échouent** | relevé le 2026-11-11 : `ModeData` solo refusé par CM (corrigé), Steam au numéro périmé (détecté), CM bloqué après une journée piste (contourné : Pit Box ferme le CM qu'il a lancé) ; restent AC parfois sur son menu vanilla et le jeu planté qui bloque CM | `docs/CHANTIERS.md` |
| **Résultats de session** | lots 1 et 2 faits et fusionnés (2026-11-19) (journal, historique en sorties, écran de retour, record sous Start, « My times », résultat des replays, export) ; restent les essais en jeu | `docs/SPEC-resultats.md`, `docs/CHANTIERS.md` |
| **Listes de liens** | livré (lecture du `.txt`, téléchargement, surveillance de Téléchargements) ; reste l'essai sur une vraie liste | `docs/SPEC.md` §4.8, `docs/CHANTIERS.md` |
| **Mises à jour Overtake** | lot 0 (recherche) fait : seul le sitemap est lisible sans défi ; en attente de l'accord d'Overtake avant les lots 1 à 3 | `docs/overtake-updates-research.md`, `docs/CHANTIERS.md` |
| **Sessions au format `.cmpreset`** | livré ; reste à vérifier dans CM qu'il ignore bien notre clé `PitBox` | `docs/SPEC-session.md` SESSION§3.6 |
| **Texture updates** | rien d'implémenté ; la règle de détection est mesurée et nette | `docs/SPEC-texture-update.md` |
| **Harmonisation des libellés** | libellés et barème du rouge faits ; restent le bleu, le vert et le jaune, sans barème | `docs/CHANTIERS.md` |
| **Vignettes de la grille** | livré et allumé (2026-11) : les trois presets arrêtés, Officiel sur la recette de previews du SDK ; restent deux limites connues (peintures sombres, reflets des vitres) | `docs/SPEC-grille.md`, `docs/CHANTIERS.md` |
| **Vignettes des voitures protégées** | lots 1 et 2 faits : le jeu rend la voiture (app Lua CSP), au clic droit ou en une fois, tous les presets (Catalogue, Vitrine, Officiel), douze voitures par session ; restent l'essai sur une grosse série et sur CSP 0.2.11, et le cadrage des véhicules protégés de plus de 7,5 m | `docs/SPEC-grille.md` GRILLE§7.1, `docs/csp-shot-research.md`, `docs/CHANTIERS.md` |
| **Aperçu 3D natif** | lots 0 à 6 validés à l'écran, carbone et phares (CSP, additifs, éclairage avant) validés ; chrome du modèle additif vu sans régression sur la MX-5 ; reste la bande lumineuse à juger | `docs/SPEC-preview-3d-kn5.md`, `docs/CHANTIERS.md` |
| **Enrichissement Wikipédia** | livré et nettoyé ; reste la seule mesure des seuils, sur tes corrections manuelles | `docs/SPEC-wikipedia-fiche-detail.md` |
| **Signature Authenticode** | le workflow est prêt, il attend un certificat | `docs/windows-code-signing.md` |
| **Refonte navigation et fiches** | livrée et fusionnée ; restent trois questions ouvertes, dont le markdown dans les notes | `docs/PLAN-refonte-navigation.md` |
| **Taxonomies** | livré (familles lues aussi dans la classe, onglets Familles, Pays et Marques : fusions, logos, règles sur le nom, « pas une marque ») ; reste une liste livrée de marques connues, si la recherche dans le nom manque de vocabulaire | `docs/SPEC-taxonomies.md`, `docs/CHANTIERS.md` |
| **Catalogue de règles** | livré, et enrichi par deux relevés réels promus (2026-09-25) ; restent les relevés de contributeurs, quand il y en aura | `docs/SPEC-regles.md`, `docs/CHANTIERS.md` |
| **Corrections par mod** | reste la classe d'un mod précis (marque et année : livrées avec le crayon de l'en-tête ; catégorie : avec la puce de catégorie ; pays et fiche technique : avec la fiche) | `docs/CHANTIERS.md` |
| **Règles de tags divergentes** | deux fichiers décrivent la même ontologie, un seul est chargé | `docs/CHANTIERS.md` |
| **YouTube comme source de musique** | lot 1 fait sur la branche `musique-youtube` (source, mini-lecteur, fondus, compte) ; restent le partage comme source jouable et le regard à l'écran | `docs/SPEC.md` §16.11, `docs/youtube-music-research.md`, `docs/CHANTIERS.md` |
| **Export / import de la bibliothèque** | allumé en 0.11.0 ; l'import fusionne dans une bibliothèque existante ; restent la fusion entrée par entrée du classement et l'essai sur de vraies bibliothèques | `docs/SPEC-export-bibliotheque.md`, `docs/CHANTIERS.md` |
| **Dossier du jeu** | lot 1 livré (lecture seule) ; reste le lot 2, les tailles | `docs/SPEC-etat-dossier.md`, `docs/CHANTIERS.md` |
| **Plans météo** | cœur pur (crate `weather/`), lancement, écran (Simple / Plan / Live, éditeur), plans Pure et historique de ce qui est tombé faits ; reste un premier lancement réel (plan Pit Box, plan Pure, météo réelle) | `docs/SPEC-meteo.md`, `docs/CHANTIERS.md` |
| **Story Mode et Create Your Own** | phase 0 (drapeau, entrée cachée, hub vide) et L0 faits, sauf la preuve en jeu de la force par pilote ; L1 fait (moteur `crates/story-engine/` et CLI `story-tool`) ; dialogues en Ink, une langue d'abord ; L2 (l'éditeur) découpé en six sous-lots, L2.1 fait (ouvrir une histoire, construire son fil), L2.2 fait (le monde et les réglages), L2.3 fait (les événements), L2.3b fait (dialogues en personne, cadre dans le fil, portraits ; aucun cadre par défaut), L2.4 fait (contenus en Ink lus et joués par le moteur, vues Formulaire et Script, sorties par réponse), L2.5 fait (aperçu dans le téléphone et sur la scène, vues partagées avec le futur rendu joueur), L2.6 fait (roster des pilotes, grille d'une course dans le tableau de l'écran de session) ; L3 (le jeu) découpé en quatre sous-lots, L3.1 fait (hub, partie et sauvegarde, téléphone et dialogues, sans course), L3.2 fait (les courses : lancement, résultat, tentatives), L3.3 fait (couche dialogue et journal), L3.4 fait (histoires sans cadre : contenu en attente d'un cadre, épreuve dans le téléphone ou sur la scène), L3.5 fait (mail, actualités, réseaux et banque dans le téléphone) ; L3b fait (le roman visuel : historique, avance rapide et automatique, reprise en plein dialogue, illustrations, transitions, vue en graphe du fil) ; l'exemple joue avec ses médias (encore des aplats) sur du contenu Kunos de base ; L3c.1 fait (le moteur des scènes : lieux, variantes, météo et humeur posées par les Beats) ; L3c.2 fait (les scènes à l'écran côté joueur : image ou vidéo, flou, fondu ou coupe, ambiance et bouton muet) ; L3c.3 fait (l'écran Scènes de l'éditeur : lieux, variantes, aperçu au moment choisi ; lieu, météo et humeur dans le panneau d'un Beat) ; L3c terminé ; L3d (cadres et habillages) découpé en cinq sous-lots, L3d.1 fait (les téléphones d'une histoire dans `frames.yaml`, leurs apps, débloquées par un Beat), L3d.2 fait (le téléphone habillé : corps en image, barre d'état posée par Beat, fond d'écran, sons, habillages d'apps en 9-slice), L3d.3 fait (l'agenda et l'écran d'appel dans le téléphone ; journal, lettre, JT et fixe sur la scène, et leurs habillages) , L3d.4 fait (l'écran Cadres de l'éditeur : téléphones, apps, habillages, import de fichiers, aperçu), L3d.5 fait (le kit de départ et le guide d'auteur `docs/story/authoring/`) ; L3d terminé ; L4 (les histoires en paquets : un manifeste et un zip par élément) découpé en cinq sous-lots, L4.1 fait (installer, mettre à jour et désinstaller un `.pitstory`), L4.2 fait (registre des permissions en `credits.yaml` et section Paquet qui construit le paquet), L4.3 fait (voitures et circuits dans le paquet, importés chez qui ne les a pas, jamais remplacés chez qui les a), L4.4 fait (installer depuis un lien, mises à jour qui ne téléchargent que ce qui a changé, « Publier pour un hébergement »), L4.5a fait (les couches d'une histoire, allumées pendant ses seules sessions), L4.5b fait (la version de l'histoire à la place de celle du joueur, le temps de ses sessions) ; L4 terminé ; restent L5 à L8 | `docs/story/SPEC-story-mode.md`, `docs/CHANTIERS.md` |
| **Championnats** | tout le SPEC implémenté sur la branche `championnats`, caché dans les builds livrés (`FEATURE_CHAMPIONSHIPS`), météo réelle d'une manche comprise (2026-11-28), week-end en séances avec jour et heure et écran de manche en agenda (2026-12-06) ; restent une vraie manche en jeu et le regard sur les écrans | `docs/SPEC-championnats.md`, `docs/CHANTIERS.md` |
| **Refonte des écrans de championnat** | spécifiée et maquettée le 2026-12-11 après l'essai d'une saison de Super Tourisme 1999 ; lots 1 à 4 et 6 à 9 faits (trois temps et onglets, écran de manche, écran de retour, plateau, assistant de création, accueil Saison et calendrier en grille, ce qui va avec la discipline : CHAMP§3.2, CHAMP§5.7, CHAMP§7, CHAMP§14.1bis, CHAMP§14.2, CHAMP§14.3, CHAMP§14.4, branche `claude/refonte-championnats`), lot 5 commencé (Super Tourisme 1997–1999, Grand Prix 1962, 1967, 1970, 1975, 1990, 1991, 2000, 2004, 2005, 2013, 2021 et 2026, championnat allemand 1991–1992 sourcés, saisons réelles signalées dans l'assistant ; championnat du monde d'endurance 2024 sourcé, sans son plateau). Les autres saisons se remplissent à la demande ; fusionné dans `main` le 2026-12-12 ; lot 9 (assistant, deuxième passe) fusionné dans `main` le 2026-12-13, sa suite (décalage des plages enregistré) aussi ; textes d'époque à écrire | `docs/LOT-refonte-championnats.md`, `docs/maquettes/pitbox-championnats-refonte.html` |
| **Arbitrage en piste** | la revue des championnats est terminée et fusionnée dans `main` (lots 1 à 9, le 2026-12-30) ; il ne reste que l'arbitrage en piste, un lot à part | `docs/CHANTIERS.md` |
| **Disciplines et règlements** | Grand Prix (78 saisons embarquées), Coupe de marque (cinq formats, 2026-12-06) et GT (sprint et endurance : classes, catégories, équipages et relais, demi-points, barèmes et règles par épreuve, arrêt obligatoire commun, qualification par pilote, 2026-12-07) ; Prototypes d'endurance (trois règlements actuels et le Groupe C : grille par classe, barème de qualification, qualifieur imposé, allocation de carburant, 2026-12-07) ; Tourisme (Super Tourisme 1994–1999 : point du tour mené, écuries sur deux voitures, indépendants, arrêt aux pneus en part de la distance, 2026-12-08, branche `claude/discipline-tourisme` ; la qualification sur un tour, courue par le joueur seul et complétée au retour, 2026-12-10, pas vue en jeu) ; Formules de promotion (quatre échelons actuels, sept périodes historiques : bonus course par course, qualification en groupes, deuxième meilleur tour, manches qualificatives et finale, débutants, 2026-12-08) ; Monoplaces américaines, Stock-car et Trans-Am TA2 (étapes, phase finale, départ lancé sur chaque règlement, 2026-12-08 ; l'essai en jeu du départ lancé et l'éditeur de phase finale restent) et leurs saisons réelles 2021 (héritées de leur période, 2026-12-19 ; `mod_names` sans entrée sourcée, Hyperion 2020 hors stock-car, layouts d'ovale : voir le détail)  ; Sport-prototypes historiques (sept périodes de 1962 à 1981 et la série nord-américaine 1966–1974 : titre des marques, classement des pilotes non officiel, multiplicateur décimal porté aussi par une épreuve) et le championnat du monde d'endurance 2014–2016 (2026-12-09) ; Karting (international OK/Junior et KZ, monotype : groupes qui se rencontrent, classement intermédiaire, super manches, préfinales, repêchage, courses sans le joueur tirées d'office, 2026-12-09) ; voiture de sécurité (incident, appel du joueur, fin d'étape ; variante par règlement, 2026-12-09) ; GT mondial 1997 et 1998 (2026-12-19 ; week-end 1997 non sourcé, brides et temps de conduite non arbitrés) ; Superpole des 24 h à l'étude ; Tourisme allemand 1984–1996 (invités, lest au succès, qualification à deux étages, limite à 105 %, 2026-12-08 ; plusieurs valeurs à sourcer) ; lots 1 à 4 faits (modèle, écran Règlements et écart, deux qualifications et 107 %, connecteur), lots 5 et 6 faits (app Pit Box qui arbitre en course, jugement au retour, bloc Incidents), règlements à soi éditables en entier (2026-12-06) ; restent l'essai en jeu (arrêt obligatoire des IA compris), les fenêtres en jeu (DISC§6.5 : lot Super Touring construit ; allure et alertes construites le 2026-12-14, l'allure vue en jeu ; la radio reste), les règles dites au joueur (DISC§7.5 : sous chaque séance de la page de manche, 2026-12-10 ; restent le briefing au début de chaque séance en jeu, le résumé d'une saison à son choix, le « pourquoi » à l'écran de retour), les prérequis, « Revoir » et « Sans suite » | `docs/SPEC-disciplines.md`, `docs/CHANTIERS.md` |
| **Disciplines et règlements — reste à faire** | hors v1 (vitesse de la neutralisation du GT 2016, Hyperpole des prototypes, pneus de départ de Q3, règles de course en session isolée, époques laissées de côté) et règles repérées non traitées (drapeaux bleus, dépassement sous drapeau jaune non jugé — les jaunes eux-mêmes, avant la voiture de sécurité, sont faits : voir « Sanctions d'époque », pneus imposés, moteurs limités, parc fermé, 102 % du karting) | `docs/SPEC-disciplines.md` DISC§19, `docs/CHANTIERS.md` |
| **Qualité des données pour l'assistant** | pas commencé : faire classer par un assistant, via le connecteur, les circuits sans catégorie et les voitures sans année ni famille, que l'assistant de création ignore | `docs/SPEC-mcp.md`, `docs/CHANTIERS.md` |
| **Correction du classement** | document de travail validé (2026-12-13) : vocabulaire classe / famille / type, noms neutres, catalogue des classes ; étapes 2 à 8 faites, puis le nettoyage des règles et la déduction « à confirmer » (2026-12-15) ; restent des traductions et des finitions (voir le détail) | `docs/SPEC-classes.md`, `docs/CHANTIERS.md` |
| **Saison à week-ends de formats différents** | en partie : une manche réelle porte son week-end (sprints 2021 et 2026) ; reste le mélange de formats et d'engagés ; saisons GT 1997, 1998, 2003 et 2016 livrées, à regarder à l'écran | `docs/CHANTIERS.md` |
| **Horaires réels sans source** | à compléter si une source se trouve : quatre courses de 1967, quatre de 1991, onze de 1962, 1970 et 1975, quatorze de 1986, quatre de 1979, cinq de 1994, le tourisme et une partie du GT et du Groupe C ; celles qui n'ont que Racing Sports Cars portent un astérisque | `docs/CHANTIERS.md` |
| **Grille proposée** | plus tard, hors v1 : composer la grille d'un règlement avec les voitures de la bibliothèque, après la correction du classement des mods | `docs/CHANTIERS.md` |
| **Connecteur IA (MCP)** | spécifié (2026-11-28) ; sous-lots 1.1 à 1.3 faits (lectures, brouillons, serveur sur le tube, pont `pitbox-mcp.exe` essayé en vrai, onglet Réglages › Connecteur IA) ; essayé en vrai avec Claude Desktop (un championnat F1 1991 en brouillon) ; lot 2 fait (sources des mods manquants vers la liste de liens) ; lot 3 fait (grilles et sessions enregistrées) ; lot 4 fait (plans météo nommés, 2026-12-01) ; lot 5 spécifié (le classement), 5.1 fait (lectures), 5.2 et 5.3 faits (lots de corrections, règles et familles proposées, bandeau de Classement ; à regarder à l'écran et à essayer avec un vrai assistant) ; **livré dans l'installateur depuis la 0.13.0, sans ses outils de championnat** (à rallumer avec eux : `championship::OFFERED`) ; restent ChatGPT de bureau, Gemini CLI et l'essai des lots 2 à 4 avec un vrai assistant ; suite de 2026-12-05 (propositions directes, tracé IA, résumé, identifiants proches, prompts, notes, banc d'essai) faite sur `claude/mcp-ameliorations`, à passer au banc ; lot 7 fait (traduire les descriptions des mods, 2026-12-28), à essayer avec un vrai assistant ; pas de distant (ChatGPT web, appli Gemini : écarté) | `docs/SPEC-mcp.md`, `docs/mcp-research.md`, `docs/CHANTIERS.md` |
| **Page Online** | v1 et v2 de la spec livrées (tableau, tokens, rejoindre via `race/online`, préparation et contenu récupéré, carte de la fiche circuit, notifications, « Me prévenir ») ; restent des vérifications à l'écran et des limites connues (`CHANTIERS.md`) | `docs/SPEC-play-online.md`, `docs/online-join-research.md` |
| **Performances** | première passe faite (cartes à 0,66 s au lieu de 1,15 s), banc `npm run bench:startup` en place ; restent une mesure sur une plus grosse bibliothèque, le premier lancement après une mise à jour (3,4 s), deux lectures de ressources et le saut « initiales → logo » des marques | `docs/CHANTIERS.md` |
| **Son d'une voiture Kunos** | solution provisoire en place (bascule d'un seul geste et filet au démarrage, hors `gamebackup.rs`) ; le passage par `gamebackup.rs` est étudié et écarté pour l'instant | `docs/CHANTIERS.md` |
| **Sanctions d'époque** | données, application en jeu, amendes, drapeau noir et drapeaux jaunes dans toutes les disciplines, réglage period/modern et carton d'après l'arrivée faits (2026-12-19) ; « gain net » par les places fait ; « sourcé » case par case ; restent les règlements du Tourisme et les essais en jeu | DISC§6.6, `docs/rules/sanctions-par-saison.md`, `docs/CHANTIERS.md` |
| **Fiche en showroom** | la mise en page des fiches voiture et circuit est adoptée ; reste à garder le focus dans les autres fenêtres de l'app | REFONTE§7.2, REFONTE§7.3, `docs/CHANTIERS.md` |
| **Modes de CSP dans la galerie des types** | rien d'implémenté ; le format est lu dans le code de CM et de CSP (2026-12-30) ; à essayer d'abord : lancer un de ces modes par notre `presetFile` | SESSION§1.1, `docs/CHANTIERS.md` |
| **Arrêts de l'IA et voiture de sécurité physique** | lot 1 fait (2026-12-30) : de quoi essayer les appels de CSP en jeu, boutons, trace et protocole ; E9 et E10 joués ; reste E11, puis le lot 2 écrit d'après eux ; un doute sur `holdAI` | `docs/essais-championnats/README.md`, `docs/CHANTIERS.md` |
| **Refactorings reportés** | la suite d'`importer.rs` (`file_extracted`, `import_one_folder`, `file_tail`), deux longues fonctions d'import de `submods/` (`import_skin_pack`, `import_sound`), deux étapes de l'assistant de création de championnat ; un essai en jeu des modules sortis de `pitbox_referee.lua` | `docs/CHANTIERS.md` |

---

## Arrêts de l'IA et voiture de sécurité physique (2026-12-30)

On veut que l'IA fasse de vrais arrêts (gommes, essence), puis une voiture de
sécurité visible en piste. Tout repose sur des appels de CSP jamais vus en
jeu : le lot 1 ne livre que de quoi les essayer (`probes.lua`, dans la fenêtre
de test, jamais dans une version livrée). Depuis, l'essence du départ et
l'arrêt pour la deuxième gomme sont écrits.

- [ ] **La fin de E10, et E11** (`docs/essais-championnats/README.md`) ;
      leurs résultats vont dans `csp-en-jeu.md`. E9 est joué (essai J) : appel
      au stand, plein et gomme marchent. E10 aussi, pour
      l'essentiel (essai K) : une IA attend à son stand en course et en sort
      seule. Restent : les autres suivent-elles une voiture à 80 km/h, et rentre-t-elle
      à l'appel ? À jouer sur piste sèche (essai L).
- [ ] **Le doute sur `holdAI`** (DISC§12.3) : il appelle
      `overrideAIRequestedFuel(i, litres)` sans troisième argument, ce qui vaut
      « ravitailler après 10 000 tours ». Une IA du Groupe C pourrait ne plus
      jamais ravitailler d'elle-même. E9 n'a pas tranché : aucune IA n'est
      rentrée d'elle-même en cinq tours, avec ou sans consigne.
- [ ] **L'essence du départ sans ravitaillement** (DISC§6) : vue marcher sur
      douze tours (essai N), pas encore jusqu'à l'arrivée ; l'allocation de
      1986 par-dessus, au banc seulement. Le joueur peut brûler plus que ce
      que la voiture annonce (4,6 L au tour contre 3,7 à l'essai M) :
      l'avertissement donne un minimum. `Fill for the race` (`probes.lua`) ne
      sert plus à rien, à retirer après E11.
- [ ] **L'arrêt des IA pour la deuxième gomme sèche** (DISC§6) : vu en jeu
      (essai O). L'arrêt avancé sur pneus usés est au banc seulement. Pas de
      vraie stratégie : la gomme suivante de la liste, à un tour tiré de la
      place de la voiture. **Reste l'undercut** : rentrer avant la voiture
      suivie de près, et sa réponse, au lot 2. Une IA qui ne
      s'arrêterait pas n'est pas punie.
- [ ] **Les corrections de l'essai O**, au banc seulement : IA non punie pour sa
      vitesse au stand, essence d'avant l'arrêt lue à l'image d'avant, voiture du
      joueur en autopilote menée comme une IA (DISC§6). À voir en jeu :
      `setAITopSpeed`, `setAIPitStopRequest` et `setAITyres` agissent-ils sur la
      voiture 0 ? La consommation ramenée au réservoir (Formula Hybrid X 2026 à ×7)
      est à voir aussi. Pas corrigés, choix du 2026-12-31 : les
      accrochages du départ, qui viennent des IA du jeu et non de Pit Box.
- [ ] **Les pneus pluie** : E12 d'abord. Si CSP en crée bien aux voitures qui
      n'en ont pas, aucune alerte à écrire ; sinon, avertir dans l'assistant et
      avant la séance.
- [ ] **Les fenêtres suivent la voiture que la caméra suit** (DISC§6.5) : au
      banc seulement, à voir en jeu.

**Lot 2, à écrire d'après ce qui aura marché, pas avant** :

1. l'arrêt complet de l'IA : durée réaliste, stratégie (les deux gommes sèches,
   elles, sont écrites) ;
2. `holdAI` corrigé (l'essence du départ, elle, est écrite) ;
3. les noms des équipiers d'une IA à chaque relais ;
4. le mode dépassement de 2026, si la voiture laisse changer de programme ;
5. la voiture de sécurité physique en tête de la file actuelle, ajoutée à la
   grille par Pit Box, exclue du classement et des points, avec retour à la
   neutralisation virtuelle si elle se bloque. **Son entrée** : elle attend à
   son stand depuis le départ et sort par la voie des stands quand le premier,
   déjà ralenti, approche ; il la rattrape, et rien n'apparaît par magie. Si
   elle ne sait pas sortir seule : posée hors de vue, 500 m ou plus devant le
   premier, déjà lancée (`Put ahead`). Elle rentre par la voie des stands ;

Pour l'écrire : Tyre AI Pitstop, RARE, Smart Grid et ACF Race Control n'ont
aucune licence trouvée, rien ne s'en reprend. AdvancedIA
(github.com/VincentChevalier44/AdvancedIA) est sous licence MIT : on peut s'en
inspirer, et tout extrait repris garde sa mention.

---

## Galerie des types de session (2026-12-30)

- [ ] **Les modes de CSP** (rien de codé). Lu le 2026-12-30 dans le code de Content Manager
      (`gro-ove/actools`) et de CSP (`acc-lua-internal`) :
      - CM liste les dossiers d'`<AC>/extension/lua/new-modes/` qui contiennent un `mode.lua`.
        `manifest.ini` donne `[ABOUT]` (`NAME`, `AUTHOR`, `VERSION`, `DESCRIPTION`) et
        `[RULES]` (`BASE_MODE`, `ALLOWED_TRACKS`, `ALLOWED_CARS`, `AI_LIMIT`).
      - Dans un preset Quick Drive, le mode s'écrit
        `Mode: "/Pages/Drive/QuickDrive_Custom.xaml?Id=<dossier>"`. Son `ModeData` étend celui
        de `QuickDrive_Race`, avec un champ `Data`. Les réglages du mode vivent à part
        (`settings.ini` du mode, puis Documents).
      - **Pas essayé** : lancer un de ces modes par notre `presetFile`. C'est la première chose
        à faire avant d'écrire un écran.
      - La galerie leur donnerait une seconde section, sous les quatre types, absente quand il
        n'y en a pas. Un mode dont le circuit choisi est exclu serait grisé, avec sa raison.
      - Drift, Time attack et Drag, que CM a et pas Pit Box, sont une autre question.

---

## Fiche en showroom (2026-12-28)

- [ ] **Étendre `trapFocus` de `ui/Modal` aux autres fenêtres de l'app** (une vingtaine) : le focus
      y reste sur la page derrière, au clavier comme à la manette. À essayer une par une ; ensuite
      l'option disparaît et `OpponentPicker` peut prendre `shell/trapFocus.ts` au lieu de sa copie.

**Choix à rediscuter** : les flèches du clavier déplacent le curseur sans choisir la skin
(Entrée choisit), parce que c'est la règle de toute la fiche (`library/sheetNav`) ; une image
n'est pas agrandie au-delà de trois fois sa taille, ce qui ne touche que les aperçus de
circuits (355 px de large) ; comme en v1, plus de recherche d'une skin par son nom, plus de
pastille `livery.png` ni de « dont N ajouté ».

---

- [ ] **Disciplines et règlements (2026-12-05).** Spec :
      `docs/SPEC-disciplines.md` (DISC§), discipline Grand Prix seule. Les
      saisons sont dans `src-tauri/crates/championship/data/grand-prix.json`
      (78 saisons, sources en tête), lu par `discipline.rs` de la crate.
      **Fait** : la spec et les données ; lot 1a (pénalités d'AC retirées
      partout) ; lot 1 (modèle : résultats retenus et leur transposition,
      moitiés de saison, meilleur tour sous condition, dernière manche
      doublée, écuries « meilleure voiture » ou sans titre ; 78 règlements
      livrés, les quatre anciens retirés ; textes des fiches en i18n fr/en,
      clés `disciplines.grandPrix.*`). Le test
      `grand_prix_1988_crowns_senna_on_his_eleven_best` refait le classement
      final réel. Lot 2 (réglages conseillés copiés à la création et au
      choix d'un règlement, écart réglage par réglage dans l'onglet Saison,
      transposition des résultats retenus, écran Règlements empilé qui
      remplace la boîte de choix). Lot 3 (week-end à deux qualifications et
      Grand Prix « course à part », qualification seule lancée en Weekend dont
      la course d'un tour n'est jamais retenue, grille au meilleur temps des
      qualifications, règle des 107 %). Lot 5a (l'app Pit Box minimale,
      `resources/csp/pitbox_referee/` et `championship/referee.rs` : reliée
      par jonction le temps d'une manche dont le règlement arbitre quelque
      chose, journal rangé à la fermeture du jeu, CSP absent signalé ; elle
      ne sanctionne rien encore, elle relève : sorties quatre roues et
      coupes comptées par le jeu, contacts, arrêts avec essence et composé
      avant et après, vitesse de pointe dans la voie, DRS bloqué pour tous
      quand le règlement l'arbitre). **Reste** : l'essai en jeu du lot 5a
      (SF15-T à Monza, hors ligne), qui doit dire quatre choses — les roues
      hors piste se distinguent-elles des coupes du jeu, le DRS est-il bien
      fermé pour tous (`physics.allowCarDRS` est déprécié,
      `physics.setCarDRS` est le repli), l'essence et le composé se lisent-ils
      au stand, les contacts sont-ils relevés ; puis la version minimale de
      CSP, fixée d'après cet essai (seule l'absence est signalée aujourd'hui) ;
      le lot 5b et le lot 6 sont faits (`crates/championship/src/stewarding.rs`
      pour les sanctions et le jugement au retour, testés ; l'app Lua arbitre
      en course ; le journal est jugé dans le fil de fin de session, avant que
      la fenêtre l'apprenne, pour que l'écran de résultat trouve les
      pénalités ; bloc Incidents sur l'écran de résultat) — **rien n'en est
      vu en jeu**. À vérifier en plus des quatre points : l'IA appelée par `setAIPitStopRequest` s'arrête-t-elle (et
      change-t-elle de pneus, ce qui la pénaliserait), `setCarFuel` à la
      sortie des stands, le faux départ (AC immobilise-t-il les voitures
      avant le feu ?), l'écart DRS mesuré à l'ouverture plutôt qu'au point de
      détection, que l'API ne donne pas, et `physics.allowCarDRS` (déprécié).
      Règlements de l'utilisateur (2026-12-06) : « Nouveau règlement » (vide
      ou depuis une saison livrée), éditeur complet (points, réglages
      conseillés, règles arbitrées et leurs paramètres, DISC§6) ; pas regardé
      à l'écran. **Les prérequis n'existent pas dans le modèle** (ils viennent
      avec l'app CSP) : l'éditeur n'a donc pas de partie Prérequis.
      Coupe de marque (2026-12-06, DISC§10) : cinq règlements livrés depuis
      `one-make-cup.json` (un par format de coupe réel, saison actuelle,
      noms neutres en i18n), barème par course, points de chaque
      qualification, point au meilleur tour de la manche, tours menés lus
      dans `race_out.json` (colonne `laps_led` ajoutée à
      `championship_result`), grille inversée tirée au sort, trois formats
      de week-end « coupe », arrêt obligatoire jugé au retour et IA appelée
      au stand par l'app (`setAIPitStopRequest`, puis
      `setAIStopCounter` pour la durée). **Pas vu en jeu ni à l'écran** :
      l'IA s'arrête-t-elle à l'appel et reste-t-elle la durée voulue, le
      joueur voit-il l'avertissement de la fenêtre, et le Lua n'a jamais
      été exécuté (aucun interpréteur ici). Écartés : Ferrari (barème
      introuvable), classes Pro/Pro-Am/Am, départ lancé.
      Multiclasse et GT (2026-12-06) : spécifiés (`CHAMP§7.3`, `CHAMP§7.4` et
      `CHAMP§9.3` pour les classes, catégories et équipages ; DISC§4.4,
      DISC§4.5, DISC§6.1, DISC§6.2 et DISC§11), faits sourcés dans `data/gt.json` (règlement sportif
      2026, chargés au lot 6). Lot 1 fait : le multiclasse (classe de
      voiture déduite à la lecture, jamais enregistrée ; catégorie par
      engagé, pastille et infobulle ; un tableau par classe, le général selon
      le règlement ; équilibrage par classe ; classes dans l'éditeur de
      règlement et le connecteur). Pas de pastille « sur la grille » : aucun
      écran de Pit Box ne montre la grille d'une manche. Lot 2 fait : les
      demi-points (points en décimaux partout), les barèmes par épreuve
      choisis par la manche, les points intermédiaires lus dans les temps de
      passage de chaque tour (gardés avec le résultat). Lot 3 fait :
      l'arrêt obligatoire commun (nombre d'arrêts, mesure à l'arrêt ou dans
      la voie, minimum pour une catégorie seulement, sanctions du règlement
      réel ; le stop-and-go appelé en course par l'app, servi au stand, sinon
      20 s plus sa durée au retour). Pit Box juge au retour ; l'app refait
      le même jugement en course pour appeler le stop-and-go, dans le même
      ordre (le joker d'une seconde dépend de cet ordre). CSP n'a pas de
      pénalité stop-and-go : le joueur est averti et reçoit un passage
      obligatoire au stand, l'IA est appelée et retenue. Lot 4 fait : les équipages (un à quatre
      pilotes par voiture, colonne `crew` de `championship_entry`), les
      relais dans l'app (niveau de l'IA changé à chaque arrêt ; le joueur
      passe le relais par Ctrl+H, pilote automatique et nom du coéquipier),
      les temps de conduite jugés au retour, le changement de pilote à
      l'arrêt obligatoire, l'équipage en une ligne du classement. Choisis
      sans source : le stop-and-go d'un temps de conduite dépassé de plus de
      cinq minutes vaut 10 s, un minimum manqué coûte le temps manquant.
      À vérifier en jeu : `setAIPitStopRequest` sur la voiture du joueur
      sous pilote automatique, et l'IA retenue assez longtemps pour presser
      Ctrl+H. Lot 5 fait : la qualification par pilote (réglage du
      règlement), la grille à la moyenne des séances, le point de
      qualification au meilleur temps moyen, le coéquipier IA du joueur
      simulé ou roulé (choix de la saison, repris par manche, colonne
      `teammate_qualifying` de `championship_round`), et dans l'app chaque
      séance donnée au pilote qui la roule. À vérifier en jeu : le pilote
      automatique en qualification, et le nom du joueur rendu à la course.
      Lot 6 fait (2026-12-07) : `data/gt.json` chargé, deux règlements GT
      (sprint, endurance) dans l'écran Règlements ; une épreuve porte ses
      propres règles d'arrêt et de relais (`EventScale.params`) ; fenêtres
      et temps de conduite ramenés à la durée de la course, estimée au
      lancement comme pour la météo (`plans::race_minutes`), et laissés tels
      quels quand elle ne peut pas l'être ; un week-end « endurance, une
      qualification par pilote » ; l'épreuve d'une manche et les épreuves
      d'un règlement dans le connecteur. Choisi sans source : 10 s pour un
      stop-and-go que le règlement ne chronomètre pas. Pas faits : la manche
      qui propose son épreuve d'après sa durée (la course se court en tours,
      sa durée n'est connue qu'au lancement) ; les règles propres d'une
      épreuve ne s'éditent pas dans l'éditeur de règlement (une copie les
      garde) ; pas de cas GT au banc d'essai du connecteur.
      Lot 7 (Superpole) étudié, pas codé (2026-12-07) : tout repose sur des
      appels CSP jamais essayés, et le Lua ne s'exécute pas ici. Solution
      retenue, à coder après un essai des appels en jeu :
      - **une séance de qualification de plus**, la quatrième du week-end
        des 24 h, marquée Superpole ; tout le plateau y est (AC ne sait pas
        faire autrement), mais seuls les 20 premiers au temps moyen roulent ;
      - **l'app tient les voitures au stand** et les relâche **une à une,
        du 20e au 1er** : la suivante part quand la précédente a fini son
        tour lancé. Une voiture fait un tour de lancement, un tour lancé, puis
        est rappelée au stand ; seul ce tour compte. Le joueur est averti de
        son tour et renvoyé au stand hors de son tour ;
      - **au retour**, un fait `SuperpoleLap` par voiture : les 20 premières
        places de la grille de la course à ce tour, les autres au temps
        moyen (une règle de grille de plus), et 3-2-1 points au général,
        déjà décrits par `superpole` dans `data/gt.json` ;
      - **appels à essayer d'abord**, dans une course hors ligne :
        `physics.setAIPitStopRequest` et `physics.setAIStopCounter` pour
        tenir une IA au stand (déjà employés par l'arrêt obligatoire, jamais
        vus en jeu), `physics.teleportCarTo(i, ac.SpawnSet.Pits)` ou
        `physics.setGentleStop` pour rappeler une voiture, et le même geste
        sur la voiture du joueur. Si une IA ne se laisse pas tenir, repli :
        une IA qui part hors de son tour voit son tour ignoré, et l'ordre de
        passage n'est plus garanti.
      Taille : une session (modèle et grille quelques heures, le Lua le
      reste). **Reste** la Superpole, et l'essai en jeu de tout le GT. À vérifier
      au premier essai : la conduite de l'IA à la place du joueur, l'effet du
      pilote automatique sur les temps au tour, et si CSP sait courir une
      course au temps hors ligne (`isTimedRace` existe dans le SDK) ; sinon
      la course se court en tours estimés. **Plus tard** : le GT historique
      (FIA GT 1997–2009, GT1 2010–2012, BPR 1994–1996), à sourcer puis un
      règlement par ère ; la catégorie Pro-Am des 24 h ; la fenêtre d'arrêt
      partagée du sprint.
      Prototypes d'endurance (2026-12-07) : spécifiés (DISC§12), faits dans
      `data/prototypes.json` — trois règlements actuels et onze saisons
      Groupe C —, et implémentés : lot 2 (règlements chargés, grille par
      classe, barème de qualification, classement de certaines classes,
      fiche avec le Groupe C replié), lot 3 (qualifieur imposé par la
      classe, envoyé à l'app par voiture), lot 4 (allocation de carburant
      tenue par l'app : départ compris, ravitaillements comptés en 1982-1983,
      IA tenues par `physics.overrideAIRequestedFuel`, épreuve « 24 h »
      ajoutée aux saisons qui ont une allocation pour elle), lot 5
      (validation de la catégorie exigée, connecteur). Le banc de l'app
      (`npm run test:lua`, 2026-12-07) vérifie hors du jeu le carburant
      laissé et les sièges en qualification ; il a trouvé l'arrêt « retiré »
      calculé après la correction de l'essence. **Restent** : l'essai
      en jeu — surtout l'allocation : `overrideAIRequestedFuel` dit
      « combien l'IA demande », l'app y passe un niveau visé (essence à bord
      plus le reste), l'essence retirée à la sortie du stand rattrapant
      l'autre lecture ; le barème de qualification et la table de carburant
      ne s'éditent pas encore dans un règlement à soi ; une course au temps
      ne tient pas l'allocation par km (les manches de championnat se
      courent en tours). Lot 1 (sources) fait : chaque saison dit d'où
      viennent ses faits, lus dans les pages Wikipédia anglaises et
      allemandes (saisons et 24 h du Mans), les règlements officiels n'étant
      pas joignables. Ce que la lecture a corrigé : pas de points de bonus
      pour une C2 (le « 22-17-14… » de 1989 est dans la page anglaise, mais ses
      classements ne le suivent pas), la
      C2 a sa coupe, classée à part ; 510 L pour 1 000 km en 1985 (la même
      baisse de 15 % qu'au Mans) ; plus de formule de consommation dès 1989.
      **Introuvable**, et donc non arbitré : l'allocation pour 1 000 km de
      1986 à 1988 (seules les 24 h ont la leur) ; les temps de conduite des
      trois actuels sauf le minimum de 40 min de la série européenne ; qui
      qualifie en LMP2 et GTD au nord-américain. Déduit sans être écrit : les
      2 550 L de la C1 au Mans en 1987 et 1988, les 1 650 L de la C2 en 1987.
      **À ne pas oublier : la Superpole des 24 h** (DISC§11.3) — les 20
      premiers, une voiture à la fois, un tour lancé, 3-2-1 points. AC ne
      court pas une voiture à la fois : solution à étudier dans un lot à
      part (pistes : une qualification par voiture, les autres au garage).
      Tourisme (2026-12-08) : le Super Tourisme britannique, six saisons
      1994–1999 dans `data/touring.json` (DISC§13), sur la branche
      `claude/discipline-tourisme`. Faits : le point du tour mené, les
      écuries sur leurs deux meilleures voitures (1999), les indépendants par
      les catégories « usine » et « indépendant », l'arrêt obligatoire à
      fenêtre en part de la distance et aux pneus comptés (app et jugement au
      retour), les deux week-ends de tourisme, la qualification sur un tour
      comme type de session et les voitures VRC conseillées par leur nom, avec
      un lien. Choix et doutes, tous dans les commentaires de `touring.json` :
      - **non sourcé** : les résultats retenus de 1996 et 1998 (« tous ») ;
        les grilles de 1995 et 1996 (une qualification par
        course, comme 1997) ; les écuries avant 1999 (toutes les voitures) ;
        les plages d'IA des deux catégories ;
      - **1998, l'arrêt** : le brouillon hésitait entre « deux arrêts pour
        pneus » et « un arrêt pour deux pneus ». La page de la saison dit un
        arrêt où l'on change deux pneus ; la fenêtre est de 15 à **70 %**
        (résumé du règlement sur 1990sbtcc.com, corrigé de 75 % le
        2026-12-08), la même en 1999, sans temps minimum à l'arrêt ;
      - les résultats retenus se comptent en manches (20 courses sur 24
        deviennent 10 manches sur 12) ;
      - les pneus que le jeu ne compte pas (`tyreVirtualKM` absent) laissent
        l'arrêt compter : le bénéfice du doute plutôt qu'une sanction fausse.
      Le banc a trouvé en passant un vrai bug de l'app : la liste des arrêts
      hors fenêtre portait le nom du drapeau des sorties de piste, qui
      l'écrasait à chaque image — un arrêt hors fenêtre faisait planter l'app
      (corrigé dans son propre commit).
      **Restent** :
      - **la qualification sur un tour** (DISC§13.2) : après cinq essais
        en jeu où les IA devaient passer une à une (2026-12-10 ; ce que
        chaque appel du CSP a fait : `essais-championnats/csp-en-jeu.md`),
        **simplifiée** : le joueur la court seul, les IA restent au stand,
        son tour va au journal (`one_lap`), et Pit Box tire les temps des
        IA au retour (`simulate_one_lap`). L'ordre de passage (`Job.one_lap`)
        a disparu ; les anciens journaux qui le portent se relisent.
        **Reste à voir en jeu** (essai E0ter) : le tour du joueur noté avec
        le bon temps, et la séance complétée au retour. **Reste à rejouer** :
        les appels de blocage marqués ❓ dans `csp-en-jeu.md`, avec les
        boutons de la fenêtre de test — une voiture à démarrage manuel sans
        touche attribuée a pu fausser les essais 2 à 5 ; c'est d'eux que
        dépend la Superpole des 24 h. Le cas d'un lancement enregistré
        depuis la copie de CM (le fichier du jeu non lu) garde les lignes
        du jeu ;
      - l'essai en jeu de l'arrêt : `tyreVirtualKM` retombe-t-il bien à
        zéro sur un pneu neuf, roue par roue, pour le joueur et les IA ; une
        IA appelée change-t-elle ses quatre pneus ;
      - le championnat allemand 1984–1996 (2026-12-08, DISC§13.3) : treize
        saisons dans le bloc `german` de `touring.json`, avec les invités, le
        lest au succès (posé par le preset de CM, `Ballasts` et
        `PlayerBallast`, sans contournement), la qualification à deux étages
        (les 16 premiers ne courent pas la course qualificative, qui part
        donc dans son propre lancement ; tous font encore le tour lancé)
        et la limite à 105 %. **Restent à sourcer** : le barème 1986, les
        résultats retenus 1986 et 1990–1996, les kilos du lest 1988–1990, la
        règle des constructeurs 1994 (1996 : déduite des totaux des
        marques ; 1992, 1993 et 1995 l'écrivent), la grille de la course 2 avant
        1996. La 190 Evo II n'est pas conseillée en 1993 (ère Classe 1). Le
        connecteur IA ne sait pas marquer un invité. **Restent à essayer en
        jeu** : le lest d'une manche et le week-end à deux étages ;
      - plus tard dans la discipline : le championnat allemand STW et le
        Supertourisme français, à sourcer ; le championnat britannique
        actuel et le TCR. Repérées pour d'autres disciplines : les prototypes
        VRC (`vrc_pt_*`, 2019–2024) pour les prototypes d'endurance.
      Formules de promotion (2026-12-08) : quatre échelons actuels et six
      périodes historiques dans `data/formula.json` (DISC§14), sur la
      branche `claude/formules-promotion-integration-4a1d6d`. Faits : les N
      premiers d'une séance inversés (qualification ou course), la pole et
      le meilleur tour course par course, le meilleur tour à 90 % des tours,
      le multiplicateur de points d'une manche, la qualification en groupes
      (une séance, classée groupe par groupe — la seule, le DTM 1996 la
      reprendra), la grille au deuxième meilleur tour, les manches
      qualificatives et la finale (le joueur toujours envoyé, sa course non
      comptée hors de sa manche), les débutants par les catégories, huit
      week-ends. Choix et doutes, dans les commentaires de `formula.json` :
      - **non sourcé** : le barème de la Formule 4 (25-18-15… sans bonus) et
        la grille de sa course 2 (les 10 premiers de la course 1 inversés) ;
        2017–2020 repris de 2012–2016 ; la pole de 2021 (4 points, en course
        3) ; les bonus de l'échelon régional en 2026 (aucun) ;
      - **2008–2011** : le meilleur tour demandait aussi le top 10 ; la
        période ne garde que les 90 %, et la fiche le dit ;
      - **les groupes** se répartissent sur le classement avant la manche,
        un sur deux, les mêmes pour toutes les séances du week-end ;
      - **les voitures** : la monoplace V8 de 2017 couvre 2005–2017 ; la V6
        de 2020 couvre 2018–2023 ; la V6 de 2024 l'actuelle ; la V6 du
        troisième échelon (2019–2024) couvre aussi 2016–2018, faute de mieux ;
        la Tatuus FA01 livrée avec le jeu (Formula Abarth, 2010–2013) est
        conseillée en Formule 4 à côté de la RSS 4 ; aucune voiture de
        l'échelon régional ;
      - **les deux gommes sèches** ne valent plus que dans une course
        principale : jusqu'ici elles s'appliquaient aussi au sprint du Grand
        Prix moderne.
      **Restent** : l'essai en jeu (un week-end F2 complet, une
      qualification en groupes, des manches avec le joueur hors de la
      sienne) ; un joueur hors de sa manche pourrait la regarder plutôt que
      la courir, si AC le permet ; plus tard, la Formule 3000 (1985–2004), les
      Formule 3 d'avant 2016, le championnat féminin et les championnats hors
      d'Europe (dont la Super Formula, `rss_formula_rss_supreme_25`).
      Monoplaces américaines, Stock-car et Trans-Am TA2 (2026-12-08) :
      `data/american-openwheel.json` (IndyCar, Indianapolis 500, DISC§15),
      `data/stock-car.json` (Legends et sept périodes de 1975 à 2026,
      DISC§16), le TA2 dans `data/touring.json` (DISC§13.4), sur la branche
      `claude/american-disciplines-integration-92d6f1`. Faits : barème au
      dernier palier répété ou à la taille du plateau, bonus de victoire,
      points de qualification d'une épreuve, résultats retenus par
      classement, étapes et leur neutralisation, phase finale (qualification,
      recalage, éliminations, finale ; `playoffs.rs`), grille tirée au sort,
      grille d'une séance inversée, inverse des points de la manche,
      débutants en fond de grille ; le **type de départ** sur chaque
      règlement, et le départ lancé écrit dans l'app Pit Box (tour de
      formation, IA en deux files à 90 km/h, feu vert sur la ligne). Choix
      et doutes :
      - **non sourcé** : le barème des Legends et le niveau de leurs IA
        débutantes ; le point du tour mené du TA2, ses 12 manches et le bas de
        son barème ; le recalage de 2005 et 2006, supposé celui de 2004 ;
      - **2026** : les bonus de place viennent d'un article de presse
        (2 100, 2 075, 2 065, 2 060…), pas de l'écart de 25 points du
        brouillon ; le 2 065 est peut-être une coquille de la source ;
      - **les étapes** sont à 30 % et 60 % de la course (la vraie série les
        fixe circuit par circuit) ; la neutralisation dure deux tours ;
      - **la deuxième manche des Legends** part sur la grille de la
        première, inversée (« grille inverse » du brouillon) ; la finale, à
        égalité de points, inverse aussi l'ordre du classement ;
      - **les débutants** restent en fond de grille tant qu'ils sont
        débutants (la vraie règle : six courses) ;
      - **les longueurs conseillées** : 640 km en stock-car, 322 km en
        IndyCar ; deux gommes sèches imposées en IndyCar ;
      - **les noms**, neutres comme partout (DISC§2) : « Monoplaces
        américaines — saison » et « — 500 miles », « Stock-car — ovale
        court », « Muscle cars américaines » ; les identifiants internes
        (`builtin-american-indycar`, `legends`, `ta2`) restent ceux du
        brouillon ;
      - **les voitures** : la Hyperion 2020 de RSS pour 2011–2025, la
        Formula Americas 2020 (et sa version ovale) pour l'IndyCar, la
        Legends Car 2026, trois TA2 de VRC ; aucune pour 1975–2010 ni 2026.
      **Saisons réelles 2021 du stock-car et des monoplaces américaines**
      (2026-12-19, branche `claude/saisons-2021-stock-car-monoplaces`) : DISC§15,
      DISC§16, `data/*.json` → `seasons`. Une saison datée hérite du règlement
      de sa période (`DatedSeason`, `discipline.rs`) et ne porte que ce que son
      année change ; sur la frise elle reste dans la bande de sa période
      (stock-car : 2017–2025 ; monoplaces : une bande 2021 à elle, la saison
      actuelle n'ayant pas d'années). Choix et doutes :
      - **sourcé sur Wikipedia** (page de la saison et pages de course), pas sur
        le règlement officiel, injoignable ; le barème des 500 miles 2021
        (arrivée doublée, bonus de tours menés non, Fast Nine 9 à 1) est
        recoupé sur les totaux de 21 pilotes de la saison ;
      - **les distances sont les distances programmées** (tours × longueur du
        tour, ou les miles du nom de la course à Texas), pas les courues ;
        écarts de la source : Phoenix (513 km sur la page de mars, 499 sur celle
        de novembre : 499 pour les deux), le Daytona 500 (805 km, l'infobox dit
        800), Road America (4,014 ou 4,048 miles le tour : celui de l'infobox) ;
      - **le week-end du stock-car est la course seule** (huit courses sur 36
        avaient essais et qualification, la grille des autres tient à une
        formule de compétition, non reproduite) ; celui des monoplaces,
        qualification et course, sans séances libres ni durées (non sourcées) ;
      - **le plateau** : les voitures qui ont pris le départ de la moitié des
        courses au moins (38 et 25) ; une écurie est de plusieurs voitures, à la
        taille la plus fréquente (2), le reste en indépendantes ;
      - **un layout, un mot** (Oval, Road, Roval, Dirt) : le layout d'un mod se
        trouve par ses mots dans son **identifiant** ; son nom affiché n'est pas
        lu. Sur le Daytona de RT (`moto, motohist, nascar, sportscar,
        tri-oval`), la manche « Oval » trouve `tri-oval` et la manche « Road »,
        dont le layout est `sportscar`, court « à la place de » Road. Lire le
        nom affiché d'un layout (« Daytona Road Course ») est un chantier de
        l'assistant, pas fait ;
      - **`mod_names` est livré vide** : aucune entrée ne répond à « le créateur
        le dit lui-même ». `vrc_alabama` dit « Alabama track » (jamais Barber),
        `vrc_california` et `vrc_southstar` ne disent que leur ville et leurs
        coordonnées ; la boutique VRC n'a rien non plus, le site du créateur est
        refusé par la politique de l'organisation. Alabama = Barber ne vient que
        de sites tiers. Pour l'ajouter : `"Barber Motorsports Park": [{ "name":
        "Alabama Racing Course", "creator": "VRC", "source": "<page où VRC le
        dit>" }]` ;
      - **la Hyperion 2020 n'est pas rangée en stock-car** : ses tags à elle
        sont `fwd, race, manual, united states, cup, RSS` ; la règle du
        catalogue (`class-catalog.json`) donne `cup` à `one_make_cup`, et
        `stock_car` ne lit que `nascar`, `stock car`, `stockcar`, `arca`. Il
        faudrait un `car_ids` ou une règle de nom pour `stock_car`, avec
        priorité sur `cup` (SPEC-classes) ; la saison la propose quand même en
        tête (voiture conseillée), l'ajustement de classe ne la retient pas ;
      - **les layouts d'ovale** : seul le `ui_track.json` du layout `tri-oval`
        du Daytona RT porte `oval` ; `track_ui_path` (`uijson.rs`) ne retient qu'un `ui_track.json` par
        circuit, le premier trouvé (lu seulement là : le chemin des tags n'a
        pas été suivi plus loin), donc le circuit est `#circuit` et jamais
        `#oval` : une déduction de Pit Box autant que du mod. Les
        deux disciplines acceptent `#circuit`, rien n'est exclu ;
      - **à factoriser** : `DatedSeason` et `world_season_ruleset` (Groupe C
        monde) font la même chose, deux fois. Un mécanisme commun demande de
        toucher aux formats du monde : plus tard, quand une troisième discipline
        en a besoin ;
      - **les noms de saison** n'ont de clé qu'en `fr` et `en` : `it`, `de`,
        `es`, `pt` n'ont aucun sous-arbre `disciplines` (tous les noms de
        saison y retombent sur l'anglais).
      **Restent** :
      - **l'essai en jeu du départ lancé et des neutralisations** : des IA
        tenues en file à vitesse égale (`physics.setAITopSpeed`,
        `setAISplineOffset`), puis relâchées ensemble ; le faux départ au
        feu vert ; le banc Lua (`npm run test:lua`) ne prouve que les
        décisions de l'app, pas ce que le jeu en fait. À vérifier
        d'abord : que `lapCount` du premier reste à 0 quand il franchit la
        ligne juste après le départ arrêté du jeu (sinon le feu vert tombe
        aussitôt) ; les temps de conduite (DISC§6.2) comptent encore le tour
        de formation, les fenêtres d'arrêt non ; **la voiture de sécurité**
        (DISC§6.4) par la même mécanique : la file qui se forme derrière le
        premier (les IA à la traîne remontent à +40 km/h au plus : la file
        est-elle formée au vert ?), un retardé qui fait le tour pour
        rejoindre la fin de la file, une voiture arrêtée que l'IA d'AC
        dégage d'elle-même avant 10 s (alors jamais de sortie), le bouton
        « Call the safety car » dans la fenêtre de l'app ; depuis le
        2026-12-30, **la relâche de toutes les IA** (à Imola elles semblaient
        encore rouler lentement : seules celles de la file étaient relâchées,
        à 1 000 km/h au lieu du 1e9 documenté), la vitesse mesurée, la
        virtuelle, l'IA coincée qui abandonne ;
      - **une manche de l'éliminatoire** qui change de nombre de courses
        avec le calendrier : la part transposée est arrondie, à vérifier sur
        de vrais calendriers courts.
      Voiture de sécurité (2026-12-09, DISC§6.4), sur la branche
      `claude/disciplines-voiture-securite-739944` : `Judged::safety_car` et
      sa variante dans les paramètres (`safety_car_pits_closed`,
      `safety_car_lapped`), posée sur chaque règlement livré qui l'a ; dans
      l'app, la neutralisation d'étape devient une sortie de la voiture de
      sécurité (événement `safety_car`, raison `stage`). Choix et doutes :
      - **à sourcer** : les années où les retardés reprennent leur tour en
        Grand Prix (2007–2009, puis dès 2012, sources secondaires) ; en F2,
        F3, F4 et dans la série régionale (gardés à leur place) ; les stands
        fermés de la série nord-américaine (fermés) et du TA2 (ouverts) ; le
        Groupe C et les coupes de marque, laissés sans voiture de sécurité ;
      - **un choc fort** ne la fait sortir que s'il laisse la voiture
        arrêtée : la violence d'un choc ne se mesure pas sans ambiguïté ;
      - **les durées** : jusqu'à la piste dégagée, puis un tour entier ; deux
        tours après une étape ;
      - **la relance** ne juge plus le faux départ, même après une étape
        (avant, la neutralisation d'étape le jugeait) : un dépassement avant
        la ligne est jugé pendant la neutralisation, une fois par voiture ;
        le joueur en tête est jugé sur l'allure tenue depuis la sortie
        (la vitesse imposée, un dixième et 50 m de marge), pas sur l'écart à la voiture
        suivante, que la file n'a peut-être pas fini de combler ;
      - **les stands fermés** ne jugent que le joueur : l'app appelle
        elle-même les IA au stand (drive-through, arrêt obligatoire, relais).
      Préparer l'essai en jeu (2026-12-10) : `npm run referee:race` regroupe
      les 181 règlements et épreuves livrés en 45 profils (le même job pour
      l'app) et donne **8 essais qui voient chaque règle et ses variantes**
      (`docs/essais-championnats/`, avec le plan des essais), puis court une course
      simulée par profil (regardée et pilotée depuis 2026-12-14 sur le banc en
      direct, `npm run referee:live`, sur les vrais circuits du calendrier
      d'une saison depuis le même jour ; reste au banc la météo du jour de la
      manche, reportée). La première chronologie a trouvé deux écarts, corrigés
      (2026-12-10) : une fenêtre d'arrêt ouverte avant la fin du tour de
      formation appelait les IA au stand pendant ce tour ; une étape finie
      sous la voiture de sécurité était neutralisée à nouveau dès la relance
      (désormais close sous elle, comme dans la série réelle). Reste à voir
      en jeu : **des messages se recouvrent** au même instant — « Formation
      lap » sur l'allocation de carburant, « Green flag » sur « Jump start »
      et sous « Mandatory stop: window open », « Driving time » sur l'offre de
      Ctrl+H : `ac.setMessage` remplace-t-il le message affiché ou les
      enchaîne-t-il ?
      Les fenêtres en jeu (DISC§6.5, décidé le 2026-12-10) : **le lot du
      Super Touring est construit, rien n'est vu dans le jeu** — direction de
      course, qualification, championnat, panneau, arrêt obligatoire, et la
      fenêtre de réglages (`windows.lua` à côté du script, chargé par
      `require`) ; le job porte le championnat autour de la séance
      (`referee::Context` : nom, catégorie et points de chaque voiture avant
      le lancement, ce que paie chaque séance, `scoring::session_pay`).
      Le banc les dessine hors du jeu (`referee-game.lua` enregistre
      rectangles et texte DirectWrite) et l'aperçu les montre où la
      disposition par défaut les pose. **À vérifier au premier essai** : que
      `ac.getAppWindows` liste les fenêtres par leur `NAME` (`.title`) et
      `.name` pour `ac.accessAppWindow`, comme CMRT s'en sert ; que
      `setVisible`, `move` et `resize` (SDK, `lib_accessappwindow.lua`)
      agissent sur une fenêtre `FIXED_SIZE` ; l'unité de taille de
      `ui.dwriteDrawText` (CMRT multiplie ses pixels par 4/3 : on passe des
      pixels, à recaler si le texte sort trop petit) ; les polices Segoe UI et
      Consolas, celles de Windows ; le fond à 86 % sur la piste. Reste :
      la radio et l'époque de chaque règlement, les pilotes, le DRS ; l'allure et
      l'alerte sont construites (2026-12-14, l'allure vue en jeu) — le feu vert et
      le faux départ de la maquette sont dans la fenêtre d'alerte, pas dans
      celle d'allure, qui n'annonce pas les stands fermés ; le
      championnat ne s'ouvre que là où l'app est déjà liée (un règlement qui
      n'arbitre rien n'en a pas). L'identité de Pit Box retenue sur la maquette
      `pitbox-app-en-jeu.html`, plutôt que la fenêtre native de CSP. Ce que
      CMRT Complete HUD montre possible et dont on s'inspire, sans rien
      reprendre de son code : des fenêtres sans barre de titre ni fond
      (`FLAGS = NO_TITLE_BAR, NO_BACKGROUND, FIXED_SIZE`, `FADING`), dessinées
      par l'app ; une échelle commune et une par fenêtre, une disposition par
      défaut qui ouvre elle-même toutes les fenêtres (vu en jeu), posées
      par l'app elle-même (`ac.accessAppWindow` : `move`, `resize`,
      `setPinned`), gardées dans `ac.storage` ; une fenêtre de réglages. Sa
      bascule entre taille fixe et redimensionnable réécrit son
      `manifest.ini` : chez nous, le dossier de l'app est une jonction vers
      les données de Pit Box, à ne pas réécrire depuis le jeu. Pour ouvrir une
      fenêtre, le SDK de CSP donne `setVisible` sur l'accès à la fenêtre.
      **Bandeau de course, TV moderne, Race control et Championship à la
      demande** (2026-12-30, retours de l'essai F1 2026 à Imola ; vus sur le
      banc en direct, **pas en jeu**). À vérifier en jeu : les deux touches
      (`ac.ControlButton` avec Ctrl+Maj, jamais essayé), ce que rendent
      `ac.getTyresName` et `ac.getDriverTeam` sur de vrais mods, la fermeture
      de Race control laissée ouverte par une version d'avant. Les seuils
      d'époque du bandeau viennent du référentiel des HUD d'époque ; ceux du
      Tourisme, du GT et des prototypes sont à confirmer.
      L'inventaire des fenêtres, par mécanisme :
      - **allure** (départ lancé, voiture de sécurité, fin d'étape, voie des
        stands) : vitesse et écart en barres autour de l'allure et de 15 m, la
        ligne ; construite, restent les stands fermés ;
      - **qualification** : la règle de la séance en tête, et ce qui fait la
        grille selon le format — un tour (maquettée), meilleur tour, deuxième
        meilleur tour (Formules de promotion), temps du pilote au volant
        (qualification par pilote), groupes, qualification à deux étages, 105
        et 107 % ;
      - **stand** : la fenêtre d'arrêt (ouverte, fermée, ce qui reste), les
        arrêts faits et dus, le compte à rebours de l'arrêt minimal, ce que
        l'arrêt doit changer (pilote, pneus), le ravitaillement ou le
        changement de pneus interdits, l'allocation de carburant restante et
        les ravitaillements comptés, les deux gommes sèches à utiliser ;
      - **pilotes** : le temps au volant du pilote en cours et des autres
        (relais, minimum et maximum), l'offre de Ctrl+H ;
      - **direction de course** : la bannière de Pit Box à la place de celle
        de CSP, les avertissements des limites de piste (n sur m), les
        sanctions à purger (drive-through, stop-and-go, temps ajouté) ;
      - **DRS** : permis ou non, l'écart à la voiture devant, la règle
        d'une seconde que l'indicateur d'AC ignore ;
      - **classement en contexte** : les classes d'une course multiclasse,
        les points en jeu (étapes, tour mené), le championnat projeté ;
      - **panneau** (avant la radio) : la place, l'écart, les tours restants,
        l'appel au stand, montrés une fois par tour au passage devant les
        stands ; **radio** (après) : les mêmes nouvelles quand elles arrivent,
        en texte, à la voix en v2 (DISC§19). Chaque règlement doit dire ce
        que son époque donnait (panneau, radio, chrono en direct), à sourcer ;
      - **réglages** : l'échelle commune et celle de chaque fenêtre, la
        disposition par défaut du règlement, celle du joueur ; la disposition
        par défaut se choisit par discipline et par époque (DISC§6.5).
      Sport-prototypes historiques et endurance 2014–2016 (2026-12-09) :
      `data/sport-prototypes.json` (sept règlements, DISC§17) et le bloc
      `historic` de `data/prototypes.json` (DISC§12), sur la branche
      `claude/sport-prototypes-integration-94e944`. Faits : le titre des
      marques (`makes_title` : leur classement officiel et retenu, celui des
      pilotes non officiel ; la meilleure voiture d'une marque, même mécanisme
      que le Grand Prix 1958–1978) ; le multiplicateur décimal, porté par la
      manche ou par son épreuve, jamais appliqué aux qualifications ; le barème
      des voitures classées (`repeat_last_finishers`). Choix et doutes, dans
      les commentaires des deux fichiers :
      - **les départs** ne sont sourcés qu'aux 24 heures (en épi jusqu'en
        1969, arrêté en 1970, lancé dès 1971) ; chaque période prend le leur ;
        celui de la série nord-américaine n'est pas sourcé (lancé) ;
      - **une saison par période** donne les résultats retenus (1964, 1967,
        1970, 1973, 1980), et 1964 le coefficient par longueur (500 km ×1,3,
        1 000 km ×1,6, 24 h ×2) ; le résumé de 1967 n'a pas été relu en texte ;
      - **la série nord-américaine** prend 20-15-12… pour toute la période
        (1966–1967 donnaient 9-6-4-3-2-1) et compte tous les résultats ;
      - **les noms** suivent DISC§2 : « sport 5 litres 1970–1971 » et
        « Groupe 7 nord-américain 1966–1974 », pas de nom de modèle ni de série ;
      - **les voitures** : la GT40 livrée est le châssis de 1968–1969, pas de
        1966–1967 ; la `lotus_evora_gte` est la voiture de route et la 911
        RSR 2017 hors période, non conseillées ;
      - **pas d'éditeur** du multiplicateur d'une épreuve ni d'interface pour
        un 2014–2016 à deux LMP1 (hybrides ou non) : une seule classe LMP1.
      **Restent** : l'essai en jeu d'une manche multiclasse historique
      (division donnée à la main) et d'une manche des 24 heures 2014–2016.
      Karting (2026-12-09) : `data/karting.json` (trois règlements,
      DISC§18), sur la branche `claude/karting-discipline-integration-7c5f6a`.
      Faits : la rencontre des groupes (`against` sur une manche), le
      barème propre aux manches et le classement intermédiaire qui marque
      (`heats` du règlement, `heats.rs`), les super manches et préfinales
      (`part`), le repêchage et la finale alternée, le tirage d'office des
      courses sans le joueur (`simulate_ahead` de `championship/results.rs`),
      qui vaut aussi pour les manches de la Formule 4. Choix et doutes, dans
      les commentaires de `karting.json` :
      - **le plateau** reste celui des stands du circuit : quatre groupes et
        24 qualifiés en international, 10 + 10 + 4 en monotype, au lieu des
        groupes de 18 et des 36 finalistes réels ;
      - **une voiture absente d'une manche** prend la place après le dernier
        (les sources : le dernier moins 1, moins 5 disqualifiée) ;
      - **les longueurs** sont en tours, pour une piste d'environ 1,2 km.
      **Restent** : l'essai en jeu d'une manche complète (deux jours, une
      dizaine de lancements), le tableau du classement intermédiaire à
      l'écran de la manche (on ne voit que ses points au championnat), et un
      éditeur des barèmes de manche dans un règlement à soi (le champ
      `heats` survit à la copie, mais ne se règle pas à l'écran).
      Pas faits du lot 6 : « Revoir » (le replay placé sur l'incident),
      « Sans suite » (il faudrait garder la décision), le lien vers la fiche
      du règlement, et les pénalités de qualification (limites de piste :
      tour annulé) ; la
      longueur de course en fraction de la distance de référence (il faut la
      longueur du circuit au lancement et à la validation) ; et l'essai en
      jeu d'une qualification seule : le `race_out.json` écrit quand on
      quitte avant la course porte-t-il bien la qualification ? Fermer le jeu
      à la place du joueur attend la réponse, et l'app CSP.
      Lot 4 (lot 6 du connecteur, MCP§9) fait : `list_rulesets` rend tout
      ce qu'un règlement porte (sources seulement pour la saison demandée,
      `season`), le brouillon prend `apply_recommended` et `discipline`, la
      validation signale un règlement fait main là où une saison livrée
      correspond, consignes et prompt « championnat historique » à jour.
      Manquent au connecteur : le texte de la fiche (il vit dans les locales
      du front, que le backend ne lit pas) et les prérequis (ils viennent avec
      le lot de l'app CSP).
      Pièges et mesures déjà acquis :
      - un import `.champ` ne reprend jamais un règlement livré : un barème
        9-6-4-3-2-1 tomberait sur une saison qui apporte ses résultats retenus ;
      - le point du meilleur tour comptait pour les constructeurs en
        2019–2024 : le brouillon disait l'inverse, le code compte comme le réel ;
      - l'accès à la physique, l'essence et les gommes du départ (première
        capture du test n° 1, 2026-12-05) :
        `essais-championnats/csp-en-jeu.md`.
        **Restent à confirmer au premier lot de l'app**, qui est fait pour ça :
        roues hors piste qui montent à la coupe, DRS bloqué pour tous pendant
        une interdiction, carburant et composé qui changent à l'arrêt, contacts
        enregistrés. Référence de l'API :
        `<racine AC>/extension/internal/lua-sdk/ac_apps/lib.lua`. Une sanction
        en course se juge par Pit Box, joueur compris (`physics.setCarPenalty`
        affichait la bannière du jeu : retiré le 2026-12-30) ; pour une
        IA, `physics.setAIPitStopRequest`, ou un temps ajouté au retour.
        `physics.allowCarDRS` est marqué obsolète au profit de
        `physics.setCarDRS` ;
      - tests en jeu restant, hors ligne, contenu Kunos (SF15-T à Monza),
        résultat et replay gardés : DRS sans app (s'ouvre-t-il à toute
        distance, les IA l'utilisent-elles ?) ; voie des stands sans limiteur
        (sanction ? limiteur automatique ?) ; couvertures (température au
        premier virage avec et sans) ; arrêt au stand (le fichier de résultat
        porte-t-il l'arrêt, les pneus, le carburant ?) ;
      - les mods regardés pour savoir ce qui est faisable : RARE (DRS à la
        seconde pour joueur et IA, CSP 0.1.79 ; course seule hors ligne, donc
        inutilisable pour un lancement essais + qualification + course), ACRL
        DRS (n'empêche pas d'ouvrir), une app DRS et aéro active sur Patreon
        (jusqu'à CSP 0.2.11, à examiner), Real Penalty (serveur) ;
      - les pénalités d'AC : ralentissement après une coupe (vitesse exacte
        variable selon les témoignages), faux départ renvoyé au stand
        (~17 s rapportées) ou drive-through. La vitesse dans la voie des
        stands n'est sanctionnée qu'en ligne (option serveur de CSP) ;
      - une qualification seule dans un lancement n'existe pas dans le Quick
        Drive (DISC§9.2) : à établir au lot du format à deux qualifications ;
      - à sourcer : couvertures en 1985 (sources secondaires), fin des pneus
        rainurés, pneus de départ de Q3, longueur de référence avant 1958,
        nombre de courses de 2027, seuil de classement d'une voiture qui n'a
        pas fini (DISC§4.3) ;
      - le bloc Incidents est à regarder à l'écran après une première manche ;
      - GT mondial 1997 et 1998 livrés (2026-12-19, variante
        `gt_world_gt1`, DISC§11.4). Restent sans source : pour 1997, le
        règlement sportif (essais, durées des séances, départ — lancé par la
        règle de la série —, voiture de sécurité, brides, temps de conduite) ;
        pour 1998, rien d'essentiel, mais les temps de conduite (55 % de la
        distance d'affilée, deux tiers de la course) et les brides ne sont
        pas arbitrés, le modèle n'ayant ni part de distance ni bride par
        voiture. Manque de l'assistant vu en écrivant les tests : un tracé
        qui a changé depuis (Hockenheim long de 1997, Nürburgring d'avant
        2002) est « installé » dès qu'un circuit du même nom l'est, quelle
        que soit l'année de son layout — il ne sort jamais « à la place
        de … » ;
      - de, es, it et pt sans textes des disciplines : aucune clé
        `disciplines.*` ni `eras.*` (fiches, frise, noms de saison, règles
        non arbitrées), qui retombent sur l'anglais ; à traduire d'un bloc
        plutôt que clé par clé, pour ne pas mêler deux langues sur un écran ;
      - ce qui reste hors v1 et les règles repérées non traitées : le
        chantier « Disciplines et règlements — reste à faire » ci-dessous.

- [ ] **Saison à week-ends de formats différents (2026-12-14).** Évolution
      de l'assistant : des manches aux formats de week-end différents dans la
      même saison (sprint à deux courses et endurance), avec un classement
      général. **Fait en partie (2026-12-29)** : une manche réelle porte son
      propre week-end (`weekend` du calendrier, CHAMP§6.3), servi par les
      week-ends de sprint 2021 et 2026. Reste le mélange de formats au barème
      et aux engagés différents. Elle permettrait le classement général
      du GT européen 2016 (livré en deux saisons, DISC§11.4) et les autres
      séries du même genre ; une liste d'engagés par coupe est à prévoir avec.
      Restent aussi des saisons GT livrées : l'assistant à regarder à l'écran
      avec 1997, 1998, 2003 et 2016.

- [ ] **Horaires réels sans source (2026-12-30).** Recherche faite pour
      toutes les saisons livrées ; ces manches gardent des horaires typiques
      (CHAMP§6.3), à compléter si une source se trouve :
      - Grand Prix 1967 : Kyalami, Monaco, Mosport, Monza. 1991 : Phoenix,
        Interlagos, Mexico, Adélaïde (un seul site en donne l'heure, avec des
        décalages horaires faux : écarté). 1990 : les essais ;
      - Grand Prix 1962 : Zandvoort, Monaco, Spa, Aintree, Watkins Glen. 1970 :
        Jarama. 1975 : Buenos Aires, Interlagos, Monaco, Zolder, Watkins Glen.
        Zandvoort, Hockenheim et Watkins Glen 1970 et Kyalami 1975 n'ont qu'une
        source, qui ne dit pas si l'heure est celle prévue. 1986 : toutes sauf
        Monaco ; Detroit n'a que Racing Sports Cars. 1979 : Buenos Aires,
        Interlagos, Kyalami, Jarama. 1994 : Interlagos, Aida, Estoril, Suzuka,
        Adélaïde, et les essais. ChicaneF1 donne 14:00 à toutes les courses,
        Monaco compris : ce n'est pas une source ;
      - Groupe C 1989 : Suzuka, Dijon, Jarama, Donington, Mexico ;
      - GT mondial 1997 : Hockenheim, Helsinki, Nürburgring, Spa, A1-Ring,
        Mugello, Laguna Seca. 1998 : Oschersleben, Hockenheim, Dijon,
        Budapest, Suzuka. 2003 : Barcelone et Spa. Leurs essais et
        qualifications : aucun, sauf Laguna Seca 1998 ;
      - tourisme 1991, 1992, 1997, 1998 et 1999 : tout, sauf le Nürburgring du
        21 avril 1991.
      Pistes non lues : web.archive.org (sites officiels de l'époque, il refuse
      les lectures automatiques) et les journaux d'époque, à ouvrir à la main.

- [ ] **Disciplines et règlements — reste à faire (2026-12-09).** Ce que
      la v1 laisse de côté, une case par point ; la spec (DISC§19) n'en
      garde que la liste. Hors v1 :
      - [ ] **Neutralisation : ce qui reste à sourcer** (DISC§6.4) : la
            vitesse du GT 2016 (sa présentation aux équipes pèse plus de
            10 Mo, non lue), le fonctionnement de celle de F2 2015–2016 et de
            F3 2016–2018 ; les règlements du championnat
            du monde de 2015, 2016 et 2024 et le règlement 2025 de la série
            européenne (introuvables en ligne : la presse et les années
            voisines en tiennent lieu). L'arrêt d'urgence quand l'entrée est
            fermée, et l'entrée réservée aux pneus sous la virtuelle de F2 et
            F3 : à juger un jour, si ça manque.
      - [ ] **Hyperpole des prototypes** (qualification éliminatoire et ses
            pilotes imposés) : le Grand Prix a la sienne (DISC§9.4), le
            format des prototypes (deux parties, un pilote imposé) reste à
            écrire ; en v1, une seule qualification.
      - [ ] **Qualification sur un tour, Grand Prix 2003–2005** (faite,
            DISC§9.5) : **à voir en jeu**, et trois points sans source — les
            heures des deux séances de 2003, la première manche de 2004
            (dernière course de 2003 ou classement final de 2003, les textes
            se contredisent), la voiture à un seul temps au cumul de 2005.
      - [ ] **Pneus de départ imposés aux qualifiés de Q3** (Grand Prix,
            années à sourcer).
      - [ ] **Choix « Règles de course » pour une session isolée** : la partie
            sportive d'un règlement, sans points.
      - [ ] **Grille proposée** : son entrée à part, plus bas (« Grille
            proposée — plus tard, hors v1 »).
      - [ ] **Les époques et séries laissées de côté** : le paragraphe « Plus
            tard » des Formules de promotion (DISC§14) et la sous-section
            « Plus tard dans la discipline » des Sport-prototypes historiques
            (DISC§17). Les autres disciplines n'ont pas encore la leur : à
            écrire dans la spec de chacune, pas ici.
      Règles repérées, non encore traitées :
      - [ ] **Drapeaux jaunes : dépassement interdit** — toutes ; app Pit Box,
            à évaluer (le juge des dépassements de la voiture de sécurité,
            DISC§6.4, en est la base).
      - [ ] **Drapeaux bleus : céder le passage** — toutes ; app Pit Box ou
            jugement du joueur.
      - [ ] **Composants de pneus imposés, deux composants en course, trains
            limités** — Grand Prix, GT ; app Pit Box.
      - [ ] **Moteurs et boîtes en nombre limité, pénalités de grille** —
            Grand Prix ; ignoré : pas d'usure mécanique suivie d'une course à
            l'autre.
      - [ ] **Parc fermé entre qualification et course** — Grand Prix ; à
            évaluer.
      - [ ] **Règle des 107 % en qualification** — réglage Pit Box, à la
            construction de la grille : déjà faite en Grand Prix (DISC§9.3)
            et en Tourisme 1996 (105 %) ; reste la limite des 102 % du
            karting international, ignorée en v1 (DISC§18.5).

- [ ] **Correction du classement (2026-12-13).** Document de travail :
      `docs/SPEC-classes.md`, validé le 2026-12-13 (ses décisions sont en
      fin de document). Les classes de règlement du lot 5 des championnats
      (`car_classes`, tags et familles) passent sur le catalogue à l'étape 7. Classer contre un catalogue fermé de classes réelles plutôt que contre la bibliothèque,
      qui n'est qu'un échantillon ; la grille proposée l'attend. Mesuré sur
      la bibliothèque de référence (432 voitures, 191 circuits, connecteur) :
      des sorties de règle qu'aucune famille ne prend (`openwheeler`, `gt`,
      `f1`, les catégories Kunos vintage), `#GTE-GT3` qui mêle GT3 et GTE,
      les GT1 sans famille, `#circuit` posé sur des touge et des freeroam ;
      dans les données des règlements, la classe Hypercar accepte `lmgtp` et
      la classe GTE Pro accepte `gte-gt3`.
      **Étape 2 faite** (2026-12-13) : le catalogue des classes en table
      livrée, `src-tauri/rules/class-catalog.json` (ids, famille, période
      sourcée, preuves et leurs gardes, traits), ses types dans
      `crates/catalog/src/classes.rs`, libellés `carClasses.<id>` en fr et
      en. Les contrôles de la section 9.1 de SPEC-classes sont
      des tests de la crate ; celui des sorties de règle tient la liste des
      écarts actuels (`KNOWN_GAPS` : `gt`, `imsa gto`, `jdm`,
      `openwheeler`, `truck`, `utility`, `vintage`, `vintage gt`,
      `vintage racecar`, `wsc60`), qui ne peut que rétrécir. Pas encore de
      surcouche : elle viendra avec les classes créées par le joueur. Les
      sorties des règles de circuit ne sont pas contrôlées (types de
      circuit : étape 6).
      **Étape 3 faite** (2026-12-13) : chaque voiture reçoit sa classe
      (`car_classes.rs`, moteur dans `classes.rs`), rangée à côté de la
      catégorie dans deux colonnes neuves, `mods.class_id` (affichée) et
      `mods.class_auto` (calculée) ; `category` et `category_user` ne
      changent pas de sens, la catégorie forcée se lit à travers les
      preuves. `ENGINE_VERSION` 11 calcule les classes de la bibliothèque
      au démarrage. `KNOWN_GAPS` vidé : traits déclarés, `openwheeler` →
      `open wheeler`, `auriel-90` produit `gto_north_america`, règles neuves
      pour la Huracán ST et la F1 GTR, `pitbox.car-merge.vintage-gt` retirée
      (sa sortie n'est ni classe, ni trait, ni tag de famille ; le test du
      manifeste des copies d'avant la surcouche la nomme). Les familles
      lisent la classe (`class_family`) en plus des tags, jamais Classic.
      Corrigé dans le catalogue en écrivant : `hypercar` comme preuve de
      voiture de course, `458challenge` de même, `lmp1` jusqu'en 2020 (les
      MP-H RSS de 2025 portent `lmp1` et `lmdh`), la coupe de marque en tête
      de l'ordre ; puis, à la relecture du relevé : `touring` sur une
      voiture de course de 1993 à 2000 prouve Super Touring (les VRC ERC),
      `90s touring` ne prouve rien avant 1993, « Group A » / « Gr.A » dans
      le nom mène à Group A, et les tags `gt1` à `gt4` ont la garde de type ;
      enfin `touring` sur une voiture de course de 1982 à 1992 prouve Group A
      (la 190E EVO II), et un tag `race` sans tag `street` passe la garde de
      type (les Evora GTC et GX, street dans leur fichier ; la X-Bow R, taguée
      des deux, reste une voiture de route). Après le relevé sur la vraie
      bibliothèque (432 voitures, 63 sans classe) : les voitures Kunos se
      prouvent par leur id (GT40, 330 P4, 908 LH, 917 K, 917/30, 935/78,
      911 Carrera RSR, Alfa GTA, 718 RS 60), une classe des voitures de sport
      de 1953 à 1961 (`sports_car_historic`), le Groupe 2 dès 1959 (sa
      source), et une voiture de course n'entre plus dans une classe de route
      (sauf les hypercars de piste ; un type inconnu y entre). `ENGINE_VERSION`
      12 reclasse les bibliothèques classées par la version 11.
      Relevé de la bibliothèque : 82 voitures sans catégorie avant, 64 sans
      classe après.
      **Pas fait, à reprendre :**
      - ~~la déduction « à confirmer »~~ : faite (voir « Nettoyage des
        règles » plus bas) ;
      - **pour l'étape 5** : quand l'affichage passera de `category` à
        `class_id`, les filtres épinglés et les grilles ou sessions
        enregistrées qui mémorisent un tag (`#formula 1`) devront être
        traduits à la lecture ; et il faudra décider où s'écrit un choix
        forcé neuf (un id de classe, pas un tag) sans réinterpréter
        `category_user`. Le connecteur (MCP) n'expose pas encore la classe
        (`class_id`) : à faire avec l'étape 5 ;
      - la mise à jour du catalogue suit le catalogue des classes
        (`CatalogTexts::classes`, 2026-12-13) mais ne le met pas au rapport
        et ne le restaure pas au retour en arrière (`shortcut:` dans
        `catalog_update.rs`) ;
      - la DBR1, un mod, se prouve par « DBR1 » dans son nom.
      **Relevé v12 corrigé** (2026-12-14) : la Formula Abarth et l'Abarth 500
      Assetto Corse de Kunos par leur id (`formula_tier4`, `one_make_cup`),
      « Formula Americas » (RSS) et « Formula Alpha » (VRC) par le nom, la
      Legends Car en `stock_car_short_oval` (DISC§16.1 la nomme) ; la Spec
      Racer Ford reste sans classe, aucune discipline ne la court.
      **Étape 4 faite** (2026-12-14) : les tests de `car_classes.rs`, un par
      piège du §1 (GT3 RS de route, 458 GT2, LMGTP de 2003, Huracán ST, les
      GT1 par le nom, `openwheeler`, `#GTE-GT3`) et un par voiture du relevé
      v12, tiennent lieu de corpus ; les cas du §1 qui touchent les
      règlements (Hypercar et `lmgtp`, GTE Pro et `gte-gt3`) et les circuits
      s'écrivent avec les étapes 7 et 6.
      **Étape 5 faite** (2026-12-14) : les écrans lisent `class_id` (filtre,
      colonne, fiche, panneau de groupe, champ de tags, adversaires,
      connecteur) ; le choix forcé s'écrit dans `category_user.class_forced` ;
      les filtres épinglés, « masqués par défaut » et les presets de grille
      qui retenaient un tag `#` le relisent en classe par les alias
      (`get_class_aliases`), sans rien réécrire. À savoir : un tag d'un ancien
      choix sans classe du catalogue (`#hot_rods`) redevient un filtre de tag,
      pas une classe du joueur ; le champ de recherche d'une carte lit l'id de
      la classe (pas son nom traduit) ; la proposition « famille » du
      connecteur écrit encore un `forced` pour une voiture (à reprendre à
      l'étape 8). Observation hors périmètre : les Formula RSS 2/3/4 portent
      le tag `gp`, qui prouve `grand_prix`. Les traductions it/de/es/pt des
      nouvelles clés restent à faire (le repli est l'anglais).
      **Étape 6 faite** (2026-12-14) : `circuit` ne s'écrit plus sur un circuit
      qui porte un type d'exclusion sans qu'un nom de layout le dise ; niveau
      International / National / Club (colonne `mods.track_level`, moteur 13)
      en sous-titre de fiche, colonne et filtre ; seuils et mesures au §10 de
      `SPEC-classes.md`. Les places au stand ne prouvent pas un circuit
      (mesuré). Un circuit dont l'auteur écrit la même longueur partout est
      classé Club.
      **Étape 7 faite** (2026-12-14) : `car_classes` des règlements livrés et
      `fits.json` désignent des classes du catalogue (champ `classes`, bornes
      d'années, `tags` en précision) ; contrôle « toute classe désignée
      existe » ; niveau minimal International pour le Grand Prix ; ±15 % de
      kg/ch préféré dans la classe du joueur au tirage de l'écran de
      lancement et de l'assistant. Hors fait : cylindrée et « même modèle »
      (pas de donnée / pas de besoin), éditeur de règlement qui ne sait pas
      désigner une classe du catalogue, ±15 % dans le générateur Rust.
      **Étape 8 faite** (2026-12-14) : `category` et `category_auto` ne sont
      plus calculées, écrites ni lues pour une voiture ; `category_user.forced`
      copié une fois dans `class_forced` (`migrate()`, idempotent) ; la
      correction `family` du connecteur devient `class`. Les colonnes restent
      dans la base (pas de `DROP`). Revues, `npm run verify` et push faits.
      **Relevé v13 corrigé** (2026-12-14) : plus de niveau sans type ni sous un
      type d'exclusion, même posé par le joueur (`ENGINE_VERSION` 14) ; le
      niveau minimal ne touche pas un circuit d'un calendrier réel livré
      (`recognizedCircuits`) ; « free to roam » devient `freeroam`
      (RealMonaco n'est pas un circuit). Long Beach et Toronto, nommés par aucun
      calendrier livré, restent soumis au niveau.
      **Voitures sans classe, suite** (2026-12-14) : 49 avant ; classes neuves
      (rallye groupe B et A, track day, drift, voitures courantes), Cobra par
      son id, Caterham de course et Spec Racer Ford en coupe de marque
      (`SPEC-classes.md`). Restent sans classe à dessein le TT RS VLN et les
      MR-S DDM ; les autres, des voitures de route, sont déduites « à
      confirmer » (lot suivant) quand leur puissance et leur poids sont connus.
      **Nettoyage des règles et explication des classes** (2026-12-15, branche
      `claude/nettoyage-regles`) : 52 fusions de tags de voiture retirées
      après transfert de leurs synonymes aux alias des classes et aux
      familles (un test prouve qu'aucune voiture ne change de classe, de type
      ni de famille), huit règles de nom devenues mots du nom des classes,
      le champ `class` du fichier comme preuve, `gt500` qui ne range plus
      une classe `gt2` ; tags de voiture normalisés à l'affichage et dans le
      filtre ; onglet Classes en lecture seule et « Pourquoi cette classe ? »
      sur la fiche ; déduction « à confirmer » (seuils mesurés, §6 de
      `SPEC-classes.md`) ; « marque inconnue » au lieu d'un studio ou d'un
      pack ; famille Everyday. Relevé sur la bibliothèque de référence : 32
      voitures sans classe avant, 11 après ; 39 voitures passent de la marque
      d'un studio à « marque inconnue ». **Écarts assumés** : `cup`,
      `tuned` et `traffic` restent des règles de nom (tag simple) pour ne
      pas perdre leur famille ; la règle `class.gt2` est gardée (aucun mod
      réel ne porte ce champ : elle ne se vérifie pas) ; les traductions
      it, de, es et pt des clés nouvelles restent à faire ; la famille
      Everyday réutilise la silhouette de `Street`, pas un dessin à elle.
      **Restes de l'étape 7 à ne pas oublier** : les restrictions par
      cylindrée et « même modèle » ne sont pas faites (Sport-prototypes
      historiques et Coupe de marque restent sans elles : une voiture de la
      bonne classe y entre sans que sa cylindrée ou son modèle soit
      vérifié) ; le ±15 % de kg/ch manque au générateur Rust (celui du
      connecteur) ; `/ponytail-review` n'a pas été passé sur les étapes 5 et
      6 ; les traductions it, de, es et pt des clés nouvelles sont à faire.
      **Suite du nettoyage des classes** (2026-12-19, d'après un relevé :
      21 voitures à classe déduite, 11 sans classe) : une classe déduite ne
      donne plus sa famille ni ne compte sous sa classe (entrée « À
      confirmer » du filtre Classe et de l'onglet Classes) ; confirmation en
      masse ; `road_tuned` déduit d'une puissance par tonne au-dessus de
      son époque ; le tag `race` ne ferme plus une classe de route ;
      « Voir la règle » sous « Pourquoi cette classe ? » ; ligne « sans
      classe » avec son lien ; le sélecteur d'adversaires signale « à
      confirmer ». **Reste** : les puissances données en `whp`
      (Citroën C15, ABflug S900) et le format `133bhp/6000rpm` (3
      Caterham Super 7) ne se lisent pas, donc ces voitures restent sans
      classe — à décider : une conversion whp→bhp pour la déduction seule ;
      un plafond « préparée » mesuré sur peu de voitures, qui rangerait en
      `road_tuned` une exotique des années 1990 (F40, F50) tant qu'elle
      n'est pas confirmée.

- [ ] **Grille proposée — plus tard, hors v1 (2026-12-08).** Validée, mais
      après la v1. Elle dépend de familles et de catégories justes dans la
      bibliothèque : les mods mal classés seront corrigés d'abord, en
      commençant par les plus répandus (VRC, RSS), avec les lots de
      corrections du connecteur IA (lot 5 du MCP). À l'application d'un
      règlement, Pit Box propose « Composer la grille avec tes voitures ? ».
      Il cherche dans la bibliothèque les voitures qui correspondent à la
      discipline, aux classes et aux années du règlement (familles et
      catégories de la taxonomie), répartit les engagés par classe, choisit
      des livrées différentes en préférant celles de la saison, puis montre
      le résultat et ce qui manque (« 18 voitures, 3 modèles, une voiture
      d'usine non installée »). Le joueur accepte, modifie ou refuse. À
      vérifier dans le code avant de commencer : ce que le générateur
      d'engagés des championnats sait déjà faire, et la logique que le
      connecteur IA utilise pour composer une grille.

- [ ] **Arbitrage en piste (2026-12-30).** La revue des championnats est
      **terminée** (lots 1 à 9, fusionnés dans `main`) ; il ne reste que ce
      lot, relevé sur un sprint réel couru à Imola :
      - les limites de piste sont comptées en rafales : 18 sorties notées pour
        environ 6 (six en 0,5 s, huit en 1 s, certaines de quelques
        millisecondes), donc +75 s au lieu d'environ 15 s ;
      - des fichiers de livrée (`LCD.dds`, `outline.png`) sont réécrits juste
        avant le départ ; quand l'un est un hardlink, sa copie en bibliothèque
        change aussi. Origine probable : Content Manager, dont le journal note
        son étape `CarRaceTextures` au même instant. **Non prouvé**.

      **À voir en jeu**, laissé par la revue : l'état « en piste » et l'écran de
      retour avec la frise des séances ; un lest au-delà de 100 sur un
      adversaire. **Laissé** : `grid.rs` à découper.
      **Hors périmètre, à ne pas corriger en passant** : les six premières
      manches de 2005, l'Hyperpole, les week-ends mixtes du GT 2016.
- [ ] **Refonte des écrans de championnat (2026-12-11).** Instruction :
      `docs/LOT-refonte-championnats.md`, maquette
      `docs/maquettes/pitbox-championnats-refonte.html` (UX seulement).
      **Fait** : l'audit (app de dev parcourue, code et CHAMP§14 relus), la
      spec en sept lots, la maquette. **Lot 1** (2026-12-11, branche
      `claude/refonte-championnats`) : les trois temps, règle écrite au
      CHAMP§3.2 ; le verrou dans la crate (`lock.rs`) et à l'enregistrement
      (règlement, format de saison, forme d'une manche qui a un résultat,
      retrait d'une telle manche ou d'un engagé qui a couru ; retour au
      brouillon sans résultat, simulé compris ; l'état stocké gardé par un
      enregistrement) ; à l'écran, les onglets selon le temps et ouverture sur
      le premier, « Plateau », « Réglages » en dernier, la pastille du temps,
      Préparation et « Démarrer la saison », les champs figés en lecture seule
      avec leur raison (`Frozen.svelte`). Pas vu dans l'app : une autre
      instance tenait le port 1420.
      **Lot 2** (même branche) : le verrou étendu (date et circuit d'une
      manche entamée, durée d'une séance courue d'où qu'elle vienne, tout
      sauf le récit d'une saison terminée ; une durée changée au-dessus d'une
      séance courue épingle l'ancienne sur elle, `keep_run_lengths`) ;
      recourir un départ, changer le format d'une manche entamée (effacement
      atomique), partir d'une séance plus tardive, départ passé, état du
      dernier lancement lu dans le journal (`championship/journal.rs`),
      « Revenir au jeu » (`launch::focus_game`) ; l'écran de manche du
      CHAMP§14.3 (frise, barre d'action à quatre états, résultats en onglets,
      dialogue « Format de la manche… », marque « en piste » sur le rail et
      la carte de la saison). Vu dans l'app sur BTCC R1 (frise, barre
      « suivante ») ; pas vu : les états en piste et interrompu, le bas de
      l'écran (le défilement n'a pas pu être piloté).
      **Lot 3** (même branche) : l'écran de retour reprend la frise en tête,
      les séances du lancement mises en avant, et la barre d'action en pied
      (CHAMP§14.4) ; « ce qui reste à courir » et les blocs des courses
      laissées disparaissent (`LeftRaces.svelte` supprimé, `left_races` retiré
      de la vue de retour). L'état de course d'une manche est partagé par les
      deux écrans (`roundPlay.svelte.ts`). Pas vu dans l'app : il faut un
      retour de jeu.
      **Lot 4** (même branche) : le plateau groupé par écurie, son bandeau
      (forme du plateau, qui marque, ajouts) et les écuries enregistrées à
      côté, groupées par saison (CHAMP§4, CHAMP§7) ; les colonnes par le menu
      des colonnes, gardées dans `library_columns.json` (clé `entries`). La
      forme **réelle** du plateau (combien d'usines, combien d'indépendants)
      attend les données du lot 5 : le bandeau dit la forme du plateau tel
      qu'il est.
      **Lot 5, commencé** : la saison réelle d'un règlement livré
      (`Ruleset.real` : week-end, plateau, calendrier, CHAMP§7), pour le Super
      Tourisme 1998 et 1999, sourcés (règlement des années 1990 sur
      1990sbtcc.com, tableaux des engagés et calendriers de Wikipédia ; les
      choix de lecture sont dans le `$comment` de `touring.json`). Le 1999
      reprend le week-end du règlement de la décennie, qu'aucune page ne
      décrit pour 1999 ; la fenêtre d'arrêt diverge entre les sources (15-70 %
      contre 15-75 %), le règlement gardé. Super Tourisme 1997 ajouté
      (2026-12-19) : une qualification par course, sourcée par le règlement
      (« From 1995 to 1997 »), qui tranche aussi 1995–1996 ; aucune page ne
      donne la longueur des courses ni l'ordre des quatre séances (écrites
      qualifications d'abord). Deux manques de l'assistant vus en testant
      1997, corrigés dans la foulée : un circuit installé sans le layout de la
      manche court « à la place de » ce layout, et « même époque » ne prend
      plus de voiture postérieure à la saison (CHAMP§14.1bis). **À décider** :
      préférer l'édition d'époque d'un circuit à celle qui porte le nom du
      layout (un même nom, un tracé différent selon l'époque).
      **Grand Prix 1967, 2000, 2004, 2005 et 2013 ajoutés** (2026-12-19,
      branche `claude/saisons-reelles-gp-1967-2013`, un commit par saison ;
      choix de lecture dans le `$comment` de `grand-prix.json`, règles dans
      DISC§9). Testés sur trois bibliothèques fabriquées (`wizardSeasons.test.ts` :
      contenu de base seul, une seule voiture de l'époque, tout installé), et
      un test de chargement contrôle dates et nombre de manches de tous les
      calendriers livrés. **Sourcé** : les cinq calendriers (Wikipédia), les
      plateaux de 2000 à 2013, les essais de 2000 (page du Grand Prix
      d'Australie), de 2004 et de 2005 (horaires du règlement sportif), les
      durées de 2013, les distances de 1967 (une par manche, au kilomètre).
      **Resté absent faute de source** : le week-end et le plateau de 1967 ;
      le texte FIA du
      minimum de 305 km pour 2000, 2004 et 2005 (le 305 est celui du conseil du
      règlement, vérifié sur la première course de chaque saison) ; le layout du
      circuit d'Indianapolis en 2004 et 2005 (la page lue ne nomme pas le road
      course, porté seulement en 2000) ; les tracés d'époque de Monaco,
      Zandvoort, Mosport et Watkins Glen en 1967 (pages qui ne les donnent que
      par leur longueur). Les troisièmes pilotes du vendredi 2004–2005 et les
      Formule 2 du Nürburgring 1967 sont écrits, pas modélisés.
      **Grand Prix 1962, 1970 et 1975 ajoutés** (2026-12-30), sur le modèle de
      1967, avec les voitures conseillées de ces quatre saisons, sans vrai nom
      de pilote ni d'écurie, comme les suivantes.
      **1997, 1979 et 1994 ajoutés** (2026-12-30), pas encore courus en jeu.
      1994 et 1997 n'ont pas de voiture conseillée : ni le contenu officiel ni
      un mod connu ici n'est de ces années.
      **2010 et 1986 ajoutés** (2026-12-30), 1986 avec ses 195 L d'essence par
      voiture (DISC§12.3), pas encore courus en jeu. Reste à voir en
      jeu : une IA appelée à purger juste avant ou pendant la voiture de
      sécurité s'arrête peut-être pour rien derrière elle ; elle est rappelée
      au vert.
      Piège payé : l'encart Wikipédia de Zandvoort 1970 dit 90 tours,
      la course en a fait 80 ; recouper les tours avec ceux du vainqueur.
      **Limites repérées, non corrigées** : un layout se porte par un mot
      (`Old`, `Bugatti`) et un mod qui dit l'époque dans son nom plutôt que
      dans son layout (« Spa 1967 », « Hockenheimring 2001 » à layout unique)
      sort « à la place de … » alors que c'est le bon tracé : même limite que
      l'édition d'époque ci-dessus ; la logique de remplacement n'est pas
      touchée. Les pages sources de 2005, 2013 et de la plupart de 2004 n'ont
      été lues qu'en partie (tableaux et résumés), d'où des cases à relire sur
      la page avant de s'y fier. Alias ajoutés pour les graphies qui
      circulent : A1-Ring et Red Bull Ring (dans les deux sens), Korea et
      Korean International Circuit, Mosport et Canadian Tire Motorsport Park,
      Magdalena Mixhuca et Hermanos Rodríguez. **Pas vu dans l'app** : la
      frise, le bandeau du plateau et les trois états des manches ne sont
      couverts que par les tests. **Reste** : les autres saisons,
      règlement par règlement (1976, 1986 et 2017 d'abord).
      **Lot 6** : l'assistant de création (CHAMP§14.1bis), à la place de la
      boîte qui ne demandait qu'un nom ; il lit le week-end, le plateau et le
      calendrier réels du lot 5. Choix d'implémentation : la durée estimée
      d'une distance prend 150 km/h pour toutes les disciplines (aucune
      vitesse moyenne sourcée) ; une distance devient des tours du tracé de
      chaque manche, lus dans son `ui_track.json`, ou des tours de 5 km quand
      la longueur porte une unité ou manque ; le milieu de la fourchette du
      règlement (55 km, 120 km) ; le multiplicateur de temps arrondi à
      l'entier. Le modèle n'a qu'un réglage pour l'usure **et** la
      consommation (`wear_follows_time`) : l'instruction en voulait deux, et
      ils ne suivent la durée que si le temps la suit. « Voir la fiche
      complète » déplie la fiche dans l'assistant : l'écran Règlements ne
      s'ouvre que par-dessus un championnat ouvert. Les voitures conseillées
      n'ont de lien que pour les voitures ; une manche dont le circuit n'est
      pas installé propose une recherche web (CHAMP§14.1bis). Pas vu à l'écran (le
      contenu de la fenêtre de développement n'est pas lisible par la prise
      de contrôle). Après l'essai d'une F1 2021 (2026-12-12) : la part ne
      règle plus que les courses ; essais et qualification ont leur choix,
      courts en tours du circuit de chaque manche (6 et 5 tours, arrondis aux
      5 min supérieures, plafonnés à la durée réelle). Choix
      d'implémentation : le tour se mesure à 150 km/h comme les distances ;
      les barres de l'étape prennent le tour moyen des manches prévues ; la
      durée d'une manche est écrite sur ses séances sans la marquer
      « format surchargé » (comme les distances) : changer ensuite le format
      de la saison la remet au format. Une course sans distance sourcée
      prend celle du conseil du règlement (305 km en Grand Prix) ; les durées
      réelles d'essais et de qualification ne sont sourcées nulle part hors
      Super Tourisme 1997–1999 et retombent sur celles du format.
      **Lot 7** : l'onglet **Saison**, accueil d'une saison lancée (CHAMP§14.2),
      et le calendrier en grille qui remplit la largeur, son glissé limité aux
      manches pas encore courues (CHAMP§5.7). Le tracé de la prochaine manche
      est lu dans la fiche du circuit à chaque ouverture de l'onglet.
      **Lot 8** (2026-12-12) : ce qui va avec la discipline, table livrée
      `data/fits.json` de la crate des championnats (circuits et layouts
      acceptés, familles et tags des voitures) ; le calendrier proposé n'y
      prend que des circuits acceptés et préfère moins de manches à un mauvais
      circuit ; la voiture du joueur se choisit dans une fenêtre
      (`OpponentPicker`) ; les adversaires dans l'étape Plateau, vivier compté
      avant la création ; écuries par discipline (assistant, panneau du
      plateau, fenêtre « Écuries… » avec recherche) ; météo fixe, tirée par
      manche (un plan généré « Pit Box · sec / variable / humide », enregistré
      une fois, posé sur chaque manche) ou réelle. Choix d'implémentation :
      `#drift` et `#drag` n'écartent qu'un layout (Barcelone, Brands Hatch,
      Tor Poznań les portent par un seul tracé) ; « famille et époque » =
      ±10 ans ; le tag `gp` est accepté en Grand Prix sans vérifier que ses 38
      voitures sont toutes des F1 ; un circuit sans catégorie n'est jamais
      proposé. Pas vu à l'écran. Corrections de l'étape Plateau
      (2026-12-12, Grand Prix 2021 avec la seule Formula Hybrid 2021) :
      « Même voiture » revient, chaque choix porte son compte, le défaut est
      le premier qui remplit les places, l'avertissement propose le choix
      qui répare ; en même voiture, les écuries se forment d'après le
      `team` du `ui_skin.json` (désormais lu), sinon le nom du dossier.
      Le joueur choisit sa livrée (tranché le 2026-12-12) : son écurie ouvre
      le plateau, les écuries suivantes dans les dossiers viennent après, en
      reprenant au début ; sur la Formula Hybrid 2021, une livrée Red Bull
      donne Mercedes, Ferrari, McLaren et Alpine, alors que la première livrée
      par défaut donnait cinq écuries fictives. Le défaut reste la première
      livrée.
      **Écarts assumés** : la météo
      et les conditions d'une séance courue ne sont pas tenues par le verrou
      du backend : l'écran fige au niveau du jour celles d'un jour entièrement
      couru quand on règle la manche, mais un jour à moitié couru ne se
      sépare pas, et un réglage de saison les atteint encore. « Revenir au
      jeu » n'a pas été essayé en jeu : Windows peut refuser le premier plan
      (la barre le dit alors). « Passer les essais » d'un départ fait d'essais
      seuls est un saut d'écran, non enregistré. « Voir le journal » de la
      barre interrompue n'existe pas (aucun écran de journal). La grille sous
      une qualification, dans les résultats de la manche, reste à faire. Un
      règlement **de l'utilisateur** en usage dans une saison lancée se
      modifie encore sur place, ce qui contourne le figé du règlement : à
      trancher (refuser sa modification comme sa suppression, ou laisser).
      **Lot 9** (2026-12-13, branche `claude/lot9-assistant-deuxieme-passe`) :
      l'assistant, deuxième passe (CHAMP§14.1bis, CHAMP§14.3). Frise des
      seules saisons datées, un règlement de plusieurs années en bande pleine
      (`years` ajouté aux règlements livrés concernés, lu `None` dans un
      ancien fichier), les règlements sans année sur leur ligne ; encadré
      d'époque branché sur `eras.<discipline>.<bande>.{title,story,cars,different}`,
      **aucun texte écrit** (rien ne s'affiche sans `story`). Plateau
      expliqué (plateau réel, classes, catégories, niveau et agressivité en
      curseurs à mots), manches modifiables, météo en trois cartes (tirage
      d'exemple par `weather_sample_skies`), météo héritée lisible sur la
      manche. Les phrases `championship.classAbout.<id>` sont écrites par
      Claude, à relire. Choix d'implémentation : décalage du niveau borné à
      70–100 ; suggestions d'une manche classées même pays, même époque,
      places suffisantes, déjà au calendrier ; une manche ajoutée tombe
      14 jours après la dernière ; heure de départ 8 h–20 h, air 5–40 °C.
      Le décalage des plages s'enregistre dans la saison (`category_shift`,
      0 par défaut) et la saison se lit avec ses plages décalées côté Rust
      (`season_ruleset`), d'où l'onglet Plateau et la catégorie d'un
      coéquipier ; son curseur est aussi dans l'onglet Réglages, en écart
      signé avec les plages dessous, et y déplace le niveau des pilotes IA.
      **Frise revue le 2026-12-14** (`LOT-refonte-championnats.md`,
      « Deuxième passe ») : temps compressé (une époque
      au moins quatre ans de large, une coupure de deux ans pour un trou de
      plus de trois), une seule rangée et une seule ligne d'étiquettes qui ne
      déborde pas de sa bande, noms courts (`disciplines.<d>.short.<variante>`,
      aucun pour les bandes de Stock car, que leurs années nomment), bande
      « Aujourd'hui » pour les règlements sans année, à la place de la ligne
      « Règlements d'aujourd'hui ». Pour que sa fiche dise vrai, un règlement
      sans année propose désormais les circuits installés les plus récents
      d'abord (avant : l'ordre de la bibliothèque). Choix d'implémentation :
      un espace d'un an avant « Aujourd'hui », large de six ; une étiquette
      trop longue pour sa bande s'abrège, son texte entier au survol ;
      it/de/es/pt gardent l'ancienne phrase d'en-tête et l'anglais pour les
      nouvelles clés.
      **Reste** : écrire les textes d'époque, dont `eras.<discipline>.today`
      (Théo) ; le tirage d'exemple montre des ciels sans températures ; rien
      vu à l'écran.
      **Lot 5, Grand Prix 2021** (2026-12-12) : week-end, plateau (dix
      écuries de deux) et calendrier de 22 manches sourcés ; une clé de
      source qui est une année ne vaut que pour cette saison. Essayé sur une
      vraie bibliothèque : 11 manches sur 22 trouvent leur circuit ; 4 sont
      installées sous un autre nom et manquées (« Spa », « Monaco 2020 »,
      « Jeddah 2024 - Saudi Arabian Grand Prix », « Hermanos Rodriguez
      1988 » : une année accolée ou un nom de trois lettres), 7 ne sont pas
      installées (Bakou, Paul Ricard, Sotchi, Istanbul, COTA, Lusail, Yas
      Marina). Construit dans la foulée : rapprochement par mots
      significatifs, alias livrés (`track_aliases.json` de la crate) et
      année lue dans le nom d'un circuit qui n'en a pas (« Monza 1966 ») ;
      la même bibliothèque trouve désormais 15 manches sur 22, les 7 restantes
      n'étant pas installées. Le layout d'un circuit trouvé, sans layout nommé par la source : le
      layout par défaut, sinon celui du Grand Prix, sinon le complet, sinon
      le premier (« grandprix » à Bahreïn, plus « endurance »). Reste : un
      layout de karting peut encore être pris pour une autre discipline quand
      le circuit n'a rien d'autre (« karting » à Tor Poznań, qui n'a que
      drift, karting et laser).
      **Lot 5, Grand Prix 2026** (2026-12-12) : la saison telle que courue
      (23 manches, Bahreïn couru à Sepang, onze écuries de deux avec
      Cadillac, Q3 de 13 minutes), sources sous `2026` ; alias ajoutés pour
      ses circuits (Melbourne, Montréal, Montmeló, Spielberg, Madrid,
      Singapour). **Décision** (LOT-refonte-championnats.md, section 8) :
      pas de circuits ni de voitures recommandés par Pit Box, aucun lien tenu
      à la main ; les saisons réelles se remplissent à la demande, pas
      d'avance.
      **Lot 5, suite** (2026-12-12) : Grand Prix 1990 et 1991 sourcés et
      testés ; les saisons réelles se signalent dans l'assistant (point plein
      et icône calendrier, décompte sur la tuile, « Calendrier réel <année> »
      dans la fiche et le récapitulatif). Une manche réelle peut porter sa
      propre longueur de course (`race_minutes` ou `race_km`), qui passe
      devant le week-end et lui donne l'épreuve de cette longueur. Le
      championnat du monde d'endurance par saison (DISC§12) : la structure
      est là (`world_seasons` de `prototypes.json`, vide ; ids
      `builtin-proto-world-<année>`, sources sous `world_<année>`), le
      reste pris au règlement `world`, qui reste livré. La saison
      2024 est sourcée (barèmes 6 h, 8 h, 1 812 km et 24 h, pole, calendrier
      de 8 manches chacune de sa longueur) et vue dans l'assistant : à la
      moitié, Le Mans court environ 12 h au barème des 24 h, le Qatar 906 km
      à celui des 1 812 km. Le plateau réel par
      classe de voitures est prêt (2026-12-13 : `real.field.classes`, CHAMP§7,
      et `real` sur les saisons Groupe C), pas vu à l'écran. Le plateau 2024
      est écrit (18 Hypercars, 18 LMGT3, catégorie des écuries par classe) et
      une voiture taguée « c2 » ou « group c2 » va en C2. Vu à
      l'écran : 18 Hypercar et 18 LMGT3 à l'étape plateau et au
      récapitulatif, « même époque » par défaut avec les GT3. La saison
      réelle Groupe C 1989 est écrite, 24 C1 et 11 C2 (six manches sur huit).
      L'assistant signale au calendrier les circuits qui ont moins de places
      que le plateau (35 voitures), sans le réduire.
      **Reste** : les autres années du
      Groupe C ; le barème propre à la C2 de 1989 (22-17-14…, plus 2 points
      dans les dix au général), donné par la section « Points system » mais
      pas suivi par les classements de la même page — pas construit ; la
      déduction par la famille ne joue jamais dans l'app (on lui passe la
      catégorie `#…`) : à décider.
      **Corrigé après l'essai** : une saison réelle créée garde la date réelle
      de chaque manche ; une longueur de tracé écrite avec son unité
      (« 13.626km ») compte pour les tours ; une arrivée après minuit dit
      « J+1 ». **Reste, données d'un mod** : le Jeddah installé déclare
      3 450 m pour un tracé de 6,1 km (mesuré sur sa ligne d'IA) ; ses tours
      en distance sont donc presque deux fois trop nombreux. Lire la longueur
      sur la ligne d'IA quand la déclaration s'en écarte serait le remède,
      pas fait.
      Choix d'implémentation : une course réelle donnée en minutes se compte
      en distance à 150 km/h, comme les autres durées estimées.
      Le championnat allemand 1991 et 1992 est sourcé et testé (1991 passe
      à 10 manches) ; pas vu à l'écran.
      **Reste** : les données du lot 5 pour les autres règlements, à la
      demande, et les essais en jeu. Quand le code commencera à y renvoyer, donner une étiquette
      au document dans `scripts/check-refs.mjs` et `docs/README.md`.
      **Ce qu'on ne retrouverait pas deux fois** : relevé dans l'app le
      2026-12-10 sur la saison BTCC — la bannière d'une manche d'Anglesey
      affichait « F1 1991 R09 Hockenheim — sec et chaud » : un plan météo
      enregistré, choisi en surcharge, qui porte le nom de la manche d'un autre
      championnat. Pas un bug, mais le nom trompe ; le choix d'un plan pourrait
      dire d'où il vient (lot 2). Le
      calendrier montrait trois cartes étroites sur un écran vide à 1400 px.
      Les règlements livrés n'ont ni durées réelles ni forme de plateau : c'est
      ce qui empêchait de répondre « combien d'usines, combien
      d'indépendants ».

- [ ] **Qualité des données pour l'assistant, avec le connecteur IA
      (MCP§) — pas commencé.** L'assistant de création ne propose que ce que
      la table de sa discipline reconnaît : un circuit sans catégorie, une
      voiture sans année ni famille n'y apparaissent jamais ou mal (relevé du
      2026-12-12 sur une vraie bibliothèque : 2 circuits sans catégorie, 10
      voitures sans année). Une session avec un assistant branché sur le
      connecteur liste ces mods et propose leur classement (catégorie, année,
      famille) ; l'utilisateur valide, comme pour les lots de corrections du
      classement (lot 5 du connecteur).
      **Les corrections vont dans la surcouche**, jamais dans le
      `ui_track.json` ni le `ui_car.json` du mod (lecture seule).
      **Deux sources à donner à l'assistant** (relevé du 2026-12-12) :
      - **la liste des circuits de Breathe** (« AC Tracks Listing », une
        feuille Google publique, la référence de la communauté) : une ligne
        par **nom de dossier** du circuit — la clé de nos mods installés,
        donc une correspondance exacte —, avec lien, pays, année, un code de
        type (H historique, E ePrix, T test, SC circuit urbain, R routes,
        FR freeroam), le nombre de layouts, et des onglets par genre : réels,
        fictifs, routes et rues, karting, rallye, rallycross,
        côtes / point-à-point / touge, ovales, ePrix. Beaucoup de liens sont
        morts, et **la feuille ne dit aucune licence** : bonne pour corriger
        sa propre bibliothèque ; la livrer dans Pit Box demande l'accord de
        Breathe (joignable par son Discord) ;
      - **la liste des circuits homologués par la FIA** (PDF officiel
        `circuits_fia<date>.pdf` sur fia.com, mis à jour plusieurs fois par
        an) : nom, pays, grade (1, 2, 3, 4, 6, plus des variantes comme 1T,
        2+1T, 3R), longueur du tour. Le grade 1 est le seul qui permet la
        Formule 1. Se rapproche d'un mod par le pays et la longueur du tour
        (`ui_track.json` la donne). Faits publics, sourcés et datés :
        livrable avec l'app comme une table de plus. Limite : seules les
        licences en cours ; les tracés historiques et les circuits fictifs
        n'y sont pas — pour une saison historique, c'est le calendrier réel
        sourcé qui fait le travail.
      **À savoir avant** : la table `fits.json` du lot 8 accepte `#oval`
      (monoplaces américaines, stock-car) et `#karting`, mais aucune de ces
      catégories n'existe dans la bibliothèque relevée le 2026-12-12 (on y
      trouve #circuit, #street, #rally, #drift, #a2b, #touge, #hillclimb,
      #freeroam, #test, #drag) : sans classement, le stock-car ne trouve que
      des routiers et le karting rien. C'est ce que la séance doit combler
      en premier, avec les onglets « Ovales » et « Kart » de Breathe.
      Idée à reprendre de Content Manager : ses catégories définies par un
      filtre (`tag:… & year>2017`) ; la table « ce qui va avec une
      discipline » pourrait s'écrire dans le format des règles de Pit Box
      (REGLES§), ajustable par l'utilisateur.

- [ ] **Championnats (2026-11-24).** Spec : `docs/SPEC-championnats.md`
      (CHAMP§), branche `championnats`, caché dans les builds livrés
      (`FEATURE_CHAMPIONSHIPS` de `features.ts`).
      **Fait** : la crate pure `src-tauri/crates/championship/` (modèle,
      formats de week-end, conditions héritées, règlements, classements,
      grilles, hiérarchie, validation, lecture des `.champ`), les neuf tables
      d'`overlay.sqlite`, le module `src-tauri/src/championship/` (bibliothèque
      vue par la validation, lancement d'une manche, retour du résultat par le
      journal des lancements, import d'un `.champ`, générateur, partie
      Championnats de l'archive `.pitbox`), et les écrans (liste, calendrier,
      manche, engagés, classement, bloc de l'écran de résultat). Les vingt
      `.champ` téléchargés se lisent tous (test `the_downloaded_corpus_reads`,
      `PITBOX_CHAMP_CORPUS` pointé sur le dossier ; hors du dépôt, ce sont les
      fichiers d'autres auteurs).
      Puis la musique (CHAMP§14.6) : quatre moments par championnat (saison,
      jour de course, résultat, titre), leurs défauts dans Réglages ›
      Musique, l'option « musique du circuit pendant les manches », et les
      suggestions de musique d'une archive (§16.10) — un indice (nom, tags,
      pistes, bande-son Steam, lien `https` du propriétaire) au lieu du chemin,
      pour la partie Préférences comme pour les championnats.
      **Reste** :
      - courir une vraie manche : rien n'a été lancé en jeu. À vérifier en
        particulier que CM garde l'ordre des adversaires d'une grille
        construite en mode Race (`start_position` + adversaires ordonnés) — c'est
        ce dont dépendent toutes les règles de grille autres que la qualification ;
      - regarder les écrans dans l'app (vérifiés à la compilation seulement) ;
      - les traductions it/de/es/pt des clés `championship.*` ;
      - l'index `surface` d'un `.champ` vers un état de piste : l'ordre de la
        liste de CM n'est pas établi, la valeur est gardée sans effet ;
      - le multiplicateur de temps d'un plan Pure (CHAMP§16), non testé ;
      - une grille fixe saisie à la main : la règle existe dans le modèle, pas
        encore son éditeur (on ne la choisit pas à l'écran).
      - dupliquer un championnat (CHAMP§3.1, 2026-12-01) : fait et testé
        côté Rust, bouton pas regardé à l'écran ;
      - **le calendrier par les dates** (CHAMP§5.6, CHAMP§5.7, CHAMP§6.3, 2026-12-02) :
        fait — `calendar.rs` (crate) date et range les manches à chaque
        lecture et chaque enregistrement, le rang stocké n'est plus qu'un
        cache de cet ordre ; glisser une manche, onglet Saison (première
        manche, cadence, régénérer), jour de chaque lancement envoyé au jeu.
        Pas regardé à l'écran, ni le glisser sous WebView2 ;
      - **le week-end en séances** (CHAMP§2, CHAMP§6, CHAMP§14.3, 2026-12-06) :
        une manche porte des séances ordonnées (jour et heure facultatifs), les
        lancements s'en déduisent dans la crate (`weekend.rs`, un seul
        exemplaire), les surcharges passent au jour, la météo réelle se lit
        par jour ; l'écran de manche devient un agenda (une colonne par jour,
        un bouton Démarrer par départ), la carte Week-end par défaut gagne
        « Étaler sur le week-end », la carte d'une manche montre son format et
        ses jours. Ancienne base relue à l'identique (test
        `an_older_base_reads_as_the_same_weekend`), brouillon MCP en lancements
        aplati. **Écarts assumés** : deux départs d'un même jour ne
        s'enchaînent pas en une seule sortie du jeu (un bouton par départ) ;
        les journaux d'arbitrage écrits avant se nomment par lancement et ne
        sont plus retrouvés par le bloc Incidents. **Reste** : tout regarder à
        l'écran (agenda, manette comprise), et une vraie manche sur deux jours ;
      - **le fichier `.pitbox`** (PITBOX§, 2026-12-06) : tous les types en
        export et import — saison (avec ou sans ses résultats), règlement, plan
        météo, règles de classement, grille, session, profil, preset de
        vignettes, mods joints sur accord (jamais un mod protégé), et la
        bibliothèque fondue dans le même manifeste (son ancien
        `pitbox-export.json` n'est plus lu, tout comme l'ancien export de
        règles en `.json` : peu d'utilisateurs, compatibilité écartée à la
        demande). Un dialogue d'export commun (`ExportDialog`), un aiguillage
        commun (`share/land.rs`). Testé côté Rust, type par type (aller-retour,
        déjà là, copie, refus). **Reste** : tout regarder à l'écran, l'essai
        d'un fichier entre deux machines, et d'un mod joint de plusieurs Go ;
      - **une course quittée, recourue ou simulée** (CHAMP§14.4ter,
        2026-12-07) : le tirage pur (`simulate.rs` de la crate : rythme des
        qualifications, grille partie, abandons selon la saison, graine de la
        manche, 90 % pour être classé), la colonne `simulated` de
        `championship_result`, le choix sur la manche et à l'écran de retour.
        Choix de l'utilisateur : simulation offerte pour toute course sans
        résultat, même jamais lancée. **Écart assumé** : pas de voiture
        doublée dans un tirage, toutes les voitures à l'arrivée sont dans le
        même tour. **Reste** : regarder les deux écrans, et le cas réel de la
        F1 1991 à Phoenix ;
      - la musique des championnats et les suggestions, vues à l'écran : rien
        n'a été regardé (accès à l'écran refusé) ;
      - le pictogramme d'une bande-son Steam suggérée n'est retrouvé que si son
        nom dans la boutique est identique des deux côtés ;
      - **la météo réelle d'une manche** (CHAMP§5.5) : construite le
        2026-11-28 sur la branche `meteo-championnats` — lecture de l'archive
        d'Open-Meteo gardée avec la manche, plan fait au lancement, anomalie
        quand elle manque. Mesuré : l'archive répond jusqu'au jour même (heures
        à venir prévues), refuse le lendemain ; une manche datée d'hier a donc
        sa météo. **Écart avec la décision** : les créneaux ne peuvent pas
        « grossir » au-delà de 30 minutes (limite de `base-schedule`), le plan
        couvre donc au plus 2 h 30 de temps réel. **Reste** : un lancement réel
        (rendu de `base-schedule` sur une journée lue), le regard sur l'écran
        d'une manche, et les courses longues, qui attendent l'écriture de plans
        au format Pure (entrée Plans météo) ;
      **Pièges payés** :
      - la graine d'une manche est un `u64` : sérialisée en nombre, le frontend
        la relisait en double et la renvoyait arrondie à la première
        sauvegarde. Elle voyage en chaîne, comme celles des plans (METEO§5.5) ;
      - `SA` dans le corpus est l'Afrique du Sud, et l'ISO de l'Arabie saoudite :
        la résolution des pays du TAXO§ aurait posé le mauvais drapeau. Les
        codes du sport passent d'abord (`championship/library.rs`) ;
      - la partie Préférences exportait `music.json` avec ses chemins à `null` :
        l'autre machine ne relisait plus le fichier et repartait des défauts,
        sa musique perdue. Remplacé par les indices et une fusion qui garde la
        musique de la machine (`music::config::merge_imported`) ;
      - neuf tables vides ont suffi à faire dépasser à l'estimation d'export le
        double du fichier sur la petite bibliothèque de test : une page racine
        vide comptait comme des données. L'estimation ne compte plus les
        racines.

- [ ] **Plans météo (2026-11-22).** Spec : `docs/SPEC-meteo.md` (METEO§),
      branche `feat/meteo`.
      **Fait** : le cœur pur, crate `src-tauri/crates/weather/` — vocabulaire
      `ac.WeatherType`, modèle persisté, encodage du `WeatherId` du preset CM,
      choix du contrôleur, tirage déterministe des plans par intention,
      dérivation des graines, validation. Puis la collecte sur disque
      (`weather/context.rs`, commande `weather_context`), vérifiée sur
      l'install réelle. Puis le branchement (METEO§12.1) : plans stockés dans
      `weather_plans.json`, frise des sessions avec la course estimée sur
      l'historique, plan compilé une fois au lancement dans `launch_session`,
      `CompiledWeather` gardé dans le réglage journalisé, référence portée par
      les sessions enregistrées. Puis l'écran (METEO§9.1) : bascule Simple /
      Plan, bande à deux étages, anomalies, éditeur en fenêtre, plan gardé
      dans le preset de chaque type.
      **Reste** : regarder l'écran (pas encore vu — accès à la fenêtre refusé
      pendant le développement), un premier lancement réel avec un plan,
      un premier lancement d'un plan Pure (lus et envoyés par leur nom,
      jamais essayés en jeu) et de la météo réelle (onglet Live, idem).
      L'historique dit désormais la météo en mots et montre les créneaux
      tombés (METEO§12.1).
      Puis Simple avec CSP : les tuiles envoient une condition (`*<id>`) et
      « Plus de météos » déplie les 33 conditions (METEO§9.1).
      **Reste** : un lancement Simple en jeu avec le contrôleur des météos
      fixes de CM sur Default (les essais ont tous été faits sur Pure Static) :
      vérifier la pluie et l'état de piste « Auto ». Repérés sans les traiter :
      Live refait (2026-11-28) : heure et date réelles du circuit, source
      cachée (le réglage « Open-Meteo » de `base-live` appelle Weatherbit), et
      la météo du moment lue chez Open-Meteo pour l'écran — indicative, le jeu
      interroge OpenWeather avec une clé que Pit Box ne peut pas utiliser.
      **Pit Box écrit des plans au format Pure** (2026-11-28, à faire ; le
      lot 4 du connecteur IA en dépend, MCP§9) : un plan
      Pit Box n'est joué que par `base-schedule`, cinq créneaux égaux en temps
      réel, sans lien avec l'horloge accélérée du jeu ; Pure, lui, joue des
      plans à segments de durées libres sur sa propre horloge (`timemulti`).
      Écrire nos plans dans son format ouvrirait les durées inégales et les
      24 h du Mans fidèles. Contrepartie : écrire dans
      `extension/config-ext/PurePlanner/Plans/`, ce que METEO§4.1 exclut
      aujourd'hui, et suivre un format interne à Pure qui peut changer.
      Branche `meteo-plans-pure` (2026-11-30). **Lot 0 fait** : essai en jeu
      d'un plan `stamp` nommé (METEO§4.2) — joué, sans reboucler, et le plan
      impose son heure et son multiplicateur à ceux de la session. **Lot 1
      fait** : `pure_plan.rs` (crate `weather/`) lit la table des presets de
      Pure et construit le plan, sans rien écrire. **Lot 2 fait** : découpage
      par PGCD vers `base-schedule` (METEO§11), cible `pureCtrl` pour un plan
      Pit Box. **Lot 3 fait** : `weather/pure_session.rs` écrit
      `Plans/Stamp/pitbox-session.json` avant le lancement, marqué d'une clé
      `pitbox`, jamais par-dessus un fichier sans la marque ; pas par
      `gamebackup.rs`, rien du jeu n'étant remplacé (METEO§4.1, revirement).
      Le fichier reste en place après le lancement, et
      `scripts/clean-ac-footprint.ps1` ne le connaît pas encore : à ajouter
      (seulement s'il porte la marque `pitbox`).
      **Reste à voir en jeu** : un lancement réel d'un plan Pit Box sur Pure,
      et si les températures de la session sont bien celles du jeu — les
      `*_dyn` de Pure restent à leur défaut (vrai), ce qui pourrait le laisser
      calculer les siennes. **Lot 4 fait** : tirage libre quand Pure le joue
      (`generate_free_slots`, METEO§5.4), épinglé à part ; une même graine
      tire autre chose avec ou sans Pure. **Lot 5 fait** : Live « Maintenant /
      Date passée » en session libre (METEO§14), commande `weather_past_day`,
      heures fusionnées en créneaux inégaux quand Pure joue la journée ; une
      manche de championnat en profite aussi. Pas regardé à l'écran.
      **Lot 6 fait** : tour simulé sur la spline de l'IA quand aucun temps
      n'existe (METEO§2.2) ; le champ temps de l'en-tête vaut 0 partout
      (58 splines), la piste a été la simulation plutôt que la vitesse
      moyenne du correctif. Mesuré à 2,5 kg/ch contre des temps de GT3 :
      3 à 11 % trop lent, ordre des circuits respecté ; le facteur de
      recalage corrige le biais dès que des tours réels existent. **Reste** :
      un premier lancement réel de tout le chantier (plan Pit Box sur Pure,
      date passée, plan généré libre), et régler `GRIP_G` / `BRAKING_G` sur
      de vrais temps si le biais reste visible.
      L'éditeur pose désormais une durée par créneau (METEO§9.1), et en
      Live « Date passée » c'est le champ Date de la session qui choisit le
      jour (METEO§14).
      **La limite de 30 min par créneau est celle de l'interface de CM**, pas
      du contrôleur : `base-schedule` accepte jusqu'à 600 min par créneau (et
      ne lit que 5 conditions, au-delà de 5 créneaux il tombe sur Dégagé).
      Pit Box applique encore 30 min (`SCHEDULE_SLOT_MINUTES`) ; l'élargir
      demande un lancement qui vérifie que CM transmet bien
      `TIME_PER_SLOT=60` sans le ramener à 30. Les championnats partiront
      sur 5 créneaux grossiers pour les 24 h.
      un preset importé de CM revient sans météo sélectionnée (son WeatherId
      `*<id>` pourrait désigner sa condition), et les raisons d'indisponibilité
      des tuiles sont des phrases françaises en dur (`weather/mod.rs`), pas des
      clés i18n.
      **Pièges payés** — relevés sur trois lancements réels depuis CM :
      - Pit Box n'écrit ni `race.ini` ni `cfg/extension/state/` : tout passe
        par le `WeatherId` du preset, et CM **réécrit vide** le fichier de
        réglages d'un contrôleur lancé sans réglage. Ne pas « réparer » ce
        fichier à la main.
      - Une météo fixe (`"*7"`) ne choisit pas son contrôleur : c'est le
        réglage global de CM (Weather › Static › Controllers). Envoyer
        `*$pureCtrl static\t…` pour l'imposer n'a pas été essayé.
      - `pureCtrl` ne joue que des fichiers de plan Pure : la ligne de la spec
        qui lui confiait les créneaux inégaux de Pit Box n'avait aucun canal,
        elle est retirée (METEO§11). `base-schedule` est le seul contrôleur
        qui joue un plan Pit Box, d'où des limites bloquantes (METEO§10.1).
      - Sol (archive 2.2.9) mire Pure : `sol2` ↔ `pureCtrl`, `sol2static` ↔
        `pureCtrl static`, mêmes listes d'options. `sol` (2.0) reste inconnu.
        Les plans de Sol Planner ne sont pas lus — extension possible.
      - Une session de spécification a travaillé sur l'ancienne version de la
        spec (avant les relevés dans CM) : partir de `feat/meteo`, pas de
        `docs/spec-meteo`, qui n'a pas ces corrections.
      - Un plan Pure stocke ses conditions en `ac.WeatherType` (comme
        `base-schedule`), alors que le réglage `CM_WEATHER` de `pureCtrl`
        emploie sa propre liste 1-based. Une valeur `100` y a été vue, de sens
        inconnu.
      - Le tirage est épinglé par un test : le modifier change toutes les
        courses générées archivées.

- [ ] **Connecteur IA (MCP) (2026-11-28).** Spec : `docs/SPEC-mcp.md`
      (MCP§), relevé : `docs/mcp-research.md`. **Spécifié, rien
      d'implémenté.** Dépend des championnats et reste caché avec eux.
      **Ce que le relevé a établi** : Claude Desktop (paquet `.mcpb`) et
      l'appli de bureau ChatGPT savent lancer un serveur local en stdio ;
      ChatGPT web et l'appli Gemini n'atteignent qu'une adresse publique en
      HTTPS, Gemini avec OAuth et aux États-Unis seulement. D'où un pont stdio
      local au lot 1, et pas de distant (décidé, MCP§10).
      **Reste** :
      - second relevé fait le 2026-11-28 (`mcp-research.md` §4) : le
        protocole est devenu sans état (révision 2026-07-28), d'où `rmcp`
        plutôt qu'un JSON-RPC écrit à la main ; le tube nommé donne la
        lecture à Everyone sans DACL explicite ; le pont doit répondre en
        moins de 10 s à ChatGPT de bureau. Restent à vérifier en vrai : la
        version du protocole que chaque client envoie, le `manifest_version`
        du `.mcpb`, les chemins Windows des configurations ;
      - **sous-lot 1.1 fait** (2026-11-28) : le module `src-tauri/src/mcp/`,
        les treize lectures et les trois écritures en fonctions testées, et
        les colonnes `proposed_by`/`proposed_digest` de `championship` ;
      - **sous-lot 1.2 fait** (2026-11-29) : le serveur MCP (`rmcp`) dans Pit
        Box sur le tube nommé, le pont `src-tauri/src/bin/pitbox-mcp.rs`
        (1,2 Mo), le réglage `prefs.mcp_connector` (éteint par défaut, lu au
        démarrage). **Essayé en vrai** sur la bibliothèque de dev, par un
        client écrit à la main : Pit Box fermé, le pont l'ouvre et la session
        répond en 3,2 s ; ouvert, 0,1 s ; connecteur éteint, refus en 8 s
        (Pit Box fermé) ou tout de suite (ouvert), sans second Pit Box ;
      - **sous-lot 1.3 fait** (2026-11-29) : l'onglet Réglages › Connecteur IA
        (interrupteur appliqué par `save_config`, état et clients vus, paquet
        `.mcpb` ouvert pour Claude, lignes à copier pour ChatGPT et Gemini
        CLI), l'arrêt qui coupe aussi les sessions en cours, l'option
        `--pitbox` du pont, la notification d'un brouillon arrivé et
        « Proposé par » sur la carte. **L'écran n'a pas été regardé** ;
      - **sous-lot 1.4 : Claude Desktop validé** (2026-11-29, sur l'autre PC de
        l'utilisateur, Claude Desktop du Microsoft Store) : le paquet `.mcpb`
        (`manifest_version` « 0.3 », serveur `binary`) s'installe en le
        glissant dans Claude ; un championnat de Formule 1 1991 demandé en
        langage courant est arrivé en brouillon avec sa météo, ses pilotes et
        ses écuries. **Restent** ChatGPT de bureau et Gemini CLI ;
        l'installateur NSIS embarque bien `pitbox-mcp.exe` à côté de
        `pitbox.exe` (contenu du paquet lu le 2026-12-29) ;
      - **piège** : `cargo run` et `tauri dev` ne savent plus quel binaire
        lancer sans le `default-run = "pitbox"` de `Cargo.toml` ;
      - **piège payé** (2026-11-29) : `tauri dev` ne construit que ce binaire
        par défaut, jamais le pont — sur une machine neuve, l'onglet disait
        le pont manquant. `beforeDevCommand` passe donc par `npm run
        dev:tauri`, qui construit `pitbox-mcp` avant de lancer Vite. Sur la
        machine de développement, il existait par hasard (construit par les
        tests). `tauri build`, lui, le construit et l'embarque ;
      - **lot 2 fait** (2026-11-29) : les sources dans la proposition (une
        absence couverte ne refuse plus le brouillon), gardées dans
        `championship.proposed_sources`, montrées sous le contenu manquant
        et chargées dans la liste de liens. **Écart avec la spec d'origine** :
        le registre CUP n'avait pas de copie en cache, il est interrogé (une
        requête, si les mises à jour sont autorisées). **Limite** : un layout
        absent d'un circuit installé n'affiche pas la source de son circuit
        (le circuit n'est pas « manquant »). **Pas essayé** avec un vrai
        assistant ni regardé à l'écran ;
      - **lot 3 fait** (2026-11-29) : grilles enregistrées (créer, réécrire,
        engagés d'un brouillon pris dans une grille) puis sessions enregistrées
        (créer, réécrire, plateau pris dans une grille), marques dans les
        listes de l'écran de session, notifications. L'instantané d'une session
        suit la forme qu'écrit `sessionpreset::from_cm`, la seule que l'écran
        lit déjà de l'extérieur. **Piège payé** : sans dossier passé par le
        contexte (`sessions_dir`), les tests auraient écrit dans le vrai
        dossier de Content Manager de la machine. **Pas essayé** avec un vrai
        assistant ni regardé à l'écran ;
      - **lot 4 fait** (2026-12-01) : `create_weather_plan` et
        `update_weather_plan` (`src-tauri/src/mcp/plans.rs`), créneaux ou
        recette, jugés par la validation du lancement contre l'installation
        (bloquant = refus) ; durées inégales acceptées, jouées par
        `base-schedule` coupé au PGCD ou par Pure (`played_by` le dit).
        Marque `proposed_by` sur le plan, retirée par tout `plans::save`
        (éditeur, import de championnat). Notification et « Proposé par » sous
        le sélecteur. **Pas essayé** avec un vrai assistant ni regardé à
        l'écran ;
      - **lot 5 spécifié** (2026-12-02, `SPEC-mcp.md` §9) : le classement lu,
        puis proposé en lot en attente que l'utilisateur accepte ligne par
        ligne ; **sous-lot 5.1 fait** : `get_taxonomy`, `list_unresolved`,
        `explain_classification`, `list_rules` (`mcp/classification.rs`,
        `mcp/explain.rs`) et les familles dans `library_overview`. Tout est en
        lecture : les règles sont reconstruites depuis le catalogue et les
        deux surcouches **sans** la migration de `load_from_dir_on`, qui peut
        écrire. Choix faits sans demander : l'origine `edited` d'une entrée
        livrée modifiée ; une marque n'a pas de liste livrée, seulement des
        alias, donc elle est `edited` dès qu'un alias est de l'utilisateur ;
        le nom d'une famille livrée est son identifiant en capitales
        initiales (la traduction est dans l'interface) ; `explain` ne suit
        ni un pays ni une fiche technique saisis à la main. **Pas essayé**
        avec un vrai assistant. **5.2** (lot en attente, 200 lignes au plus)
        et **5.3** (règles et familles proposées, `preview_rule`) attendent
        la relecture de la spec ;
      - **ce que l'utilisateur n'a pas dit** (2026-12-05) : les consignes du
        serveur demandent à l'IA de poser les questions ouvertes avant un
        championnat (longueur, météo, livrées, IA, usure), et les outils de
        championnat rendent `defaulted`. Choix faits sans demander : le
        joueur sans livrée n'est pas signalé (Pit Box choisit la sienne),
        la température non plus (déduite de la météo). **Pas essayé** avec
        un vrai assistant : qu'il pose vraiment les questions dépend de lui.
        Écarté pour l'instant : un champ « fraction de course » qui
        calculerait temps et usure à la place de l'IA ;
      - **suite décidée** (2026-12-05) : les lots H (banc d'essai,
        `docs/mcp-banc-essai.md`), A (sessions, grilles et plans : proposition
        directe, `defaulted`), B (circuit sans tracé IA), C (résumé lisible),
        D (erreurs qui proposent une solution), F (prompts MCP), G (notes et
        sources d'un brouillon), **tous faits** sur la branche
        `claude/mcp-ameliorations` ; restent le passage du banc d'essai avec un
        vrai assistant, l'écran des notes à regarder, et l'affichage des
        prompts par Claude Desktop, qu'un ticket non confirmé dit cassé pour un
        serveur local (`mcp-research.md`). Écartés en préparant le plan : les arrêts au
        stand (la consommation n'est pas lisible : `CONSUMPTION` de `car.ini`
        est un coefficient, pas des litres au tour), les voitures sans phares
        (`lights.ini` non lu, souvent dans `data.acd`, et CSP en ajoute),
        l'écart d'époque voiture / circuit (l'année d'un circuit est celle de
        sa version), la grille plus grande que les stands (`GridExceedsTrack`
        existe déjà) ;
      - **lot E mis de côté** (2026-12-05) : exposer à l'IA les réglages de
        course habituels du joueur. Le seul endroit où ils existent est
        `launch_state.json` (le dernier plateau de l'écran de session), et le
        `MCP§6` dit que les réglages et l'historique ne partent jamais chez
        l'éditeur de l'IA. Options pesées : une exception étroite dans le
        `MCP§6` (une dizaine de valeurs, sans voiture ni circuit), la même
        derrière une case éteinte par défaut, laisser l'IA demander dans la
        conversation, ou rien. À rouvrir avec ce choix ; piège à garder en
        tête : `launch_state.json` est opaque côté Rust, son schéma est au
        front ;
      - **lot 7 fait** (2026-12-28) : traduire les descriptions
        (`mcp/descriptions.rs`, table `description_translations`, cas 14 du
        banc d'essai). La base garde le texte d'origine entier à côté de
        chaque traduction, pas une empreinte : c'est lui qui dit si elle vaut
        encore. La langue affichée est rapportée par la fenêtre, parce que
        Rust lit le format régional de Windows et la webview sa langue : les
        deux peuvent différer. Mesuré sur la bibliothèque de référence :
        640 descriptions distinctes, 374 000 caractères, presque toutes en
        anglais. Un premier essai réel (« traduis toutes les Porsche »)
        restait bloqué sur l'ordre alphabétique : `ids` limite la liste aux
        mods demandés (2026-12-31). **Reste** : refaire cet essai, et
        l'essai sur toute la bibliothèque ;
      - **piste, rien de décidé** : l'IA pourrait aider aux setups des
        voitures, le jour où Pit Box gérera les setups (il ne le fait pas
        aujourd'hui).

- [ ] **Mises à jour des mods Overtake (2026-11-20).** Recherche :
      `docs/overtake-updates-research.md`. Prévenir qu'un mod d'overtake.gg a
      une nouvelle version, puis ouvrir sa page : **jamais rien téléchargé
      d'Overtake**. **Lot 0 fait** : pages et flux RSS sont derrière un défi
      anti-robot pour WinHTTP ; seul le sitemap (autorisé, non défié) passe,
      et son `lastmod` est la date de la dernière version (recoupé sur la
      ressource 88197). **En attente** : l'accord d'Overtake sur la lecture
      quotidienne du sitemap et sur le lien vers la page d'un mod (leurs
      conditions interdisent le *deep-linking* vers « our resources »), ou une
      clé d'API XenForo. Restent ensuite les lots 1 (page Overtake d'un mod,
      saisie), 2 (vérification) et 3 (annonce, « Open page »).
      À savoir : 21 mods sur 347 seulement portent une adresse de ressource
      dans leur `ui_*.json` — la saisie à la main est le cas courant.

- [ ] **Résultats de session (2026-11-16).** Spec : `docs/SPEC-resultats.md`
      (`RESULTAT§`). Fusionné dans `main` le 2026-11-19.
      **Lot 1 fait** : le journal des lancements, l'enregistrement depuis
      `race_out.json` et depuis `Progress\Sessions` de CM sans doublon ni
      prise de vue ni Story Mode, le retrait des copies de vignettes (à
      l'avenir, et l'action de Maintenance pour le passé), l'écran de retour
      (Again, Change car, Watch replay, Keep, screenshots).
      **Constaté, à ne pas re-chercher** :
      - `__quickDrive` ne garde **pas** le bloc `PitBox` (CM réécrit le
        preset) : marquer les presets de prise de vue ne servirait à rien,
        le journal est la seule reconnaissance.
      - `race/quick` n'a aucun paramètre pour passer la fenêtre de résultats
        de CM, et le preset aucune clé : rien à faire sans écrire ses réglages.
      - Les autosaves du jeu sont dans `replay\temp\`. L'onglet Médias de la
        fiche ne lisait pas ce dossier : corrigé avant le lot 2 (§6.1 de
        SPEC.md), « Keep » compris.
      - `media::documents_ac_dir` lisait `%USERPROFILE%\Documents` : faux dès
        que OneDrive sauvegarde Documents. Corrigé (commit à part).
      **Lot 2 fait** (RESULTAT§7 à §12) : l'historique en sorties dans la zone
      Session, Again / Edit / Open server, le record perso sous Start, « My
      times » dans les fiches, le résultat sur les lignes de replay, l'export.
      - Un tour coupé en essais ou hotlap s'écrit `time: -1` avec ses secteurs :
        son temps est leur somme (constaté sur 4 fichiers réels).
      - Les sessions enregistrées avant cette correction (lot 1) gardent leur
        résultat lu par l'ancienne règle, sans leurs tours coupés.
      **Reste — vérifications à l'écran** : un vrai retour du jeu (Again,
      Keep, premier plan ou clignotement), une session online de bout en bout
      et Open server, une série de vignettes dont la copie part à la
      corbeille, Edit sur une session de CM, un export puis import réel.

- [ ] **Story Mode et Create Your Own — phase 0 (2026-10-17).** Spec générique
      dans `docs/story/` ; le document complet et les maquettes restent en
      local (`docs/story/private/`, hors dépôt). Premier chantier long derrière un
      drapeau (`CLAUDE.md`, « Chantiers longs derrière un drapeau ») : tout
      sur `main`, rien de visible pour un utilisateur.
      **Fait** : le drapeau (toujours allumé sous `tauri dev`,
      `--enable-story-studio` / `--disable-story-studio` dans un build
      livré), l'entrée Story du rail, un hub vide chargé paresseusement, la
      règle `story-isolation` de `check-conventions.mjs`.
      **Reste, dans l'ordre** :
      - **L0, hors drapeau — fait sauf une vérification en jeu
        (2026-10-17).** Code de session partagé, testé comme tel :
        - *Configs CSP* : **le problème n'existe plus** depuis juillet, quand
          le lancement est passé de `race/config` à `race/quick`
          (`docs/L4-cm-launch-research.md`). Revérifié sur le journal de CM
          d'un lancement Pit Box du 2026-10-17 : `TriggerAutoLoadAsync` pour le
          circuit et la voiture, `ID to install` sur les patchs VAO. Le
          « Prerequisite » de la spec Story est donc périmé.
        - *Résultat de session* : `raceresult.rs` et `read_session_result`
          (SESSION§2.6), testés sur quatre fichiers réels. Aucun écran ne s'en
          sert encore.
        - *Grille par pilote* : force, nom et nationalité par ligne existaient
          déjà ; l'agressivité par ligne est ajoutée (`Opponent.aggression`,
          `Auto` par défaut ; sa colonne à l'écran est venue le 2026-11-27).
        - **Reste** : prouver en jeu que la force **par pilote** est
          respectée sur la version de CSP visée (installée : 0.3.0-preview622,
          build 4157 ; la spec ne nomme pas de version). L'historique de CM
          va dans ce sens sans le prouver : sur deux sessions (Zandvoort 2024,
          Imola 2026), sept paires de voitures identiques à forces
          différentes sur huit ont la plus forte devant — mais sur peu de
          tours, dont un track day de deux tours dans le trafic. Protocole : six voitures identiques à
          70, 76, 82, 88, 94 et 100, cinq tours, le joueur garé sur la
          grille, puis comparer les temps au tour dans le résultat.
        - *Repris le 2026-11-27*, avec la colonne Agressivité :
          `cmimport.rs` et `sessionpreset.rs` relisent `AiAggressions` par
          ligne, et `restoreOpponent` ne jette plus la valeur à la relecture
          d'une grille ou d'une session enregistrée.
      - **L1 — fait (2026-10-18).** `crates/story-engine/` (pur, sans
        Tauri, que rien dans l'app n'importe encore) et `crates/story-tool/`
        (`check`, `play`, résultats tapés « P3 1:18.2 », « dnf »,
        « failed »). Une histoire d'exemple neutre, `story-engine/sample/`,
        se joue de bout en bout, en test comme dans la CLI. Le format
        réellement lu est décrit dans la spec (« Engine file format »).
        **Décidé avec l'utilisateur** : l'échelle des relations est un
        réglage de l'histoire (cinq crans par défaut, la sauvegarde retient
        le *nom* du cran) ; des compteurs libres en plus des drapeaux ; une
        action du joueur se calcule **dans le moteur** — les règles d'achat
        y viendront avec les catalogues (L6), parce que le simulateur
        d'équilibrage joue sans écran. **Choisi en route** : YAML lu par
        `serde-saphyr` (Rust pur, sans `unsafe`, conçu pour ne pas
        paniquer ; `serde_yaml` est abandonné) ; conditions et effets en
        courtes phrases ; sauvegarde en JSON, `format: 1`, figée par
        `save_v1_still_reads` ; tirage des pools par un générateur dont
        l'état est sauvegardé (recharger ne relance pas le tirage) ; frais
        d'inscription payés au lancement, pas au résultat ; une entrée
        refusée ne change rien à l'état ; un événement repris par un second
        nœud déclenche un avertissement (ils partageraient tentatives et
        frais : une revanche a son propre fichier d'événement) ; une
        sauvegarde reprise après une mise à jour de l'histoire reçoit les
        personnages et compteurs ajoutés depuis.
        **Laissé pour plus tard, à savoir** :
        - le moteur a son propre type de résultat (`EventResult`) : le pont
          de L3 le remplira depuis `raceresult` (L0), sans que le moteur
          dépende du format de session de l'app ;
        - les identifiants de voiture (`car.<id>`) ne sont pas vérifiés :
          le paquet n'existe pas encore (ceux de pilote le sont depuis L2.6) ;
        - `wealth`, `economy` et `garage_slots` attendent l'économie (L6) ;
        - un contenu à réponses portait ses effets dans son en-tête
          (`replies`) : migrés dans le texte Ink en L2.4, la clé est
          désormais refusée.
      - **Format des dialogues — décidé (2026-10-18)** : Ink, dans une
        seule langue d'abord, pour valider tout le concept avant la
        traduction (décision de l'utilisateur, à condition que la bascule
        vers un format à identifiants de ligne reste peu coûteuse). D'où les
        règles de la spec (« Dialogue text ») : un sous-ensemble d'Ink, sans
        variables propres, conditions et effets écrits avec les phrases de
        l'histoire. Yarn écarté parce que son portage Rust se dit « en
        chantier, sans support » et vise Bevy. `blade-ink-rs`, prévu pour
        exécuter Ink, a été **écarté à l'essai en L2.4** (voir plus bas) : le
        moteur lit et joue le sous-ensemble lui-même.
      - **L2, Create Your Own — découpé en six sous-lots (validé
        2026-10-18)** : L2.1 ouvrir une histoire et construire son fil ;
        L2.2 le monde et les réglages (personnages, drapeaux, compteurs,
        échelle des relations, départ, `story.yaml`) ; L2.3 les événements
        (circuit et voiture tirés de la bibliothèque), puis L2.3b les
        dialogues en personne et le cadre dans le fil (ajouté le
        2026-10-20) ; L2.4 les contenus en
        Ink (vue Formulaire et vue Script, le moteur exécute Ink) ; L2.5
        l'aperçu dans le téléphone (modèle fil de discussion d'abord) ;
        L2.6 les pilotes (facultatif).
        - **L2.1 — fait (2026-10-18).** Le hub liste « Mes histoires »
          (`app_config_dir/story/studio.json`), en crée une dans un dossier
          vide ou en ouvre une existante ; le studio montre les chapitres et
          le fil de l'un d'eux, nœud par nœud, avec le panneau du nœud
          sélectionné et la vérification du moteur relancée après chaque
          enregistrement. Le moteur entre dans l'app par le seul domaine
          Story (`src-tauri/src/story/studio/`, `commands/story.rs`,
          `src/lib/story/`). Il sait désormais **écrire** un chapitre
          (`write.rs`, forme canonique relue avant d'être rendue) et
          rattache un diagnostic à son nœud. **Choisi en route, avec
          l'accord de l'utilisateur** : une colonne disposée par l'ordre
          plutôt qu'une toile (rien à enregistrer sur la place d'une boîte) ;
          chaque changement écrit aussitôt, fichier réécrit en entier
          (commentaires tapés à la main perdus dans ce fichier) ; messages
          de vérification en anglais tant que l'éditeur est réservé.
          **Choisi sans demander** : un nœud neuf porte toutes les clés de
          son type, et ce qui reste à choisir (l'événement d'un nœud
          Event, la cible d'une branche) est laissé vide pour que la
          vérification le montre, plutôt qu'une valeur devinée ; la langue
          d'une histoire neuve est celle de l'app ; l'identifiant du nœud
          de départ ne se change pas dans le fil (il est dans `story.yaml`,
          que L2.2 éditera).
          **Limites connues** : un nœud Message ou Event ne vise que des
          contenus et événements déjà écrits à la main (leurs écrans sont
          L2.3 et L2.4 ; levée pour les événements, L2.3 fait) ; ouvrir une histoire puis changer d'écran ne laisse
          pas d'entrée dans l'historique de navigation (le studio est un
          état interne de l'écran Story, comme un onglet) ; un chapitre ne se
          supprime pas encore dans l'éditeur.
        - **L2.2 — fait (2026-10-18).** Deux sections de plus dans le
          studio : **Monde** (personnages avec nom affiché et relation de
          départ, drapeaux, compteurs avec leur valeur de départ) et
          **Réglages** (titre, auteurs, version, langue ; nœud, date, heure,
          réputation, abonnés et argent de départ ; échec, tentatives,
          reprises payantes, aide après échecs ; économie, sauvegardes ; date
          affichée, protagoniste ; échelle des relations). Chaque nom montre
          les lignes qui le citent. Le moteur écrit `story.yaml` et `world/`
          comme un chapitre (`write.rs`, relu avant d'être rendu) et sait
          trouver et renommer les citations (`refs.rs`).
          **Décidé avec l'utilisateur** : renommer un personnage, un
          drapeau, un compteur ou un cran fait suivre toutes les phrases qui
          le citent, après confirmation quand il y en a (option A, sur
          l'exemple du compteur cité trois fois de l'histoire d'exemple).
          **Choisi sans demander** : les citations se cherchent dans le
          texte des fichiers et non dans l'histoire analysée, pour ne changer
          que le mot dans les fichiers que l'éditeur n'écrit pas encore et
          pour atteindre les scripts Ink plus tard ; une ligne de commentaire
          qui cite un nom compte donc comme une citation. Le renommage ne
          prend pas d'empreinte : il relit les fichiers au moment où il
          s'exécute et ne change que les mots cités, donc une modification
          faite ailleurs entre-temps est gardée. Un nom est une lettre puis
          lettres, chiffres et `_` (plus strict que ce que le moteur lit) ;
          celui d'un nouveau personnage vient de son nom affiché. L'échelle
          des relations est dans Réglages, comme dans le tableau de la spec,
          et non dans Monde. Un groupe de réglages égal à son défaut n'est
          pas écrit ; différent, il l'est en entier. Les compteurs s'écrivent
          dans l'ordre alphabétique, quel que soit l'ordre de saisie. La
          langue se choisit parmi les six de l'app (plus celle de l'histoire
          si elle est autre) ; les traductions déclarées sont gardées. Les
          reprises payantes ne s'affichent qu'avec l'économie, la limite de
          tentatives qu'avec « recommencer » ; allumées, la limite vaut 3 et
          l'aide 1 cran tous les 2 échecs, au plus 2. La date de départ est
          toujours une date complète : une histoire en « année N » montre le
          1ᵉʳ janvier de l'an 1. Les erreurs de `story.yaml` comptent dans
          Réglages, celles de `world/` dans Monde, le reste dans le Fil.
          **Limites connues** : les voitures de départ et les versions
          requises ne s'éditent pas (bibliothèque en L2.3, paquet en L4) ;
          renommer dans une histoire **déjà publiée** fait perdre à une
          partie en cours la valeur de l'ancien drapeau ou compteur (repris à
          sa valeur de départ), et une sauvegarde sur un cran renommé est
          refusée — un avertissement à la publication serait à prévoir (L4).
        - **Annuler et copies de sécurité — fait (2026-10-19).** Demandé
          par l'utilisateur après L2.2, les deux à la fois : Ctrl+Z / Ctrl+Y
          (et boutons ↶ ↷ sous le titre) pour l'erreur d'il y a dix
          secondes, une copie par jour pour la mauvaise surprise du
          lendemain (`story/history.rs`, `story/backups.rs`, section
          « Copies de sécurité » du studio). **Choisi sans demander** :
          l'historique garde les 100 dernières modifications, en mémoire
          seulement ; une modification faite ailleurs entre-temps vide
          l'historique plutôt que de n'en annuler qu'une partie ; les
          touches restent au champ de saisie quand on y tape ; une copie
          à la **première ouverture du jour** (et non à chaque ouverture,
          que le studio refait à chaque rechargement), plus une avant
          chaque restauration, dix gardées ; les copies vont dans
          `app_config_dir/story/backups/`, pas dans le dossier de
          l'histoire, souvent un dépôt git où elles finiraient commitées ;
          une copie ne contient que les fichiers que l'éditeur écrit, pas
          les médias ; restaurer retire les fichiers de l'histoire ajoutés
          depuis (pas les autres fichiers du dossier) et s'annule par
          Ctrl+Z. Créer une histoire ne s'annule pas.
        - **L2.3 — fait (2026-10-19).** Section **Événements** du studio :
          la liste dans l'ordre de jeu (par chapitre, puis épreuves annexes,
          puis « pas encore utilisés »), la fiche (nom affiché, type,
          circuit et voiture choisis dans la bibliothèque, session, réussite,
          effets et avance du temps, pool d'échec et nombre de variantes,
          inscription si l'histoire a une économie), le nœud Event du Fil
          avec « Ouvrir » et « Nouvel événement ». Le moteur type la session
          (`model::Session`, liste fermée) au lieu d'une valeur opaque, écrit
          `events/<id>.yaml` en forme canonique et sait renommer un
          événement (`refs.rs`, `Changes` : fichiers écrits et retirés).
          **Décidé avec l'utilisateur** : pour ce lot, l'auteur règle circuit,
          layout, voiture, heure, météo et, pour une course, tours, grille,
          niveau des adversaires et départ ; le reste est au joueur ; grille
          monomarque (la voiture de l'événement) ; voiture imposée.
          **Demandé pour la suite** (écrit dans la spec, « Events, retries and
          failure ») : l'auteur choisit réglage par réglage ce qui est imposé
          ou laissé au joueur ; la grille complète est celle de l'auteur
          (reprendre l'écran de session de Pit Box, mais rempli par
          l'auteur) ; la voiture est imposée ou choisie dans le garage de
          l'histoire, éventuellement parmi une liste permise.
          **Choisi sans demander** : la session a ses propres noms (`track`,
          `car`, `laps`, `grid`, `ai_level`, `start`, `time`, `weather`) que
          le lancement (L3) traduira vers `RaceSetup`, plutôt que le format
          de `launch.rs` lui-même (le moteur est pur, et ce format porte des
          détails de CM) ; `grid` compte le joueur ; la météo est l'intention
          de Pit Box (`clear`, `rain`…), pas un dossier ; les quatre départs
          de l'écran de session (aléatoire, premier, deuxième, dernier) ;
          sans circuit ou sans voiture, un événement est en erreur ; changer
          de type retire tours, grille, niveau et départ ; un circuit à
          layouts prend le premier ; un nouvel événement est une course ;
          renommer un événement déplace son fichier quand il porte son nom
          (seule exception à « les noms de fichiers ne changent pas ») ;
          supprimer laisse les citations aux vérifications ; Ctrl+Z reste sur
          la section affichée quand la modification annulée la touchait ;
          libellé « Hotlap » comme ailleurs dans l'app.
          **Limites connues** : les messages d'échec ne s'écrivent pas encore
          (L2.4) — on choisit un pool existant et on voit ses variantes ;
          `ahead_of` n'a pas de contrôle (il attend les pilotes, L2.6 ; levée,
          L2.6 fait) ; la bibliothèque est lue une fois par lancement de
          l'app ; aucune vérification qu'un circuit accueille la taille de
          grille demandée (le jeu la plafonne au nombre de stands).
        - **L2.3b — fait (2026-10-20).** Sous-lot ajouté avant L2.4 :
          les dialogues en personne et le cadre dans le fil. Le moteur
          connaît le type de contenu `dialogue` (joué sur la scène, il n'a
          besoin d'aucun cadre), le cadre de départ (`start.frame`), le champ
          `frame` d'un Beat (un cadre ou `none`, appliqué avant ses effets),
          le cadre actif dans l'état et la sauvegarde, et les portraits d'un
          personnage par expression (`world/characters.yaml`, chemins dans
          `media/`). Les cadres vivent dans `frame.rs` : une table des cadres
          livrés (le téléphone seul pour l'instant), pas des cas dans le
          moteur. La vérification suit le cadre le long du fil et signale un
          contenu que le cadre actif ne peut pas montrer. Dans l'éditeur :
          le cadre se choisit à la création de l'histoire et dans Réglages,
          le nœud Beat a un champ Cadre, et Monde ouvre les portraits d'un
          personnage.
          **Décidé avec l'utilisateur** : **aucun cadre par défaut**, nulle
          part : Pit Box est une plateforme pour d'autres auteurs, et le
          téléphone n'est qu'un cadre parmi d'autres. `start.frame` est donc
          obligatoire, la fenêtre de création ne présélectionne rien, et un
          nouveau Beat laisse le cadre inchangé. Les histoires écrites avant
          ne se lisent plus sans ajouter la clé (l'utilisateur a jugé que
          c'était sans enjeu : l'auteur n'avait encore rien écrit). « Rien
          pour l'afficher » est un **avertissement**, levé dès qu'un chemin
          arrive sans cadre capable, en distinguant « toujours » de « sur
          certains chemins » ; les conditions des branches ne sont pas
          évaluées, donc un chemin impossible en pratique peut donner une
          fausse alerte. Un portrait se choisit **parmi les images déjà dans
          `media/`** : l'éditeur n'écrit aucun média.
          **Choisi sans demander** : une sauvegarde sans cadre (antérieure à
          L2.3b) reprend le cadre de départ de son histoire, sans changer de
          format ; un cadre autre que `phone` ou `none` est une erreur tant
          que `frames/` n'existe pas ; un portrait introuvable, un chemin
          qui sort de `media/` ou des portraits sans `neutral` sont des
          erreurs ; le chemin est comparé avec la casse du disque (une
          histoire partagée est un zip) ; les médias ne sont que listés,
          jamais lus, et restent hors des copies de sécurité ; la liste se
          relit à chaque vérification, donc une image ajoutée pendant que le
          studio est ouvert apparaît à l'enregistrement suivant ; une
          nouvelle expression commence sans image, pour que la vérification
          le montre plutôt qu'un choix deviné ; un changement de cadre est
          une sortie du moteur (`Output::FrameChanged`) et pas une ligne
          d'historique ; un contenu réactif n'est signalé que si aucun
          cadre de toute l'histoire ne peut le montrer.
          **Laissé pour plus tard, à savoir** :
          - *Un contenu envoyé sans cadre capable de le montrer attend un
            cadre* (la spec le dit) : **reporté à L3**. Aujourd'hui le
            moteur le livre comme un autre, et seule la vérification le
            signale. À trancher en L3 : un contenu en attente compte-t-il
            pour `content.<id>.delivered` ?
          - *« Choisir un fichier » pour un portrait* : une boîte de
            sélection qui copie l'image dans `media/portraits/`. Plus
            confortable que la liste actuelle, mais l'éditeur se mettrait à
            écrire des médias, que les copies de sécurité ne contiennent pas
            (demandé par l'utilisateur, pas urgent).
          - L'en-tête d'un dialogue (personnages présents, scène) et les tags
            `#expression:` / `#position:` vérifiés contre les portraits :
            faits en L2.4.
          - Un nœud Action sans cadre n'est pas signalé (en roman visuel,
            les actions du joueur passent par les réponses).
          - Le type `illustration` et les transitions arrivent avec L3b.
        - **L2.4 — fait (2026-10-20)**, avec son complément (dialogues en
          personne et sorties par réponse), en quatre commits : le moteur,
          les sorties par réponse dans le Fil, la section Contenus avec la
          vue Script, la vue Formulaire.
          Le moteur lit le texte d'un contenu en arbre et le joue
          (`script.rs`) : répliques avec orateur et tags, conditions
          `check()`, effets `effect()`, choix étiquetés imbriqués, points de
          rencontre, `-> DONE` ; tout le reste est une erreur sur sa ligne.
          Livrer un contenu joue sa conversation jusqu'au premier choix ; la
          réponse se donne par son étiquette ; une conversation en cours se
          sauvegarde et se reprend (la sauvegarde garde le format 1). Un
          dialogue déclare ses personnages présents et sa scène. Un nœud
          Message a des sorties par réponse (`on_reply`).
          **Décidé avec l'utilisateur** :
          - **notre propre interpréteur du sous-ensemble plutôt que
            blade-ink-rs**, écarté à l'essai (`bladeink` et
            `bladeink-compiler` 2.1.0) : son compilateur refuse
            `~ effect("x += 1")` (« unterminated string literal ») dès que le
            texte entre guillemets contient un opérateur, et l'étiquette d'un
            choix n'est pas accessible au moteur. Les scripts restent de
            l'Ink valide ; aucune dépendance ajoutée ;
          - l'orateur s'écrit par l'**identifiant** du personnage
            (`friend: …`), pas son nom affiché : vérifiable, et un
            renommage le fait suivre ;
          - avec plusieurs moments de choix, `content.x.reply == yes` est
            vrai si `yes` a été choisi à n'importe lequel, et le nœud sort par
            l'exit de **la réponse la plus récente qui en a une** ;
          - coupure nette pour `replies` (clé refusée, exemple converti) ;
          - les quatre étapes enchaînées, chacune commitée.
          **Choisi sans demander** : une réplique sans préfixe est dite par
          l'expéditeur (un mail, un article s'écrivent en texte simple) ; un
          préfixe qui ressemble à un nom sans être un personnage est un
          avertissement ; seulement `*` (pas les choix collants `+`), le texte
          d'un choix toujours entre crochets, pas de commentaires `//` ; un
          point de choix dont aucun choix ne passe ses conditions est sauté ;
          un dialogue à choix retient toujours le fil ; un nœud à sorties par
          réponse attend comme `wait_reply` (la case est alors cochée et
          verrouillée) ; livrer un contenu à nouveau ouvre une nouvelle
          conversation et oublie les réponses de la précédente ; deux contenus
          qui s'envoient l'un l'autre sont une boucle (erreur), pas un gel ;
          une sauvegarde qui attend une réponse sans conversation en cours, ou
          dont le point de choix a disparu, est refusée comme périmée ; les
          positions sont `left`, `center`, `right` ; un nouveau contenu a son
          fichier `content/<id>.story`, et supprimer le dernier contenu d'un
          fichier retire le fichier ; le texte s'écrit même avec des erreurs
          d'Ink (une conversation se tape en plusieurs fois), jamais avec une
          ligne `---` seule ; une nouvelle réplique, un nouveau choix
          commencent vides, pour que la vérification le montre, et un choix
          reçoit l'étiquette `reply_<n>` libre ; l'écrivain d'Ink ajoute le
          point de rencontre qui manque après des choix ; un texte qui ne se
          lit pas entièrement ne s'ouvre qu'en vue Script ; la vue Formulaire
          s'ouvre par défaut. **Refactorings en passant** : `PickList` (la
          liste des Événements, reprise par les Contenus, commit à part) ;
          `side_lists` de `refs.rs` généralisé en `listed` pour la liste
          `characters` d'un dialogue, dans le commit du moteur.
          **Limites connues** :
          - renommer une **étiquette** ne fait pas suivre les sorties et les
            conditions qui la citent, et renommer un **contenu** ne fait pas
            suivre ses citations (signalées par les vérifications) ;
          - la scène d'un dialogue est un nom non vérifié tant que les scènes
            n'existent pas ;
          - le texte ne s'enregistre qu'en quittant le champ (vue Script) ;
          - `//` est refusé partout dans le texte (Ink le lit comme un
            commentaire), donc une adresse web ne s'écrit pas encore : il
            faudrait accepter l'échappement `\/` d'Ink, et le retirer à la
            lecture ;
          - l'aperçu dans le cadre et sur la scène est L2.5.
        - **L2.5 — fait (2026-10-20)**, avec son complément (l'aperçu d'un
          dialogue). La colonne d'aperçu de la section Contenus : le contenu
          joué par le moteur seul (`engine::preview`, hors du fil, réponses
          rejouées depuis le début à chaque fois, donc juste quand le texte
          change), dans le téléphone (modèle fil de discussion) ou sur la
          scène 16:9 pour un dialogue, ou l'avertissement de la vérification
          quand aucun cadre ne peut le montrer. « Aperçu avec » règle les
          variables que le contenu lit ; ce que la conversation a changé et
          ce qu'elle a envoyé s'affichent dessous. Les vues sont celles du
          rendu joueur (`components/story/player/` : `PhoneFrame`,
          `ThreadView`, `DialogueStage`, et leur logique pure dans
          `src/lib/story/player/`) : elles ne connaissent pas l'éditeur, L3
          les reprendra telles quelles.
          **Décidé avec l'utilisateur** : l'état de l'aperçu part de l'état
          de départ et ne règle que les variables que le contenu lit,
          gardées en mémoire par contenu, jamais écrites ; le plateau d'un
          dialogue (tous les présents visibles, celui qui parle mis en avant ;
          `neutral` jusqu'à une expression, qui reste ; sans position, l'ordre
          de `characters` à gauche, à droite, au centre, et une position
          donnée reste). Le cadre par lequel un contenu peut arriver est
          calculé à un seul endroit (`frame::FrameMap`), que la vérification
          « rien pour l'afficher » et l'aperçu partagent.
          **Choisi sans demander** : seul `message` a un modèle dans le
          téléphone pour l'instant (la question pour `call` est restée sans
          réponse) ; les autres types affichent « pas encore d'aperçu » ;
          l'heure du téléphone est celle du contenu, sinon celle du départ ; la
          date suit le réglage d'affichage (saisons de l'hémisphère nord, le
          réglage de calendrier n'existant pas encore) ; l'avatar est le
          portrait `neutral`, sinon les initiales ; les réponses du joueur sont
          en bleu (le rouge a son barème) ; changer un réglage recommence la
          conversation ; un `send` n'est que nommé ; l'aperçu passe sous la
          fiche quand la place manque, par un simple retour à la ligne, sans
          seuil. Le message « rien pour l'afficher » d'un contenu réactif
          change de mots (« no frame it can arrive in »), puisque la même
          phrase sert aux contenus envoyés par le fil.
          **Limites connues** : pas d'aperçu pour les autres types que
          `message` dans le téléphone ; faits d'épreuve et de contenu non
          réglables ; la scène est un fond uni.
        - **L2.6 — fait (2026-10-20).** Section **Pilotes** du studio (le
          roster, `drivers/roster.yaml`) et bloc **Adversaires** de la fiche
          d'une course. Le moteur lit le roster (nom, personnage, nationalité,
          âge, rôle, niveau, agressivité), la grille d'un événement
          (`session.opponents` : pilote, voiture, livrée, niveau, lest,
          bride), vérifie l'une et l'autre et `ahead_of`, et sait renommer un
          pilote (grilles et critères suivent) ; renommer un personnage fait
          suivre le pilote qu'il est.
          **Décidé avec l'utilisateur** : périmètre roster + grille (force par
          chapitre, livrée par série, carrières et classements reportés) ; le
          tableau des adversaires de l'écran de session est **extrait**
          (`OpponentTable`, et `NationalityPicker` pour la liste des pays,
          commit de refactoring à part) et repris tel quel avec le sélecteur
          de voitures (`OpponentPicker`), plutôt qu'une grille Story écrite à
          côté.
          **Choisi sans demander** : un pilote peut **être** un personnage
          (clé `character`), dont il prend le nom quand il n'en a pas, et un
          personnage n'est qu'un pilote ; pas de portrait propre au pilote
          tant que rien ne l'affiche (celui du personnage suffira) ; le
          pilote d'une ligne se choisit dans le roster, jamais tapé, et la
          nationalité suit le pilote (celle de la livrée sans pilote) ; une
          ligne sans niveau à elle affiche celui de son pilote (sans
          pilote ni niveau : `Auto`, celui de l'événement) ; passer
          l'événement à un autre type que la course retire aussi ses
          `ahead_of` ; pas
          d'agressivité par ligne, c'est celle du pilote ; une voiture
          choisie s'écrit toujours (une ligne sans `car` ne vient que d'un
          fichier tapé à la main) ; remplacer la voiture retire la livrée ;
          une ligne copiée n'a pas de pilote ; `grid` plus petit que la grille
          posée est une erreur, et sans `grid` la grille posée est tout le
          plateau ; `ahead_of` d'un pilote absent de la grille est une
          **erreur** (l'épreuve ne se gagnerait jamais) ; un pilote sans nom
          ni personnage est un avertissement ; niveau et agressivité de 0 à
          100 pour le moteur, mais 70 à 100 dans l'éditeur pour le niveau
          (la plage de Content Manager, comme l'écran de session) ; la fiche
          d'un événement s'élargit pour le tableau (les autres blocs gardent
          leur largeur), qui défile en largeur sous 1 040 px plutôt que
          d'écraser le nom de la voiture ; le roster est un fichier qui
          s'annule et se copie comme les autres.
          **Limites connues** :
          - la grille n'est pas encore lancée : c'est L3 qui la traduira en
            `RaceSetup` (pilotes nommés, places restantes en noms de
            remplissage au niveau de l'événement) ;
          - le niveau de l'événement (`ai_level`, L2.3) s'éditait de 0 à 100
            quand celui d'un pilote ou d'une ligne s'arrête à 70 : aligné sur
            70 à 100 (2026-10-20). Un événement à 70 ne laisse donc aucune
            marge à l'aide après échecs, ce que la taille d'un cran (L3)
            devra prendre en compte ;
          - aucune vérification qu'une livrée existe pour sa voiture (le
            moteur ne connaît pas la bibliothèque, comme pour les voitures) ;
          - pas de vivier ni de tirage au hasard comme dans l'écran de
            session : l'auteur pose ses adversaires un par un (ou par lot dans
            le sélecteur).
      - **L3, Story Mode côté joueur — découpé en quatre sous-lots (validé
        2026-10-20)** : L3.1 jouer sans course (hub, partie et sauvegarde,
        écran de jeu avec la scène, le téléphone et son fil de messages, les
        dialogues) ; L3.2 les courses (la grille devient une session, AC se
        lance, le résultat revient, tentatives et messages d'échec) ; la suite
        a été redécoupée le 2026-10-21 (voir plus bas) : L3.3 la couche
        dialogue, L3.4 les histoires sans cadre, L3.5 les autres applications
        du téléphone.
        - **L3.1 — fait (2026-10-20).** Le hub liste l'histoire d'exemple et
          celles de Create Your Own, avec la partie en cours ; « Nouvelle
          partie » et « Continuer » ouvrent l'écran de jeu : la scène (fond
          uni), le téléphone et ses fils de messages, la couche de dialogue,
          et à côté ce qu'attend l'histoire (résumé d'une épreuve, action,
          réponse attendue, fin). Le moteur garde dans l'historique les
          répliques vues et le texte des réponses (`Happening::Said`,
          `Replied.text`), et reconstruit l'écran depuis l'état seul
          (`view.rs`) : une partie reprise montre ce qui avait été vu.
          L'histoire d'exemple est embarquée (`sample.rs`, testé contre le
          dossier). Les parties sont dans `app_config_dir/story/saves/`.
          **Décidé avec l'utilisateur** : le découpage ; une partie par
          histoire, écrite après chaque geste (les emplacements et le
          rechargement viendront plus tard) ; l'histoire d'exemple en plus
          de celles de l'auteur.
          **Choisi sans demander** : une histoire avec des erreurs de
          vérification ne se lance pas ; chaque commande relit l'histoire et
          la sauvegarde (rien en mémoire entre deux gestes), donc une histoire
          modifiée dans le studio se joue telle quelle ou refuse la partie
          avec la raison ; écriture par fichier temporaire renommé ; la partie
          d'une histoire de l'auteur est `saves/<id>-<empreinte du dossier>.json`
          (deux copies d'une histoire ne partagent pas leur partie : la
          déplacer fait donc perdre la partie), celle de l'exemple
          `saves/builtin/sample.json` ; une partie qui ne peut plus reprendre
          (histoire modifiée, fichier illisible) reste listée avec sa raison,
          et « Nouvelle partie » demande quand même avant de la remplacer ;
          l'histoire est vérifiée au début d'une partie et à sa reprise, pas à
          chaque geste ; un même geste demandé deux fois de suite (double
          clic) n'est joué qu'une fois ; livrer à nouveau un contenu le rend
          « non vu » (le moteur oubliait déjà ses réponses) ; une ancienne
          livraison d'un contenu compte comme lue ; le format de sauvegarde
          reste le 1 (l'historique gagne une variante et un champ, une partie
          écrite avant se relit) ; un fil par expéditeur, le plus récent en
          haut, marqué non lu tant qu'un message n'est pas ouvert ou qu'une
          réponse est attendue (pastille bleue, le rouge a son barème) ;
          ouvrir un fil marque ses messages vus ; le dialogue en cours est le
          dernier livré, montré tant qu'il attend une réponse ou n'a pas été
          lu jusqu'au bout ; une action du joueur est une carte avec un
          bouton « Fait » ; l'exemple n'a pas ses portraits (initiales) ;
          « Quitter » ne demande rien, tout est déjà enregistré.
          **Limites connues** : pas encore de lancement de course (L3.2) ;
          les autres types de contenu ne sont que nommés dans le téléphone
          (L3.3) ; une histoire sans cadre n'a rien pour ses messages (L3.4) ;
          la date d'une partie n'est pas montrée dans le hub ; le jeu n'a pas
          été lancé à l'écran.
        - **L3.2 — fait (2026-10-20).** « Aller à l'épreuve » paie la tentative
          puis lance la session par le lancement de l'écran de session
          (`startSession`, porte Steam, pilote et livrée du joueur). La
          session part des réglages du joueur pour ce type (les presets de
          l'écran de session) et prend ceux de l'événement par-dessus
          (`story/race.ts`, pur et testé ; `raceLaunch.ts` lit les fichiers).
          Au retour du jeu, le résultat (`race_out.json`, L0) devient celui du
          moteur ; une session restée en cours à la fermeture de Pit Box est
          relue à l'ouverture. Refactoring en passant : `defaultSetup()` sorti
          de `Launch.svelte` (commit à part).
          **Choisi sans demander** : une course part sur la grille, sans essais
          ni qualification (l'auteur règle le départ) ; contre-la-montre =
          hotlap, essai = practice ; météo de l'événement, sinon celle du
          joueur pour ce type, sinon ciel clair ; le niveau de l'événement est
          celui de tous les adversaires anonymes (écart 0) ; sans `grid` ni
          `opponents`, le nombre habituel du joueur (preset, sinon 7) ; un cran
          d'aide = 2 points, jamais sous 70 ; la session décisive est la
          course d'une course, la dernière sinon ; une course est finie sans
          abandon, une autre session avec un tour ; un pilote nommé est
          retrouvé par le nom que la grille lui a donné, pas par sa place (le
          lancement écarte une voiture qui ne peut pas rouler, ce qui décale
          les suivantes), et compte battu s'il finit derrière ou abandonne,
          jamais si le joueur abandonne ; un résultat dont le circuit ou la
          voiture du joueur n'est pas celui de l'épreuve n'est pas pris (une
          session lancée ailleurs entre-temps) ; l'heure du lancement est
          gardée à côté de la sauvegarde (`.launched`), et un relancement
          avant résultat garde la première ; sans résultat, quelle qu'en soit
          la raison (jeu fermé tôt, jamais démarré, lancement échoué) :
          « Relancer » (sans payer) ou « Abandonner » (non fini) ; le bouton
          est le rouge de l'écran, comme le lancement de session.
          **Limites connues** : rien n'a été lancé en vrai (pas de jeu ici) :
          la session construite, le retour du résultat et les noms de pilotes
          dans la grille sont à vérifier en jeu - en particulier que
          `race_out.json` rend bien le nom posé pour chaque adversaire, dont
          dépend « finir devant » ; deux pilotes du roster au même nom
          affiché se confondraient ; les épreuves annexes ne
          se lancent pas encore (aucun écran ne les montre) ; le dernier
          résultat n'est pas affiché sur la carte (seules les réactions du
          téléphone le disent).
        - **Retours sur l'éditeur (2026-10-21)**, demandés par l'utilisateur
          après un premier essai : la fiche d'un événement en deux colonnes,
          une note d'aide à droite de chaque bloc (`HelpNote`, l'encadré du
          thème ; `EffectsHelp` pour la syntaxe des effets et les noms de
          l'histoire) et ses vérifications à droite de son nom ; « Copier
          l'exemple » dans Create Your Own.
          **Choisi sans demander** : les notes sont toujours visibles (pas de
          bouton pour les masquer) ; le tableau des adversaires prend les deux
          colonnes et n'a pas de note ; sous 820 px de fiche, une seule
          colonne ; les vérifications de la section restent en bas quand
          aucun événement n'est affiché ; la copie de l'exemple garde son id
          (`sample`) et va dans un dossier vide, comme une histoire neuve.
          Écart assumé avec la règle « un libellé n'explique jamais son
          fonctionnement » : ces notes sont la documentation d'un langage
          d'auteur (la syntaxe des effets), demandée explicitement.
          **Reste** : les autres écrans du studio (Fil, Monde, Pilotes,
          Contenus) gardent leurs vérifications en bas et n'ont pas de notes ;
          les effets d'un nœud Beat (Fil) mériteraient la même aide.
        - **Suite de L3 — redécoupée et décidée avec l'utilisateur
          (2026-10-21)**, à partir de ses notes « couche dialogue et
          histoires sans cadre ». L'ordre est libre : le plus simple pour le
          développement. **À faire** :
          - **L3.3, la couche dialogue — fait (2026-10-21).** Au début d'un
            dialogue, le cadre et la carte d'attente glissent sous l'écran, le
            flou de la couche de fond passe de 6 à 1 px, puis la scène
            (`DialogueStage` nu, sans fond ni bordure) apparaît en fondu ; à
            la fin, le cadre remonte. Le « Journal » de la barre relit les
            dialogues passés sur la scène, réponses choisies comprises.
            **Choisi sans demander** : le dialogue garde le 16:9 de l'aperçu
            (même composition pour l'auteur et le joueur), aussi grand que la
            scène le permet ; il prend le clavier dès qu'il s'ouvre ; la
            flèche gauche revient d'une réplique (en jeu comme au journal) ;
            au journal, une réponse choisie est une page à elle, au nom de
            « Vous », personne ne parlant sur scène ; le journal liste du plus
            récent au plus ancien, avec la date telle que l'histoire l'affiche
            et l'heure, et les personnages présents ; un dialogue sans
            réplique n'y figure pas ; son bouton est grisé pendant un
            dialogue ; Échap revient à la liste puis ferme (le B de la manette
            aussi) ; aller au bout d'un dialogue relu ramène à la liste ;
            fondu de 250 ms après 200 ms, glissement de 350 ms ; pas
            d'éclaircissement de la scène en plus du flou.
            **Limites connues** : sur le fond uni d'aujourd'hui, le flou ne
            se voit pas (il attend les scènes) ; pas vu à l'écran.
          - **L3.4, les histoires sans cadre — fait (2026-10-21).** Un
            contenu qu'aucun cadre ne peut montrer attend dans l'état
            (`State::held`, sauvegardé, absent des parties écrites avant) et
            sort au Beat qui pose un cadre capable de le montrer ; la carte
            d'épreuve est en tête des messages du téléphone (« Prochaine
            épreuve »), sur la scène sans cadre ; un nœud Action atteint sans
            cadre est signalé. L'exemple a son chapitre 3 sans cadre.
            **Décidé avec l'utilisateur** : en attente, un contenu n'est pas
            livré (`content.<id>.delivered` reste faux) ; plusieurs sortent
            dans l'ordre d'arrivée, datés de leur affichage ; la carte
            d'épreuve dans le téléphone avec un cadre, sur la scène sans ; une
            action sans cadre signalée, « Fait » en secours ; le chapitre 3
            de l'exemple et ses tests.
            **Choisi sans demander** : un nœud Message dont le contenu attend
            ne retient pas le fil (rien ne pourrait y répondre ; les
            vérifications l'annonçaient déjà) ; un contenu réactif en attente
            compte comme parti, il n'est pas remis en attente à chaque
            vérification ; à sa sortie, un contenu réactif n'est pas revérifié
            (il était arrivé, il attendait seulement de quoi s'afficher) ; il
            sort avant les effets et l'avance du temps du Beat qui pose le
            cadre (le cadre est posé avant les effets) ; l'aperçu de l'éditeur
            joue un contenu même sans cadre pour le montrer ; une partie qui
            attend un contenu que l'histoire n'a plus est refusée, avec sa
            raison ; le message de l'exemple est réactif (à l'arrivée du
            dialogue) plutôt qu'envoyé par un Beat, pour que l'exemple reste
            sans avertissement ; l'avertissement d'une action sans cadre dit
            « sur certains chemins » comme celui d'un contenu sans cadre ; une
            épreuve qui se met à attendre ramène le téléphone d'un fil ouvert
            à la liste des messages, qu'elle coiffe ; la flèche gauche est
            sans effet le temps qu'une réponse revienne.
            **Limites connues** : pas vu à l'écran ; aucune indication au
            joueur qu'un message attend son téléphone (c'est voulu : il
            n'existe pas encore pour lui) ; un contenu réactif `each_time`
            redevenu vrai pendant qu'une première arrivée attend ne repart
            pas une seconde fois (comme pendant un délai) ; rien ne signale
            un contenu qui attendrait encore à la fin de l'histoire ; un
            message du fil mis en attente perd ses sorties par réponse (le
            nœud est déjà quitté), ce que l'avertissement « attendra un
            cadre » annonce sans le détailler.
          - **L3.5, les autres applications du téléphone — fait
            (2026-10-21).** Un écran d'accueil d'applications : Messages,
            Mail (boîte de réception), Actualités et Réseaux (fils), Banque
            (relevé, sous le solde). Les modèles (`MailView`, `FeedView`,
            `StatementView`) servent aussi à l'aperçu de l'éditeur.
            **Choisi sans demander** : une application apparaît avec son
            premier contenu, Messages toujours ; le téléphone s'ouvre sur
            Messages (la prochaine épreuve y est) et y revient quand une
            épreuve se met à attendre ; chaque application porte le nombre de
            contenus non lus ou en attente de réponse, et son retour à
            l'accueil une pastille quand une autre en a ; un mail est lu à
            l'ouverture, un fil ou un relevé en entier dès qu'il est ouvert ;
            les articles vont dans Actualités, les posts dans Réseaux, deux
            applications du même modèle ; une vidéo, un appel, une annonce et
            une entrée d'agenda restent nommés dans Messages (pas
            d'application encore : la vidéo attend les cinématiques, l'annonce
            les catalogues) ; un mail n'a pas d'objet (le format n'en a pas),
            sa première ligne en tient lieu dans la liste ; une ligne de relevé
            est le texte du contenu, le montant dans les mots de l'auteur ;
            les icônes sont les initiales du nom de l'application, dans le
            thème par défaut.
            **Limites connues** : pas vu à l'écran ; l'exemple n'a ni article
            ni relevé (Actualités et Banque n'y apparaissent pas).
      - **L3b, le roman visuel — découpé en cinq sous-lots (2026-10-23)**,
        à la demande de l'utilisateur avant L4 : L3b.1 la lecture d'un
        dialogue (historique, avance rapide, avance automatique) ; L3b.2 la
        reprise en plein dialogue ; L3b.3 les illustrations ; L3b.4 les
        transitions ; L3b.5 la vue en graphe du fil.
        - **L3b.1 — fait (2026-10-23).** Une barre au coin de la scène :
          Historique, Avance rapide, Auto et sa vitesse.
          **Choisi sans demander** : l'historique couvre tous les dialogues
          joués, pas seulement celui en cours, et s'ouvre aussi à la molette
          vers le haut ; il suspend l'avance automatique ; l'avance rapide
          se fait au bouton ou Ctrl maintenu (l'usage des romans visuels), à
          une réplique toutes les 70 ms, et s'éteint d'elle-même sur une
          réplique nouvelle, un choix ou la fin ; une réplique est « lue »
          quand le joueur l'a dépassée dans cette conversation ou qu'une
          livraison précédente du même contenu l'a dite (même personnage,
          même texte) ; l'avance automatique attend 1 s plus 45 ms par
          caractère (×1,6 en lente, ×0,55 en rapide), ne ferme jamais un
          dialogue et reste allumée d'un dialogue à l'autre ; la vitesse
          est un réglage du joueur dans `ui_prefs.json`
          (`pitbox.story.autoSpeed`), « normale » par défaut ; un clic sur
          la barre ne prend pas le clavier à la scène.
          **Limites connues** : pas vu à l'écran ; l'aperçu de l'éditeur et
          le journal n'ont pas la barre.
        - **L3b.2 — fait (2026-10-23).** La réplique lue est gardée à côté
          de la partie (`saves/…reading`, comme `.launched`) et une partie
          rouverte en plein dialogue y reprend.
          **Choisi sans demander** : un fichier à côté de la sauvegarde
          plutôt que dans l'état du moteur (la réplique lue est l'affaire de
          l'écran, le moteur joue d'un choix à l'autre ; le simulateur n'en a
          que faire) ; écrit 0,4 s après la dernière réplique, tout de suite
          en quittant la partie ; un échec d'écriture est journalisé et
          coûte au pire un dialogue repris à sa première réplique ; la
          position ne vaut que pour le même contenu livré au même rang (une
          nouvelle livraison repart du début) ; les répliques d'avant la
          position comptent comme lues pour l'avance rapide.
          **Limites connues** : le réglage `saves` de l'histoire
          (sauvegarde par jour ou emplacements, rechargement) n'est toujours
          pas appliqué : quand il le sera, chaque emplacement devra porter
          sa position ; pas vu à l'écran.
        - **L3b.3 — fait (2026-10-23).** Type de contenu `illustration`
          (moteur, éditeur, aperçu, jeu) : une image de `media/` en plein
          cadre de scène, son texte dans une boîte en bas, fermée d'un clic.
          L'exemple en a une à l'arrivée de la course 03.
          **Choisi sans demander** : la clé `picture` (chemin dans `media/`,
          vérifié comme un portrait), obligatoire et réservée à
          l'illustration ; une illustration ne propose pas de réponse
          (erreur) et ne retient donc jamais le fil ; elle n'a pas besoin de
          cadre ; la scène joue dialogues et illustrations **dans l'ordre
          d'arrivée**, le premier non fermé d'abord — avant, seul le dernier
          dialogue jouait, et un dialogue plus ancien encore non lu ne se
          montrait jamais (l'attendu du test correspondant a changé, voulu) ;
          l'image couvre la scène (recadrée plutôt que bordée) ; tout le
          texte s'affiche d'un coup ; le journal et l'historique ne
          reprennent pas les illustrations ; l'exemple joué depuis Pit Box
          n'a pas ses médias, son illustration n'a donc que son texte (comme
          ses portraits, des initiales).
          **Limites connues** : pas vu à l'écran.
        - **L3b.4 — fait (2026-10-23).** Clé `transition` (`fade`, le
          défaut, non écrit ; `cut`) sur un dialogue ou une illustration, et
          étiquette Ink `#leave` (le personnage quitte la scène après sa
          réplique) ; éditeur (choix Fondu / Coupe, case « Sort » par
          réplique), aperçu et jeu. L'exemple a les deux.
          **Choisi sans demander** : une seule option par contenu plutôt
          qu'une par geste (entrée, sortie, changement d'expression) : la
          même pour l'apparition du dialogue, ses portraits et ses visages,
          ce qui garde un format court tant qu'aucune histoire ne demande
          plus fin ; fondu de 200 ms pour un portrait ou un visage, celui de
          la couche (250 ms) inchangé ; « coupe » = sans délai ni fondu ;
          l'entrée d'un personnage n'a pas d'étiquette (il entre en parlant,
          ou présent dès le début) ; un personnage sorti revient s'il parle
          à nouveau ; « entre les scènes » attend les scènes.
          **Limites connues** : pas vu à l'écran ; aucune transition dans
          le journal (relecture) ni entre deux contenus du téléphone ; un
          personnage revenu après `#leave` reprend la première place libre
          et un visage neutre (pas ceux qu'il avait), sauf étiquettes sur sa
          réplique ; un `#leave` sur la dernière réplique ne change rien (le
          dialogue se ferme).
        - **L3b.5 — fait (2026-10-24).** « Colonne / Graphe » dans l'en-tête
          du fil : le chapitre en carte, en lecture seule (`flowGraph.ts`,
          `FlowGraph.svelte`).
          **Choisi sans demander** : la mise en page est faite maison (environ
          150 lignes, testées) plutôt qu'une bibliothèque de
          graphes : un chapitre a quelques dizaines de nœuds, et une
          dépendance de plus pour ça ne se justifie pas ; un nœud est sur la
          rangée de son plus long chemin d'entrée ; une flèche qui saute des
          rangées passe par un point de passage qui prend sa place dans
          chaque rangée, si bien que les branches restent côte à côte ; une
          boucle est une flèche de retour en pointillés à droite ; la sortie
          vers un autre chapitre est une boîte en pointillés ; la flèche
          d'échec est jaune, les autres grises ; les conditions d'un cas
          s'affichent sur sa flèche, coupées à 28 caractères ; le choix de
          vue n'est pas retenu (on revient en colonne en rouvrant) ; le
          panneau du nœud ne s'ouvre pas en vue graphe.
          **Limites connues** : pas vu à l'écran ; un graphe très large
          défile en largeur sans réduction ; les flèches peuvent encore se
          croiser (un seul passage de réordonnancement par sens).
        - **L3b terminé.**
      - **L'histoire d'exemple, avant L3c (2026-10-24).** La spec ajoute
        « The sample shows how everything is made » : chaque lot qui donne
        quelque chose à l'auteur en met un exemple dans l'histoire d'exemple,
        contenu et médias, et Story Mode la joue avec ses images.
        - **Fait** : les répliques sans la marque `[line]` ; des voitures et
          des circuits du jeu de base (Magione, Imola, Mugello, Vallelunga
          `club_circuit` ; Abarth 500, Lotus Elise SC, BMW M3 E30, BMW 1M),
          vérifiés par un test dans `docs/kunos_content_dates.json` — les
          liveries et le layout, absents de la table, ont été vérifiés sur
          une install ; la liste des fichiers embarqués dressée par
          `story-engine/build.rs` ; les médias de l'exemple servis par le
          protocole `storymedia` (`story/media.rs`), depuis les octets
          embarqués, sans rien écrire sur disque ; `sample/media/CREDITS.md`.
        - **Choisi sans demander** : CC0 pour les fichiers faits pour Pit Box
          (un auteur qui copie l'exemple les réutilise sous la licence de son
          choix) ; `CREDITS.md` vit dans `media/`, donc une copie de l'exemple
          l'emporte avec les images ; `storymedia` ne sert pas les plages
          (`Range`) : à ajouter avec la première vidéo de scène.
        - **Fait (2026-10-24)** : les portraits, l'illustration et les trois
          scènes sont des images générées par IA, fournies par l'utilisateur et
          créditées comme telles. Qui fait
          quoi, avec noms et tailles : la liste ci-dessous.
      - **Écarts entre la spec (habillages, L3c, L3d) et le code, relevés le
        2026-10-24.** Rien de contradictoire : tout ce qui manque est attribué
        à L3c ou L3d.
        - Le type `document` n'existe pas (moteur, contrôles, éditeur) ;
          `on_scene()` ne couvre que le dialogue et l'illustration.
        - Modèles présents : fil, boîte de réception, fil d'actu (`list`),
          relevé, et la scène. Absents : agenda, catalogue (L6), les
          layouts `page` et `letter`, l'écran d'appel.
        - Le cadre `phone` déclare montrer tous les types (`frame.rs`), mais
          l'appel, la vidéo, l'annonce et l'entrée d'agenda n'y ont pas d'app :
          ils sont livrés et nommés dans Messages.
        - `frames/` et `scenes/` sont ignorés à la lecture (`load.rs`, `READ`) ;
          un Beat n'a pas de `scene` ; la `scene` d'un dialogue est un nom
          libre, non vérifié.
        - Rien des habillages : ni `frames.yaml`, ni emplacements, ni 9-slice,
          ni polices ; le téléphone est dessiné en CSS au thème de l'app.
        - L'exemple n'a ni scène, ni habillage, ni second téléphone, ni journal
          en page, ni appel, ni agenda.
      - **Les médias de l'exemple : qui les fait (validé le 2026-10-24).**
        Tailles de référence de la spec : écran du téléphone large de 1080 px,
        scène en 1920 × 1080.
        - **Faits par Claude** (dessinés par programme, CC0), avec L3d :
          les corps des deux téléphones et leurs fonds d'écran abstraits, les
          icônes d'app (192 × 192), les bulles, l'en-tête et le bouton de
          réponse en 9-slice, la manchette d'un journal inventé, les planches
          du kit de départ (PNG et SVG), et les sons d'interface simples
          (bips synthétisés). La police : une police OFL existante (Inter pour
          le téléphone, Playfair Display pour le journal), à télécharger avec
          l'accord de l'utilisateur.
        - **À trouver par l'utilisateur** (photos, visages, lieux réalistes ;
          CC0, ou une licence qui permet la redistribution ; sans marque, logo
          ni personne réelle), dans `sample/media/` :
          `portraits/friend_neutral.png` et `portraits/friend_happy.png`
          (800 × 1200, fond transparent, coupés à la taille, en bas de
          l'image) ; `illustrations/finish_line.png` (1920 × 1080) ;
          `scenes/bedroom.webp`, `scenes/garage_day.webp`,
          `scenes/garage_night.webp` (1920 × 1080) ; `scenes/garage.ogg`
          (boucle d'ambiance sans couture, 20 à 60 s) ;
          `documents/race_photo.webp` (1200 × 800, une course sans livrée
          reconnaissable).
      - **L3c, les scènes — découpage validé (2026-10-24).**
        - **L3c.1, le moteur — fait (2026-10-24).** `scenes/scenes.yaml`
          lu (`scene.rs`), le lieu courant, la variante imposée, la météo et
          l'humeur dans l'état (champs ajoutés, absents d'une ancienne
          sauvegarde), posés par `start.scene` et les Beats ; la `scene`
          d'un dialogue devient un lieu vérifié ; la vue joueur porte la
          scène courante et celle d'un dialogue (`PlayView.scene`,
          `SeenItem.scene`), que rien n'affiche encore ; `story-tool` dit les
          changements de lieu. Exemple : la chambre au départ, le garage
          après la visite (chapitre 1), le dialogue du chapitre 3 au garage
          de nuit, une variante « tendue » par l'humeur, le jour imposé une
          semaine plus tard, retour à la chambre avec le téléphone. Les
          images sont des dégradés provisoires ; l'ambiance attend
          `scenes/garage.ogg`. **Depuis (2026-10-24)** : l'utilisateur a
          fourni `scenes/garage.mp3` (37 s en boucle, 120 kb/s, 570 Ko),
          branché sur le garage. Un premier titre de Pixabay a été écarté : sa licence interdit de distribuer le
          fichier tel quel, ce que font le dépôt public et « Copier
          l'exemple ». Remplacé par « Parking Garage - Ambiance, Electrical
          Hum 2 » de sndadv (Freesound, CC BY 4.0, crédité). **Reste** :
          l'ancien fichier est encore dans l'historique local non poussé
          (`8afe066`) ; il doit en sortir avant le prochain push.
          **Choisi sans demander** (dans la spec) : la première variante qui
          convient, dans l'ordre du fichier, la dernière en repli ; saisons
          de l'hémisphère nord, tranches horaires 5 h / 12 h / 18 h / 22 h ;
          `none` efface météo et humeur ; une variante imposée ne vaut que
          pour le lieu courant et tombe quand un Beat repose un lieu ; une
          sauvegarde d'avant les scènes reprend sans lieu ; flou par défaut.
          **Choisi sans demander** (détails) : une variante a un `id`
          obligatoire ; la scène propre d'un dialogue se calcule sur l'état
          du moment, pas sur celui de son arrivée ; les erreurs de `scenes/`
          comptent dans la section Fil de l'éditeur, faute d'écran Scènes ;
          pas de sortie moteur pour un changement de météo ou d'humeur.
          **Reste pour plus tard** : l'hémisphère sud (un réglage d'histoire) ;
          un Beat qui impose une variante sans nommer de lieu n'est vérifié
          que contre l'ensemble des lieux (le lieu courant n'est pas connu
          sans jouer) : imposée sur un lieu qui ne l'a pas, elle est ignorée
          sans un mot.
        - **L3c.2, le joueur — fait (2026-10-24).** Le fond de `PlayScreen`
          est la scène (`player/SceneView.svelte`) : image ou boucle vidéo,
          un calque par image pour que deux tiennent pendant un fondu, flou
          par calque (`player/scene.ts`) ; l'ambiance
          (`player/SceneAmbient.svelte`, fondu de volume d'une seconde) et
          son bouton muet (`pitbox.story.ambientMuted` dans `ui_prefs.json`).
          `storymedia` sert vidéos et sons, par plages (`byte_range.rs`,
          partagé avec `carpreview`). L'aperçu de l'éditeur montre un
          dialogue devant son propre lieu.
          **Choisi sans demander** (dans la spec) : la coupe d'un dialogue
          vaut aussi à sa sortie ; la scène apparaît sans fondu à
          l'ouverture ; le journal relit devant le lieu courant, pas devant
          celui du dialogue relu ; l'aperçu ne montre que le lieu propre du
          dialogue, muet. **Choisi sans demander** (détails) : flou de 6 px
          derrière le cadre, 1 px quand la scène occupe l'écran (les valeurs
          d'avant) ; fondu d'image de 0,6 s ; le son au volume du fichier ; le
          bouton muet n'apparaît que quand la scène a un son.
          **Pas vu** : aucune vidéo ni aucun son dans l'exemple (`garage.ogg`
          attendu) ; le fondu, la coupe et la lecture d'une vidéo par plages
          ne sont prouvés que par les tests de la logique et du protocole.
        - **L3c.3, l'éditeur — fait (2026-10-24).** L'écran Scènes
          (`ScenesEditor`, `ScenePlaceSheet`, `ScenePreview`) édite
          `scenes/scenes.yaml` (`write::scenes`) ; un lieu se renomme partout
          (`NameKind::Scene` : Beats, dialogues, départ) ; l'aperçu demande la
          variante au moteur (`story_scene_pick`, sur `scene::Moment`, le lieu
          tel qu'à l'écran) ; le panneau d'un Beat gagne lieu, variante
          imposée, météo et humeur ; la fiche d'un dialogue et le départ des
          Réglages choisissent le lieu dans une liste. Les erreurs de
          `scenes/` comptent désormais dans la section Scènes.
          **Choisi sans demander** (dans la spec) : une nouvelle variante
          s'insère avant la dernière (le cas général reste en dernier) ;
          l'id d'une variante se renomme seul, un Beat qui l'imposait est
          laissé aux contrôles ; sans lieu sur le Beat, la variante imposée
          se choisit parmi toutes celles de l'histoire ; l'aperçu est muet.
          **Choisi sans demander** (détails) : l'aperçu démarre au printemps,
          le matin, sans météo ni humeur ; l'horloge du téléphone y suit la
          tranche (09:00, 15:00, 19:30, 23:30) ; le téléphone y est réduit à
          45 % ; un lieu neuf a une variante `default` sans fichier, que les
          contrôles signalent jusqu'au choix.
          **Pas vu à l'écran** : tout l'écran ; la vignette d'une vidéo n'est
          pas montrée dans la liste des fichiers (un simple menu, images et
          vidéos ensemble).
          **Reste pour plus tard** : importer un fichier dans `media/` depuis
          l'éditeur (comme pour les portraits) ; écouter l'ambiance dans
          l'aperçu.
        - **L3c terminé** (hors du garage qui montre la voiture, ci-dessous).
        - **Hors de L3c** : le garage qui montre la voiture du joueur attend
          le garage de l'histoire (L6).
        - **Décidé avec l'utilisateur (2026-10-24)** : la météo et l'humeur
          sont des champs de Beat qui restent posés jusqu'au Beat suivant qui
          les change ; pas de condition de disponibilité en L3c, au plus
          simple : un lieu se montre quand un Beat ou un dialogue le nomme.
          Une clé `when` sur le lieu ou la variante pourra s'ajouter plus
          tard sans migration (clé ajoutée, « toujours disponible » par
          défaut). La liste des médias ci-dessus est validée.
      - **L3d, cadres et habillages — découpage validé (2026-10-24).**
        - **Décidé avec l'utilisateur** : un cadre est l'appareil que le
          personnage porte (ses téléphones, déclarés dans `frames.yaml` sur
          le genre `phone`, du plus basique au plus récent) ; le journal, la
          lettre, le JT et l'appel sur un fixe sont des contenus joués sur la
          scène, chacun avec sa mise en page (`newspaper`, `letter`, `tv`,
          `landline`). La question « un cadre dessiné à la main tient-il dans
          le modèle ? » était une erreur de la spec : il n'y aura pas de
          croquis d'auteur, les images arrivent par import. Rien n'est
          obligatoire pour un téléphone : sans image, le thème de Pit Box.
          Les polices OFL (Inter, Playfair Display) se téléchargent en
          L3d.2, avec un accord redemandé juste avant. L'éditeur saura
          importer un fichier dans l'histoire à partir de L3d.4.
        - **Pour plus tard (hors L3d)** : les notifications. Proposé : un
          style par téléphone, `banner` (bandeau en haut de l'écran avec
          icône, expéditeur et début du texte, un son, le compteur ; un clic
          ouvre l'app) ou `quiet` (un bip et le compteur, sans bandeau). En
          attendant, seul le compteur de l'app existe.
        - **L3d.1, le format et le moteur — fait (2026-10-24).**
          `frames/frames.yaml` lu (`frame.rs` : `Frames`, `FrameDecl`, `App`,
          `Template`, `Appears`) ; `Frame::can_show`, `is_known` et `apps`
          prennent l'histoire ; le Beat gagne `unlock`, l'état `unlocked`
          (absent d'une ancienne sauvegarde) ; la vue joueur porte les apps
          du cadre (`PlayView.apps`, `AppShown`) et l'aperçu d'un contenu
          son app ; le téléphone de `PhoneScreen` se dessine depuis ces apps
          (nom, icône, modèle), plus depuis une liste fixe ; les choix de
          cadre de l'éditeur offrent ceux de l'histoire ; le panneau d'un
          Beat a ses apps débloquées. Exemple : un téléphone basique
          (Messages seuls) au départ, un smartphone au chapitre 2, qui
          débloque les actualités.
          **Choisi sans demander** (dans la spec) : un cadre déclaré au nom
          de `phone` remplace celui de Pit Box ; une app `beat` apparaît au
          plus tard avec son premier item ; une app débloquée l'est dans
          tous les téléphones qui ont cet id ; sans app de messagerie,
          l'épreuve suivante est une carte sur la scène.
          **Choisi sans demander** (détails) : `frames/frames.yaml` n'est
          pas encore écrit par l'éditeur (à la main jusqu'à l'écran Cadre) ;
          ses erreurs comptent dans la section Fil ; les modèles `agenda` et
          `call` n'existent pas encore (une app qui les nomme ne se lit pas).
          **Pas vu à l'écran** : le téléphone de l'exemple aux deux étapes.
        - **L3d.2, le téléphone habillé — fait (2026-10-24).** `body`,
          `wallpaper`, `status_bar`, `sounds` dans `frames.yaml` ; les
          habillages `frames/skins/<id>/skin.yaml` (`skin.rs`), leurs
          fichiers portés par l'exemple (`build.rs`) et listés
          (`read_skin_files`) ; le Beat gagne `status` et `skins`, gardés dans
          la sauvegarde ; la vue porte `PlayView.phone` et le `skin` de chaque
          app ; `PhoneFrame` place l'écran dans l'image du corps, dessine la
          barre d'état et le fond d'écran, et porte l'habillage par le
          contexte `phoneDress` (`skins.ts` : couleurs en jetons de l'app,
          emplacements en `border-image`) ; la police passe par la commande
          `story_skin_font` ; `storymedia` sert les fichiers d'un habillage
          de l'exemple (`/file/`). Les contrôles des cadres et des habillages
          sont dans `validate/frames.rs`. Exemple : les deux corps, un fond
          d'écran, cinq icônes, deux sons, l'habillage `chat_blue` (bulles,
          bouton de réponse, Inter) et `chat_night` (couleurs seules) posé
          au retour du téléphone ; la batterie à 64 %, puis 9 % sans Wi-Fi.
          **Choisi sans demander** (dans la spec) : le téléphone dessiné à
          640 px de haut ; par défaut une batterie pleine, quatre barres et
          le Wi-Fi ; un `date` vide rend la date de l'histoire ; les sons du
          téléphone coupés par le même bouton « Son » que l'ambiance, qui
          s'affiche aussi pour eux ; une image de corps qui ne se charge pas
          laisse le téléphone dessiné.
          **Choisi sans demander** (détails) : la police lue par commande
          (une police d'une autre origine exige CORS) ; les couleurs d'un
          habillage posées sur les jetons de l'app (`--txt`, `--blue`…) plutôt
          qu'une règle par vue ; les médias de l'exemple dessinés par un
          script Python hors du dépôt (à ranger avec le kit, L3d.5) ;
          l'habillage du dialogue (zone de texte, plaque du nom) va avec les
          autres habillages de la scène, en L3d.3 ; la barre d'état et les
          habillages s'écrivent à la main jusqu'à l'écran Cadre.
          **Pas vu à l'écran** : tout le rendu (corps, barre d'état, 9-slice,
          police, sons).
          **Réglé avec l'utilisateur (2026-10-24)** : les six images qu'il a
          remplacées sont générées par IA ; `CREDITS.md` le dit, sous CC0
          pour ce qui peut en relever - la ligne sert au registre des
          permissions de L4 plus qu'à créditer quelqu'un.
        - **L3d.3, les modèles qui manquent.** En deux temps.
          **L3d.3a, l'agenda et l'appel — fait (2026-10-24).** Les modèles
          `agenda` (entrées de calendrier) et `call` (l'écran d'appel) ;
          le téléphone de Pit Box gagne Téléphone et Agenda ; `CallsApp`
          (liste, puis l'appel : qui appelle, la conversation dite, ses
          réponses), `AgendaView` (entrées sous leur date, la plus ancienne
          en tête) ; leurs emplacements d'habillage. Exemple : le smartphone
          a ses apps Téléphone et Agenda ; au chapitre 2, une entrée
          d'agenda (la course de Mugello) et un appel de l'ami qui attend sa
          réponse.
          **Choisi sans demander** : l'écran d'appel montre la conversation
          en fil (comme un message, sous un « En ligne »), pas sur la scène à
          16:9 du dialogue ; un appel ouvert compte comme décroché (vu) ;
          l'agenda se lit en entier à l'ouverture, comme un relevé.
          **L3d.3b, sur la scène — fait (2026-10-24).** Le type `document`
          (`layout` : `newspaper`, `letter`) ; la vidéo et l'appel tombent
          sur la scène quand le cadre n'a pas d'app pour eux
          (`ContentType::falls_to_scene`, `frame::on_scene_as`) ; le cadre au
          moment de la livraison est gardé dans l'historique
          (`Happening::Delivered.frame`) ; `SeenItem.staged_as` et `skin` ;
          les modèles d'habillage de la scène (`dialogue`, `newspaper`,
          `letter`, `tv`, `landline`) et leurs emplacements, portés par
          `SceneSkin` ; `DocumentView`, `TvView` ; le fixe joue le dialogue
          avec l'appelant présent. La fiche d'un contenu choisit la mise en
          page, l'image d'un document ou d'une vidéo, et l'habillage
          (`OpenStory.skins`). Exemple, au chapitre 3 sans téléphone : le
          journal du lendemain (habillage `gazette`, Playfair Display), le
          JT, une lettre du sponsor et l'appel d'un parent sur le fixe, qui
          attend sa réponse.
          **Choisi sans demander** (dans la spec) : une lettre par défaut ;
          le journal prend le premier vers comme titre et le reste en deux
          colonnes, le nom de l'expéditeur en manchette (d'où deux
          personnages de l'exemple qui n'en sont pas : le journal et la
          chaîne) ; un document n'offre pas de réponse ; une sauvegarde
          d'avant relit avec le cadre du moment.
          **Choisi sans demander** (détails) : la couleur de fond d'un
          habillage pose aussi `--bg` (les zones de texte de la scène) ; le
          fixe se signale par un « ☎ Au téléphone fixe » en coin de scène.
          **Pas vu à l'écran** : le journal, la lettre, le JT, le fixe et
          leurs habillages.
        - **L3d.4, l'écran Cadre — fait (2026-10-24).** La section Cadres
          du Studio (`FramesEditor`, `FrameSheet`, `SkinSheet`,
          `FramePreview`) ; l'éditeur écrit `frames.yaml` et les
          `skin.yaml` (`write::frames`, `write::skin`), supprime un
          habillage ; l'import d'un fichier (`story/frames.rs`,
          `story_import_file`, `FilePick`) ; les contrôles par les images
          (`image_checks`, la crate `image` gagne le WebP) ; `OpenStory`
          porte les habillages, leurs fichiers et la table des modèles du
          moteur (`templates`) ; le panneau d'un Beat règle la barre d'état
          et les habillages (`BeatPhone`).
          **Choisi sans demander** (dans la spec) : l'import par un bouton,
          pas par glisser-déposer (un fichier lâché sur la fenêtre installe
          un mod partout dans Pit Box) ; fichiers d'un téléphone dans
          `media/frames/<id>/`, d'un habillage dans son dossier ; un nom pris
          par un autre fichier reçoit un numéro, jamais d'écrasement ; l'id
          d'un téléphone ne se renomme pas ; supprimer un habillage laisse
          ses images ; seuils : icône sous 96 px, fond sous la moitié de sa
          largeur de référence, fond d'écran à plus de 5 % de la forme de
          l'écran.
          **Choisi sans demander** (détails) : un nouveau téléphone part
          avec une app Messages ; l'écran d'un corps choisi part à
          1080 × 2340 en attendant les vraies mesures ; l'aperçu d'un
          habillage de scène prend des textes d'exemple de l'interface.
          **Corrigé en passant** (commit à part) : l'écran Scènes
          n'enregistrait pas `scenes.yaml` depuis L3c.3.
          **Pas vu à l'écran** : tout l'écran Cadres et le panneau d'un Beat.
        - **L3d.5, le kit et le guide — fait (2026-10-24).** Le kit de
          départ : une planche par modèle, dessinée par le moteur à côté de
          la table des emplacements (`story_engine::kit`), un test les tient
          ensemble ; l'écran Cadres l'enregistre (« Kit de départ… ») en SVG
          et en PNG, le PNG rendu par la page (`kit.ts`, canvas). Le guide
          d'auteur, `docs/story/authoring/` (index et kit, téléphones et
          habillages, scènes). Le script des médias de l'exemple rangé dans
          `scripts/story-sample-media.py` (Pillow et ffmpeg), avec les
          icônes et les sons ajoutés depuis.
          **Choisi sans demander** : la géométrie des planches (place et
          taille de chaque emplacement, marges suggérées : 48 px pour une
          bulle, 60 pour une zone de texte de scène…) ; le titre et la légende
          dans un bandeau au-dessus du dessin, qui garde ses coordonnées ;
          les planches en anglais, comme le guide ; le PNG rendu côté page
          plutôt qu'avec une dépendance Rust de plus.
          **Pas vu à l'écran** : le bouton du kit et les fichiers enregistrés
          (les planches, elles, ont été regardées une à une).
        - **L3d terminé.**
      - **L4, les histoires en paquets — découpage validé (2026-10-25).**
        - **Décidé avec l'utilisateur** : un paquet est un **manifeste et un
          zip par élément** (l'histoire, puis chaque voiture et chaque
          circuit), chacun avec sa taille et son SHA-256 ; un `.pitstory` est
          le même ensemble en un seul fichier. Les fichiers de l'histoire
          s'installent dans `app_config_dir/story/installed/<id>/` ; voitures
          et circuits par l'import ordinaire quand le joueur ne les a pas ; une
          version différente chez le joueur est jouée telle quelle et
          signalée, la substitution le temps d'une session venant avec L4.5.
          Le registre des permissions : un `credits.yaml` par dossier qui
          voyage (`media/`, chaque habillage, qui garde ainsi ses crédits
          quand on le copie) et les voitures et circuits dans
          `package/manifest.yaml` ; un fichier embarqué qu'aucune ligne ne
          couvre, ou une ligne ni `granted` ni `not_needed`, bloque la
          construction. Une mise à jour vérifie la partie en cours avant de
          remplacer quoi que ce soit, et demande si elle ne reprendrait pas.
          Pour plus tard : la liste de dépendances (avec les sources de la
          page Online), les configs CSP embarquées (`gamebackup.rs`), un lien
          `pitbox://`.
        - **L4.1, installer un `.pitstory` — fait (2026-10-25).** Le format
          (`story_engine::package` : manifeste, élément reproductible,
          `carried`, `valid_id`, `pack`) ; `story-tool pack` fabrique un
          paquet en attendant l'écran Paquet ; l'installateur
          (`story/packages.rs`) : copie de l'élément avec son empreinte
          vérifiée, dépaquetage dans un dossier d'attente, contrôles, puis
          échange avec l'ancienne version, rattrapé à la lecture suivante de
          la liste s'il s'arrête à mi-chemin ; la source `Installed` de Story Mode, sa sauvegarde
          (`saves/installed/<id>.json`) ; « Installer une histoire… » et
          « Désinstaller » dans le hub.
          **Choisi sans demander** (dans la spec) : ce qu'un paquet emporte
          est une liste fermée des dossiers d'une histoire (le reste du
          dossier de l'auteur, `.git` compris, reste dehors) ; une même id
          est une mise à jour quelle que soit la version, y compris une
          version plus ancienne ou la même (réinstaller répare) ;
          désinstaller garde la partie ; une partie terminée, ou qui ne
          reprenait déjà plus, ne fait rien demander.
          **Choisi sans demander** (détails) : l'élément de l'histoire est
          construit en mémoire (l'exemple pèse 5 Mo ; les voitures de L4.3
          devront passer par un fichier temporaire) ; le manifeste installé
          est gardé à côté (`<id>.package.json`) pour L4.4 ; l'empreinte du
          nom de fichier sur 16 caractères ; un id de paquet en lettres,
          chiffres, `_` et `-`, sans nom de périphérique Windows ; pas de
          barre de progression (quelques secondes au plus sans médias
          lourds) ; `zip` et `sha2` entrent dans la crate du moteur, aux
          versions de l'app (aucune crate de plus dans l'arbre).
          **Pas vu à l'écran** : le bouton, les deux confirmations, une
          histoire installée jouée avec ses médias.
        - **L4.2, le registre et la construction — fait (2026-10-25).** Le
          registre (`story_engine::credits` : ligne, permission, ce qui
          demande un crédit, couverture, ce qui bloque) ; l'écriture
          canonique d'un registre (`write::credits`) ; la section Paquet du
          Studio (`PackageEditor`, `story/package.ts`) : registres, lignes,
          fichiers sans crédit, « Construire le paquet… »
          (`studio::build_package`) ; `story-tool pack` vérifie aussi le
          registre ; les copies du Studio emportent `media/credits.yaml`.
          Les trois `CREDITS.md` de l'exemple sont devenus des
          `credits.yaml` (les mentions de `CREDITS.md` plus haut dans ce
          journal sont l'historique).
          **Choisi sans demander** (dans la spec) : ce qui demande un crédit
          est ce qu'on voit ou entend (image, vidéo, son, police), pas un
          texte de licence ni un readme ; une ligne sans auteur ou sans
          licence bloque la construction ; un fichier nommé par deux lignes
          ou une ligne qui ne nomme rien ne sont qu'un avertissement ; le
          registre bloque la construction, jamais le jeu, et ses erreurs se
          comptent à part de celles de l'histoire ; une ligne ajoutée pour un
          fichier part en « pas demandée » ; les fichiers d'une ligne se
          tapent séparés par des virgules.
          **Écart avec la proposition validée** : pas de `CREDITS.md`
          généré. Le YAML se lit tel quel, et une copie générée serait une
          seconde source à tenir à jour ; un écran de crédits côté joueur
          lira les registres le jour où il viendra.
          **Choisi sans demander** (détails) : le registre est relu à chaque
          vérification du Studio (`Checked.package`), mais seul ce qu'il dit
          est remplacé, pas les lignes en cours d'édition ; le paquet
          s'écrit par un fichier temporaire renommé ; « Construire » ouvre
          la boîte « Enregistrer sous » sur `<id>-<version>.pitstory`.
          **Pas vu à l'écran** : toute la section Paquet.
          **Repéré, non traité** : la copie « Sample story theo » de
          l'utilisateur garde son ancien `CREDITS.md` ; sa section Paquet
          listera ses médias sans crédit jusqu'à ce qu'il les remplisse (ou
          recopie l'exemple).
        - **L4.3, les voitures et circuits — fait (2026-10-25).** Le moteur
          dit ce qu'une histoire demande (`needs.rs` : circuit et voiture de
          chaque épreuve, voiture propre de chaque adversaire) ; le paquet
          gagne les éléments `car` et `track` (le dossier entier sous
          `<id>/`, écrit en flux, reproductible) et le registre
          `package/manifest.yaml` (`credits::ContentCredit`) ; ce que la
          machine possède passe par `story/holdings.rs` (bibliothèque, puis
          `content/` du jeu ; contenu Kunos et DLC par
          `kunos_dates`). Construction : ce qui n'est pas du contenu Kunos
          est pris dans la bibliothèque de l'auteur. Installation : chaque
          élément vérifié avant de poser quoi que ce soit, puis ce qui manque
          au joueur mis de côté (`.imports/`) et importé par l'import
          ordinaire depuis le hub, ce qu'il a comparé à sa version
          (`identity::content_differs`) sans jamais être remplacé. Le hub
          dit ce qui manque (« Il manque : Porsche Pack I, mod_x ») et ne
          démarre pas l'histoire ; il dit aussi quand la version du joueur
          est jouée. La section Paquet gagne le bloc Voitures et circuits.
          **Choisi sans demander** (dans la spec) : le paquet emporte la
          version en jeu chez l'auteur, son dossier entier, sans ses
          couches ; une voiture que l'auteur n'a pas bloque la construction ;
          désinstaller l'histoire laisse les mods importés dans la
          bibliothèque ; une voiture supprimée depuis revient en réinstallant
          le paquet ; une histoire à qui il manque quelque chose ne démarre
          pas, qu'elle soit installée, l'exemple ou une histoire d'auteur.
          **Choisi sans demander** (détails) : l'import des mods se lance
          depuis le hub, une archive après l'autre (un rapport chacune) ; si
          un import tourne déjà, rien n'est importé et le hub le dit ; une
          comparaison impossible compte comme la même version (journalisée) ;
          la carte d'une épreuve ne dit pas encore ce qui lui manque, c'est
          le hub qui bloque ; `story-tool pack` n'emporte que l'histoire.
          **Pas vu à l'écran** : le bloc Voitures et circuits, l'import
          depuis le hub, « Il manque » et « Ta version est jouée ».
        - **L4.4, le téléchargement et les mises à jour — fait (2026-10-25).**
          Installer depuis le lien d'un `manifest.json` (`packages/fetch.rs` :
          manifeste lu, éléments pris dans le même dossier, vérifiés après
          téléchargement, progression `story:download` et « Arrêter ») ;
          l'élément de l'histoire gardé en cache (`.cache/<id>/`), pour qu'une
          mise à jour qui ne le change pas ne le retélécharge pas ; le lien
          retenu (`<id>.source.json`) et les mises à jour cherchées à
          l'ouverture du hub (`packages/updates.rs`), avec leur poids ;
          « Publier pour un hébergement » écrit le dossier à héberger ; le
          guide d'auteur dit comment le partager (GitHub compris). Une
          voiture que le joueur a déjà n'est plus comparée octet par octet
          après extraction mais par sa **signature** (chemins et tailles,
          `package::folder_signature`, portée par le manifeste) : sans
          téléchargement.
          **Choisi sans demander** (dans la spec) : le lien est celui du
          manifeste, pas d'un `.pitstory` (un fichier se télécharge puis
          s'installe à la main) ; les éléments vivent dans le même dossier
          que le manifeste ; les mises à jour se cherchent à l'ouverture du
          hub, une requête par histoire installée depuis un lien ; une
          voiture mise à jour par l'auteur n'atteint pas un joueur qui l'a
          déjà (jamais remplacée, signalée comme autre version) ; installer
          depuis un fichier oublie le lien.
          **Choisi sans demander** (détails) : délai de 60 s sans données
          avant d'abandonner un téléchargement ; le manifeste plafonné à
          1 Mo ; « Arrêter » rend la main sans rien changer, et le dit comme
          une information, pas une erreur ; la progression au plus dix fois
          par seconde ; les éléments d'une publication précédente restent
          dans le dossier.
          **Pas vu à l'écran** : l'installation par lien, la progression,
          « Arrêter », le bouton de mise à jour, « Publier ». Prouvé par un
          serveur HTTP local dans les tests : première installation
          (manifeste, histoire, voiture manquante), aucune mise à jour quand
          rien n'a changé (le manifeste seul est demandé), puis une version 2
          qui ne télécharge que la nouvelle histoire ; un arrêt ne change
          rien.
          **Pour plus tard** : un lien `pitbox://` qui ouvre l'installation
          d'un clic depuis une page web (le protocole se déclare dans
          l'installateur).
        - **L4.5, décidé avec l'utilisateur (2026-10-25)** : maintenant, en
          deux temps. L4.5a les retouches (les couches d'une histoire),
          L4.5b la version de l'histoire le temps d'une session.
        - **L4.5a, les couches d'une histoire — fait (2026-10-25).** Une ligne
          de `package/manifest.yaml` qui nomme une couche (`layer:`) la fait
          voyager ; la construction la prend dans la bibliothèque de
          l'auteur (élément `layer`) ; chez le joueur elle est posée comme
          couche ordinaire de son mod, **éteinte** (`story/library.rs`, par
          `layers::store_layer`), notée dans `<id>.layers.json`, remplacée à
          la mise à jour, retirée à la désinstallation ; elle s'allume au
          lancement d'une épreuve de l'histoire sur ce mod et s'éteint à la
          fermeture du jeu, au démarrage suivant ou deux minutes après un
          lancement sans jeu (`story/session.rs`, `story/session.json` écrit
          avant de toucher quoi que ce soit, sur le modèle de
          `online/session_layers.rs`, dans l'autre sens). Les bascules
          passent par l'interrupteur d'une fiche (`compose::set_layer_active`,
          `compose::remove_layer`) : rien de nouveau dans `activation.rs` ni
          `deploy.rs`. Nouvelle couture : le guet du jeu de `startup.rs`
          appelle `commands::story::on_game_running`. Section Paquet : une case
          « avec l'histoire » par couche de chaque voiture et circuit.
          **Choisi sans demander** (dans la spec) : la ligne du registre est
          ce qui fait voyager une couche ; une couche peut porter sur du
          contenu Kunos ; la couche du joueur porte le nom de l'histoire
          entre parenthèses, visible et retirable sur la fiche du mod ; une
          couche qui ne s'allume pas empêche la session ; un joueur sans le
          mod ne reçoit pas sa couche.
          **Choisi sans demander** (détails) : les couches se retéléchargent
          à chaque mise à jour, même inchangées (le cache ne garde que
          l'élément de l'histoire) ; les couches d'une histoire sont des
          lignes de la table `layers` d'`overlay.sqlite` (une ligne, pas une
          colonne ni une table : le format ne bouge pas) ; la logique
          d'`online/session_layers.rs` est reprise et non partagée (deux
          endroits, à factoriser au troisième).
          **Pas vu à l'écran** : la case des couches, une couche allumée
          pendant une vraie session puis éteinte à la fermeture du jeu.
        - **L4.5b, la version de l'histoire le temps d'une session — fait
          (2026-10-25).** Une ligne de voiture ou de circuit qui dit
          `own_version: true` (case de la section Paquet) : chez le joueur
          qui en a une autre version, celle de l'histoire est téléchargée et
          gardée (`story/installed/.versions/<id>/`, notée dans
          `<id>.versions.json`) ; au lancement d'une épreuve qui roule dessus,
          le mod du joueur sort du jeu par sa propre désactivation
          (`activation::deactivate`), celle de l'histoire est posée par une
          jonction (`activation::create_junction`) ; à la fin de la session,
          la jonction est retirée par `activation::remove_junction` - qui
          refuse tout ce qui n'est pas une jonction - et le mod du joueur
          revient s'il était en jeu (`story/library.rs`, `stand_in` et
          `stand_down`). Écrit dans `story/session.json` avant de toucher quoi
          que ce soit, rendu par les mêmes trois chemins que les couches.
          **Tests d'abord, sur un vrai disque** : l'aller-retour (le mod du
          joueur en jeu, la version de l'histoire en jeu, le mod du joueur
          revenu, la bibliothèque et la copie de l'histoire intactes ; un mod
          éteint reste éteint), puis un dossier non géré jamais touché, ni à
          l'aller ni au retour.
          **Choisi sans demander** (dans la spec) : la version de l'histoire
          ne prend la place que pendant les épreuves qui roulent dessus ; un
          dossier que Pit Box ne gère pas laisse jouer la copie du joueur,
          sans bloquer la session ; la version est gardée dans les données de
          Pit Box (donc sur le disque système), retirée à la désinstallation.
          **Choisi sans demander** (détails) : la jonction plutôt que les
          hardlinks pour la version de l'histoire (un seul lien, retiré par la
          fonction gardée) ; si Pit Box s'arrête entre la sortie du mod du
          joueur et la pose de la jonction, la fin de session le remet en jeu
          (ce qui était noté avant) ; `story/session.json` n'est pas dans les
          copies de sauvegarde de l'app (contrairement à `online_layers.json`).
          **Revue de code avant le commit (`/code-review`), quatre points
          corrigés** : la fin de session rend les versions avant d'éteindre les
          couches (une couche éteinte recompose son mod, qui aurait pris la
          place de la jonction de l'histoire et laissé en jeu un mod que le
          joueur avait éteint) ; une couche sur un mod dont la version de
          l'histoire prend la place n'est pas allumée (rien avec quoi se
          composer) ; pas d'installation, de mise à jour ni de
          désinstallation tant qu'une session d'histoire n'est pas défaite ;
          `stand_in` ne rend plus l'état d'avant, noté une seule fois avant de
          toucher quoi que ce soit.
          **Repéré, non traité** : pendant la session, le mod du joueur paraît
          actif à toute l'app (`activation::is_mod_active` compte toute
          jonction) - l'éteindre depuis la bibliothèque à ce moment retirerait
          la version de l'histoire en pleine course ; `story/session.json`
          n'est pas dans les sauvegardes de l'app (l'ajouter serait une
          couture de plus).
          **Pas vu à l'écran** : la case, une vraie session avec la version de
          l'histoire, le retour du mod du joueur après le jeu.
        - **L4 terminé.**
      - **L5 à L8** : dans l'ordre du plan de livraison de la spec.
      **Écarts assumés par rapport au document de conception** (la spec
      publique les reprend déjà) :
      - Le drapeau qu'il plaçait dans la base SQLite est dans
        `ui_prefs.json` (règle d'or n°6), et il allume toute l'entrée
        Story, pas seulement l'éditeur. La séparation Story Mode / Create
        Your Own ne se fera qu'à l'ouverture de l'éditeur à tous.
      - Une histoire déclare ses propres langues (`story.yaml`) ;
        l'interface du studio, elle, suit la langue de l'app comme tout
        écran de Pit Box : `t()`, clés `story.*` en `fr` et `en`.
      - L'app ne se rouvre pas sur l'écran Story (`KNOWN_SECTIONS`) : un
        drapeau retiré entre deux démarrages laisserait sinon un écran vide.

- [ ] **Page Online — la spec est faite, v1 et v2 (2026-10-04).** Lister,
      rejoindre, noms et vignettes, favoris, récents et amis, niveaux de
      préparation (toutes les voitures du serveur comptent), couches
      écartées le temps d'une session (une couche de son seul n'empêche
      rien), contenu manquant récupéré en une notification, recherche web
      pour ce qui n'a pas de source, avertissement No Hesi, détail du
      panneau, ping, lien collé et copié, tokens de filtre, drapeaux ;
      puis le tableau, les puces oui/non, le regroupement par circuit, la
      carte Online de la fiche circuit, les notifications et « Me
      prévenir », le mot de passe vérifié, la liste de secours. **Ce qui
      reste** : des vérifications à l'écran et des limites connues, listées
      plus bas (« Pas vu à l'écran »).
      - **Vu à l'écran** : le tableau Online, colonnes, tri et regroupement
        (2026-10-03) ; la carte Online de la fiche circuit, « Préparer et
        rejoindre » qui télécharge et importe pour de vrai, la recherche
        web, le layout d'origine de Spa retrouvé (2026-10-04) ; un serveur en
        réservation (frise, « Aussi nécessaires », « Réserver dans Content
        Manager », la couche « spa » annoncée écartée), un faux mot de passe
        refusé avant tout lancement, « Me prévenir » qui s'arrête et pose sa
        notification dans la pile quand la place se libère (2026-10-05).
      - **« Me prévenir » ne survit pas au redémarrage, et c'est voulu
        (2026-10-06)** : c'est une attente du moment, pas un réglage. Une
        version persistée dans `online.json` a été faite puis annulée (revert
        de `9fdae29`) — ne pas la refaire.
      - **Niveaux fins dans la liste : écarté (2026-10-06)**, voir « Écarté » de
        `online-join-research.md`. Ne pas interroger les serveurs un par un pour la liste.
      - **Défaut corrigé (2026-10-05), vu à l'écran le 2026-10-06** : rouvrir le
        serveur déjà ouvert (« Ouvrir » sur une notification, lien collé, clic
        sur sa ligne) ou « Actualiser » ne relisait pas le panneau — « 0
        libre » sur une place libre, erreur Steam restée affichée. La page
        incrémente désormais un compteur (`reread`) que le panneau suit ; il
        se relit en gardant voiture et mot de passe, ou repart de zéro s'il
        était en erreur.
      - **Pour retrouver un serveur précis sans toucher aux filtres** : le
        lobby se lit directement (`http://93.57.10.21/lobby.ashx/list?guid=`
        + SteamID64, agent `Assetto Corsa Launcher`), `pickup: false` pour la
        réservation, `pass: true` pour le mot de passe, puis le lien CM collé
        dans la page. Les places d'une voiture : `/JSON|<SteamID64>` du
        serveur.
      - **Pas vu à l'écran** :
        la notification unique de « Préparer et rejoindre », refaite après
        l'essai ; une couche écartée puis rendue en jeu ; le niveau « Bloqué »
        (jaune dans le panneau aussi depuis le 2026-10-04 ; impossible à
        provoquer sur la machine de dev, qui a tous les DLC et le CSP le plus
        récent du lobby) ; un mot de passe juste accepté ; la notification
        d'ami ; les notifications Windows ; le bandeau de la liste de secours
        (il faut que le lobby tombe) — tests et types seulement.
        Restent aussi « Ouvrir » sur la notification d'une place libérée et
        « Actualiser » après le retour de Steam. **Limites connues** : un
        serveur qui renvoie une liste de places vide le temps d'une requête
        affiche toutes ses voitures à « 0 / 0 » jusqu'à la relecture suivante
        (vu sur un serveur No Hesi) ; BSG et LA Canyons refusaient aussi
        l'authentification — peut-être une communauté à lanceur, à vérifier
        dans `Documents/Assetto Corsa/logs/log.txt` (une ligne `ACP_…`).
        Le clic sur une notification **Windows** n'ouvre pas le serveur : le
        plugin n'expose pas de clic sur bureau (sa doc le réserve au mobile,
        pas vérifié sur Windows) ; c'est la notification de la pile, gardée
        au retour, qui mène au panneau.
      - **Contenu d'un serveur verrouillé : écarté (2026-10-05).** 0 serveur
        sur 65 qui déclarent leur contenu protégé n'héberge un fichier
        lui-même ; la mesure et ce qu'il faudrait pour le reprendre sont dans
        « Écarté » de `online-join-research.md`.
      - **Tokens (lot 8)** : la barre est le `FilterBar` de la bibliothèque,
        alimenté par `online/tokens.ts` ; le test d'une valeur
        (`valTest`) est partagé avec la bibliothèque, pour qu'un token veuille
        dire la même chose sur les deux écrans. Le token de ping est le seul
        qui coûte du réseau : il fait mesurer **tous** les serveurs que les
        autres filtres gardent (des milliers si on le pose seul, 1,5 s par
        serveur muet, 32 à la fois). Mesuré le 2026-10-03 sur le vrai
        lobby : 5 300 serveurs en un peu plus d'une minute, la liste se
        remplissant par le haut. Si c'était trop long un jour, la borner aux
        N premiers serveurs serait le remède, au prix de serveurs écartés en
        silence.
      - **Pas vu de bout en bout dans l'app** : une couche écartée puis
        rendue en jeu (vérifié par un test sur un vrai système de fichiers,
        pas à l'écran ; la couche « spa » de la machine de dev s'y prête).
      - **Délai de garde des couches écartées (2026-10-06)** : deux minutes
        après le join, les couches reviennent si aucun jeu ne tourne. Chiffré
        sur les journaux de CM (`%LOCALAPPDATA%\AcTools Content
        Manager\Logs`, lignes `URI Request` puis `Waiting for exit: …acs.exe`) :
        1,3 à 4,1 s du démarrage de CM au jeu sur trois joins. Un compteur de
        génération fait renoncer la garde d'un join remplacé par un plus
        récent ; l'état du jeu vient du même sondage que la musique.
      - **Catégorie des circuits hors bibliothèque (2026-10-14)** : choix
        dans le panneau, catalogue et mots-clés du serveur. **Reste** à
        remplir la table `track_categories` de `taxonomy-catalog.json`, livrée
        vide : `npm run online:tracks` donne les ids qui pèsent (les 50
        premiers couvrent 75 % des joueurs), le reste est un classement à faire
        à la main. Les choix faits dans l'app se promeuvent ensuite comme les
        autres décisions (`npm run rules:diff` / `rules:promote`) — mais ils
        vivent dans `overlay.sqlite`, pas dans la surcouche du catalogue :
        les promouvoir demande de les recopier, aucun outil ne le fait.
      - **Vignette d'un circuit non installé (2026-10-15)** : Commons par
        l'appariement Wikipédia, sinon pictogramme et drapeau. Vérifié par un
        essai réseau réel (`online::picture::tests::what_lobby_tracks_get`,
        ignoré par défaut : Monza, Salzburgring, Shutoko ont une image ;
        Valencia, Akina, `nohesi_415` non) et à l'écran pour la vignette
        dessinée ; **reste à voir à l'écran** une image Commons et son crédit
        sous la bannière. Le nom d'un circuit non installé vient désormais
        de la table de CSP (`NAME=`), son dossier en repli.
      Ce que fait la page : `SPEC-play-online.md` ; ses relevés et pistes
      écartées : `online-join-research.md`.
      **Pièges déjà payés** (`online-join-research.md`), à relire avant de
      toucher au lancement :
      - `race/online/join` ne prend pas la voiture ; `race/online` si.
      - Sans `[REMOTE] __FEATURES`, CSP n'envoie pas le ticket Steam et un
        AssettoServer refuse (`ACP_AUTH_FAILED`) : c'est `raceini.rs` qui le
        réinjecte après CM, comme le skin hors ligne.
      - Le lobby Kunos exige `User-Agent: Assetto Corsa Launcher` **et** un
        SteamID réel (sinon 302, ou « UNKNOWN FAILURE » en 200).
      - `session` est le **type** de session dans le lobby, mais son
        **index** dans `sessiontypes` pour `/INFO` (même serveur, même
        minute : `1` et `0`) ; le lobby écrit ses nombres en chaînes ;
        `track` porte le build CSP minimal (`csp/3465/../E/../id-layout`).
      - Le skin est imposé par le serveur : ne pas en proposer un choix.
      - Un AssettoServer liste son **trafic IA** parmi ses voitures
        (`traffic_jp_…`), sans slot joueur. Ces voitures sont **nécessaires**
        comme les autres (toutes le sont, constaté en jeu le 2026-10-04) : la
        liste les compte dans son niveau, le panneau les montre sous « Aussi
        nécessaires » sans les proposer au choix, et Rejoindre les pose.
      - Les couches écartées reviennent sur la **fin** du jeu (transition du
        sondage) ou au démarrage suivant. Si CM ne lance finalement pas le jeu
        (erreur de son côté, fenêtre refermée), aucune fin n'arrive : elles
        restent écartées jusqu'à la prochaine partie ou au prochain démarrage
        de Pit Box. Un délai de garde (« pas de jeu après N minutes ») serait
        le remède ; pas fait, faute de savoir combien CM peut prendre à froid
        (24 s mesurées, `raceini.rs`).
      - Les niveaux « 1 clic » et « Bloqué » n'ont pas été vus à l'écran
        (aucun mod désactivé ni DLC manquant sur la machine de dev) : seuls
        les tests les couvrent.
      - Un **serveur à mot de passe** ne sert pas son contenu sans
        l'empreinte du mot de passe ; la recette est trouvée
        (`online-join-research.md`), pas encore câblée.
      - « Me prévenir » vit en mémoire : un redémarrage l'oublie, sans le
        dire.
      **Pas vérifié** : un serveur en booking, faute d'échantillon ; un
      AssettoServer (BSG, LA Canyons) refuse même avec le ticket, cause
      inconnue, et le serveur n'a pas été retrouvé pour réessayer. **Trouvé pour
      No Hesi** (2026-10-04) : `ACP_AUTH_FAILED` dans le log du jeu, et le
      Join de CM échoue pareil — ces serveurs n'acceptent que les joueurs de
      leur lanceur ; le panneau le dit. BSG et LA Canyons relèvent peut-être
      du même cas (une communauté et son propre lanceur) : à vérifier, le
      journal du jeu (`Documents/Assetto Corsa/logs/log.txt`) donne la raison.

- [ ] **YouTube comme source de musique (§16.11) — lot 1 fait le 2026-11-27,
      sur la branche `musique-youtube`.** L'essai (branche `youtube-poc`,
      `docs/youtube-music-research.md`) a établi que le lecteur intégré joue
      dans l'app construite (`tauri.localhost`). Fait : l'adresse rangée à la
      place d'un chemin, début et fin d'une partie, le mini-lecteur dans la
      pile des notifications, le moteur qui décide quand il joue
      (`engine::External`) et le passage de main en fondu, la croix qui coupe
      la musique, le compte YouTube dans Réglages › Musique.
      **Choix d'implémentation** : le moteur garde la décision (un seul
      endroit pour le mode, Big Picture, la fenêtre, l'écoute, la session) et
      l'interface ne fait qu'obéir à `music:external` ; le lecteur est détruit
      à l'arrêt et reprend sa place au retour (`resume`), plutôt que de rester
      caché en pause, ce que les conditions de YouTube interdisent.
      **Reste :**
      - **Le partage comme source jouable** : une archive emporte l'adresse
        comme indice (lien), pas encore comme source que l'autre machine
        joue d'un clic.
      - **Vu à l'écran** (2026-11-27, par l'utilisateur) : la lecture démarre
        seule, sans geste — la règle d'autoplay de WebView2 ne la bloque pas.
      - **Pas vu à l'écran** : Big Picture et la manette avec le mini-lecteur,
        une playlist « Mix » démarrée sur la vidéo de l'adresse, une vidéo
        bloquée au milieu d'une playlist, la déconnexion.
      - Le comportement **sans compte Premium** : fréquence des publicités,
        et si elles coupent un fondu.

- [ ] **Export / import de la bibliothèque (`EXPORT§`) — allumé en 0.11.0
      (2026-11-21), avant l'essai sur de vraies bibliothèques, par choix de
      l'utilisateur.**
      Élargi le 2026-10-09 : l'export emporte aussi apps, mannequins, tenues
      et autres mods. Lot A : l'**état** sans fichiers des apps et des autres
      mods (ESPACE§5.6) et le **squelette des couches** (ESPACE§5.4). Lot B :
      l'export et l'import eux-mêmes (`src-tauri/src/transfer/`, `ExportDialog`,
      `ImportDialog`, l'étape de l'assistant), visibles sous `tauri dev`
      seulement (`FEATURE_LIBRARY_TRANSFER`).
      **Reste :**
      - **L'essai réel**, par l'utilisateur : exporter sa bibliothèque,
        l'importer dans une installation vide (un second dossier de jeu et de
        bibliothèque suffit), regarder les cartes, les fiches, les notes, les
        Compléments, puis récupérer quelques mods par leur archive. Il vaut
        maintenant pour la version livrée : un défaut trouvé là se corrige
        en 0.11.x, ou se cache en repassant l'interrupteur à `false`.
      - **L'import fusionne, au lieu d'exiger une installation vide**
        (2026-11-14, EXPORT R3, EXPORT§7.4) : ce qui est des deux côtés garde
        ses fichiers, versions et couches d'ici ; les saisies se fusionnent
        par groupe (noms, classement, fiche technique, préférences par mod),
        « garder ce PC » par défaut ; les notes sont gardées toutes les deux ;
        un dossier déjà présent fait renoncer au mod au lieu d'être écrasé.
        L'écran annonce la fusion et ses désaccords avant d'importer
        (`fusion.rs`, mêmes décisions sans écrire), le rapport dit tout.
        **Reste** : la fusion entrée par entrée des fichiers de classement
        (aujourd'hui, ce PC garde les siens s'il y a pris des décisions) ;
        une version différente d'un même mod, ignorée ; réimporter le même
        fichier additionne de nouveau les lancements (`usage`) ; l'écran
        compte avant que le contenu d'origine ne soit réindexé, l'import
        après — un contenu ajouté au jeu entre deux démarrages peut donc
        donner un désaccord non annoncé ; et l'essai réel, sur deux vraies
        bibliothèques.
      - **Les kilomètres voyagent** (2026-11-27, EXPORT§4.1, §7.4) : lus dans
        le journal de sessions de CM au moment de l'export, rangés dans
        `usage.elsewhere_km` et ajoutés à l'affichage à ce que compte le CM
        d'ici. À la fusion, le plus grand des deux côtés, pas la somme (le
        contraire des lancements, qui se doublent encore au réimport).
        Angle mort assumé : un aller-retour (A exporté vers B, puis B exporté
        vers A) recompte en A ses propres kilomètres. **Reste** : l'essai sur
        un vrai journal CM de l'ancien PC.
      - **Les vignettes de grille voyagent, figées** (2026-11-10, EXPORT§4.3,
        ESPACE§3.3) : celles des presets liés aux deux densités, dans le
        squelette de chaque voiture, derrière une case de l'écran d'export.
        La mise en vitrine sur place les fige de la même façon : jusque-là elle
        renvoyait la carte à la preview de l'auteur, contrairement à ce que
        disait ESPACE§3.3. Le poids estimé (70 Ko par voiture et par preset)
        est mesuré sur des PNG réduits par `System.Drawing`, pas par la crate
        `image` qui les écrit vraiment : à recouper sur un vrai export.
      - **Pas de suite à l'import, décidé le 2026-10-10** (EXPORT§7.3) : ni
        bibliothèque filtrée pour tout récupérer, ni réactivation automatique.
        Sur une autre machine, la plupart des mods ne se retéléchargent pas ;
        ils restent en vitrine, et on récupère ceux dont on a l'archive. Ne
        pas les refaire sans en reparler.
      - **Mesuré sur la bibliothèque réelle (2026-10-10)** : 186 mods,
        3 couches, 67 apps et compléments, 49,5 Go → un fichier de 16,1 Mo
        en une vingtaine de secondes, dont 8,4 Mo pour la base ; aucun fichier
        lourd dedans. L'estimation annonce 13,7 Mo en moins d'une seconde.
        L'import, lui, n'a été essayé que dans les tests et pour son refus
        (installation non vide) : l'essai réel dans une installation vide
        reste à faire.
      - **Trois défauts trouvés sur ce fichier réel, corrigés** (2026-10-10) :
        un JPEG nommé `preview.png` (`Ph_highway`) n'était pas réduit (28,7 Mo
        au premier essai, `1ff3556`, la vitrine en souffrait aussi) ;
        `ui_prefs.json` emportait 76 chemins absolus et un preset de Content
        Manager le nom d'utilisateur Windows (EXPORT§10.2) ; l'estimation
        préparait tout l'export (6 s) et annonçait 30,7 Mo, tailles non
        compressées. **Le test qui cherchait les chemins de la machine ne
        voyait pas les deux fuites** : il cherche maintenant n'importe quel
        chemin absolu, à toute profondeur d'échappement.
      - **Trois points de relecture traités** (2026-10-10) : l'image figée est
        celle de la livrée ou du layout préféré ; l'estimation ne prépare plus
        l'export ; un mod installé à la main des deux côtés garde sa ligne
        locale (EXPORT§10.1).
      - **Le dossier de la bibliothèque doit ne rien contenir de ce que
        l'export écrit** (`check_free`) ; un dossier `cars/` vide ne gêne pas,
        un mod déjà là refuse l'import — à reprendre si le cas réel
        (bibliothèque copiée à côté) se présente.
      - **L'id d'un autre mod vient du nom de l'archive** (`<archive>__<chemin
        dedans>` pour un reste, `others::other_id`). La récupération ne
        retrouve donc la ligne que si l'archive réimportée porte le même nom ;
        une archive renommée crée une seconde ligne. Même limite pour une
        couche, retrouvée par son archive.
      - **Une couche partie en vitrine avant le 2026-10-09 n'a que son
        manifeste** : les layouts qu'elle apportait restent absents de la
        fiche de son circuit tant qu'elle n'est pas récupérée. Pas de
        rattrapage possible, les fichiers sont partis.
      - **Piège évité** : `import_other` ignorait tout id déjà connu (§7.3) ;
        réimporter l'archive d'un autre mod sans fichiers n'aurait rien
        ramené, en silence.

- [ ] **Listes de liens (§4.8) — livré le 2026-11-27, pas encore essayé sur
      une vraie liste.** Un `.txt` d'adresses lu dans Fichiers › Import (ou
      déposé n'importe où), chaque adresse avec son état (refusée, page, à
      télécharger, déjà importée), le téléchargement par la règle des mises à
      jour, et la surveillance du dossier Téléchargements après un « Ouvrir ».
      Code : `linklist.rs`, `downloads_watch.rs`, `commands/linklist.rs`,
      `workshop/linkList.svelte.ts`, `LinkList.svelte`.
      **Choix d'implémentation** : la surveillance est un sondage toutes les
      2 s piloté par l'écran, pas `ReadDirectoryChangesW` ni une crate — une
      lecture de dossier, quelques minutes par mois, rien à arrêter à la
      fermeture. La reconnaissance « déjà importée » ne compare que le nom
      d'archive de l'adresse : une page (Overtake, Mega) ne dit pas ce
      qu'elle contient, et aucune requête ne part avant un clic.
      **Reste :**
      - **L'essai réel** : la liste d'un vrai championnat, un lien direct, un
        lien Mega ouvert puis l'archive proposée depuis Téléchargements.
      - **Limite connue** : WinHTTP suit les redirections sans que l'hôte
        d'arrivée soit revérifié. Il refuse `https` → `http`, et une adresse
        privée en `https` échoue presque toujours sur son certificat, mais ce
        n'est pas une garantie. Même limite pour un nom public qui se résout
        en adresse privée (`127.0.0.1.nip.io`) : le refus se fait sur
        l'adresse écrite, pas sur ce que le DNS en dit.
      - **Rattacher une archive à sa ligne** ne marche que si le navigateur
        a écrit le site dans `Zone.Identifier` ; sinon l'archive est
        proposée sans ligne, ce qui suffit pour l'importer.

- [ ] **Dossier du jeu — lot 1 livré, le lot 2 (les tailles) reste.**
      Livré (`SPEC-etat-dossier.md`) : l'onglet Fichiers › Dossier du jeu,
      son scan (`src-tauri/src/gamestate/`), le partage de l'Atelier en
      Classement et Fichiers. Les tailles sont déjà dans l'index, pas encore
      à l'écran (DOSSIER§10).
      **Écarts assumés avec la spec**, à trancher s'ils gênent :
      - *Manette* : haut/bas et A marchent (la navigation géométrique de
        l'app) ; gauche/droite ne plient ni ne déplient, elles quittent
        l'arbre comme partout ailleurs — le clavier, lui, fait tout
        (DOSSIER§8.3 : « l'existant gagne »). Un clic sur un dossier le
        sélectionne **et** le déplie, pour que A suffise.
      - *Mécanisme* : « hardlink ou copie » n'est pas départagé — le nombre
        de liens NTFS n'est pas lisible en Rust stable, et la spec dit qu'il
        n'est pas nécessaire (DOSSIER§10).
      - *Mod non géré* : un dossier de premier niveau de `content/cars` ou
        `content/tracks` ni officiel ni indexé est lui aussi « non géré »
        (la spec demandait l'entité en base) : c'est un mod de
        l'utilisateur, il doit garder sa ligne.
      - *En attente* se lit sur l'arbre des ajouts d'un mod **actif** dont
        la copie n'est réclamée par aucune ligne : quand un fichier étranger
        gagne l'arbitrage, `extras::deploy` n'enregistre pas de
        réclamation — la base seule ne le verrait jamais.
        **Piège payé (2026-10)** : la date seule en faisait trop. Mesuré sur
        l'install de dev, 38 des 39 « en attente » avaient exactement le
        contenu du mod — posés avant Pit Box, ou repackés avec une autre
        date ; un seul était un vrai fichier étranger. Le contenu décide
        désormais (taille et date, puis les octets si seule la date diffère),
        sur ces seuls candidats — à l'écran comme sur la fiche du mod
        (`extras::same_content`, partagé).
      - *Compteur de génération* : `sync_track_skins` le bougeait à tort (il
        n'écrit que dans la base) ; la colonne de session l'appelant à chaque
        démarrage, l'index était périmé avant d'être regardé, et chaque retour
        sur l'écran rescannait. Retiré (2026-10).
      - *Fiche d'une livrée* : « Ouvrir la fiche » ouvre sa fiche dans
        Compléments ; celle d'un pack n'est pas proposée.
      - *Compteur de génération* : bougé par les façades qui écrivent dans le
        jeu (`GameWrite`, au début **et** à la fin), pas au plus bas niveau.
        Une façade oubliée laisserait l'index se croire à jour ; le bouton
        Rescanner et l'heure du scan restent le filet.
      **Piège payé** : `preview_start` lance toujours `tauri dev` depuis le
      dossier principal, même dans une session de worktree — il montrait donc
      le code de `main`. Pour voir une branche, lancer `npm run tauri dev`
      détaché depuis le worktree.

- [ ] **Performances du démarrage et des lectures — première passe faite
      (2026-10-08), à remesurer sur une plus grosse bibliothèque.**
      Mesuré en release, à chaud, 385 mods, **sur une machine haut de gamme**
      (Ryzen 7800X3D, NVMe) — donc un plancher, pas un cas typique : les cartes
      de la bibliothèque arrivaient à 1,15 s du chargement de la page, elles
      arrivent à 0,66 s ; `list_library` seul est passé de 0,37 à 0,19 s. En
      dev, compter environ 1 s de plus (interface servie fichier par fichier,
      code de l'app non optimisé). **À froid (premier démarrage, rien en
      cache), tout est environ six fois plus lent** : 2,4 s pour la liste en
      dev, alors qu'une relance prend 0,49 s.
      Fait : la liste et les logos de marque lisent la base d'abord et leurs
      fichiers ensuite, verrou rendu ; vingt et une lectures qui vont lire des
      fichiers passent hors du fil de la fenêtre (`off_window`,
      `read_off_window`) ; la liste des « autres mods » et l'inventaire rendent
      le verrou avant de parcourir les fichiers ; l'app se rouvre sur le
      dernier écran. La règle qui en sort est dans `CLAUDE.md` (« Une commande
      dont la durée dépend du disque… »).
      **Mesurer : `npm run bench:startup`** (`scripts/bench-startup.mjs`) —
      compile en release, lance l'app cinq fois sur la vraie bibliothèque, et
      compare à la mesure précédente gardée dans `.bench/` (non versionné,
      propre à chaque machine). L'app écrit elle-même ses temps quand
      `PITBOX_TIMING` nomme un fichier (`timing.rs`, `$lib/timing`) ; éteint,
      rien n'est écrit ni envoyé. Le banc refuse de tourner si Pit Box est
      ouvert, et remet les sauvegardes de démarrage exactement comme il les a
      trouvées (chaque lancement en fait une, et seules les 7 dernières sont
      gardées). `--no-build` relance sur la dernière compilation, `--runs 1`
      juste après un redémarrage de Windows donne la mesure à froid.
      Premier banc (2026-10-08, 385 cartes) : cartes à l'écran à 1,06 s du
      lancement du processus (0,66 s du chargement de la page), logos à
      1,18 s. **Le premier lancement après une compilation a pris 3,4 s** —
      sans doute le nouveau `.exe` inspecté par l'antivirus et les caches à
      refaire : c'est ce que vit un utilisateur juste après une mise à jour.
      **Reste** :
      - Remesurer sur l'autre machine, à la bibliothèque plus grosse, à
        chaud **et** à froid (juste après un redémarrage de Windows).
      - Les ressources d'un mod et celles d'un « autre mod » (`list_mod_resources`,
        `list_other_resources`) parcourent un dossier entier, encore sur le
        fil de la fenêtre. Les onze autres lectures synchrones restantes ne
        lisent qu'un fichier ou un petit dossier : laissées telles quelles.
      - **Le saut « initiales → logo »** de l'index des marques au démarrage
        (« FE » puis le logo Ferrari) : les logos arrivent après l'analyse de
        tous les badges (256 ms pour 356 badges, en mémoire seulement, refaite
        à chaque démarrage). Proposé, pas tranché : une case vide tant que les
        logos ne sont pas connus ; en plus, si elle se remarque, l'analyse
        gardée sur disque (un pur cache, indexé par chemin, date et taille).
      - Comprendre les 3,4 s du premier lancement après une compilation (ou
        une mise à jour), et voir s'il y a quelque chose à y faire.
      **Écarté** : un cache de la liste des cartes (décision du 2026-10-08 :
      rien à gagner au démarrage, et une liste qui ne relit plus le disque
      raterait un skin posé par CM) ; alléger la réponse de `list_library`
      (841 Ko, dont 40 % de descriptions dont le filtre a besoin — au mieux
      50 ms à gagner).
      **Pièges payés** :
      - Mesurer **de bout en bout** (cartes reçues par l'interface), jamais
        la seule durée d'une commande : dès qu'une commande ne bloque plus
        les autres, elles se partagent le verrou et sa durée propre gonfle
        (0,37 → 0,71 s) alors que l'écran, lui, va plus vite.
      - Un `.exe` en release n'a pas de console : le chronométrage s'écrit
        dans un fichier (`PITBOX_TIMING`), jamais sur la sortie d'erreur.
      - Le cache disque de Windows ne se vide pas sans droits administrateur :
        le seul vrai « à froid » est un démarrage juste après un redémarrage.
      - Le premier passage de l'analyse des badges se mesure avec le test
        ignoré `logos::tests::real_install_logos`
        (`cargo test --release --lib logos::tests::real_install_logos -- --ignored --nocapture`).

- [ ] **Lancements qui échouent** (relevé le 2026-11-11, journaux de CM dans
      `%LOCALAPPDATA%\AcTools Content Manager\Logs`, du jeu dans
      `Documents\Assetto Corsa\logs`). Quatre problèmes distincts, le premier
      corrigé, les trois autres sans cause trouvée :
      1. **Corrigé le 2026-11-11 — bug de Pit Box** : le `ModeData` des
         sessions solo (essais, hotlap) écrivait `PlayerBallast` et
         `PlayerRestrictor` en flottants (`0.0`), alors que CM les attend en
         entiers (`15`, `3` dans ses propres presets). CM refusait le
         `ModeData` entier à chaque lancement (`JsonReaderException: Input
         string '0.0' is not a valid integer`) : départ, pénalités, voiture
         fantôme, lest et bride retombaient sur ce qu'affichait CM. Le test
         `the_player_handicap_reaches_every_session_type` attendait des
         flottants ; il exige maintenant des entiers. Au niveau de la grille
         d'une course, les flottants restent, comme le preset de référence.
      2. **AC s'ouvre de temps en temps sur son menu vanilla**, cause non
         trouvée. Indices : CM lance le jeu par `AppIdStarter`
         (« SteamStarter won't work: Wrong location ») et voit le jeu
         « already here » dès le lancement ; dans un journal (11:10:22),
         `acs.exe` se ferme au bout de 12 s et CM le relance aussitôt ; à chaque
         lancement, CM n'arrive pas à réécrire un de ses fichiers de réglages
         (`Storage.SaveData: Impossible de supprimer le fichier à remplacer`),
         signe qu'un autre processus le tient ouvert. À reprendre avec le
         journal d'un lancement tombé sur le menu, noté à l'heure près.
      3. **« Steam API has failed to initialize »** : CSP refuse de lancer.
         Piste trouvée le 2026-11-11 au troisième cas : le registre
         (`HKCU\Software\Valve\Steam\ActiveProcess`, valeur `pid`) désignait
         un Steam disparu (13804) alors qu'un autre tournait (27992, démarré à
         11:10:35, l'heure exacte où CM a relancé le jeu dans un des journaux
         du point 2). Le jeu trouve Steam par ce numéro : il ne le trouvait
         plus. Remède manuel : redémarrer Steam. **Détecté depuis** : Pit Box
         refuse de lancer quand ce numéro ne correspond à aucun `steam.exe`
         et dit de redémarrer Steam (SESSION§2.3).
         **Cause trouvée le 2026-11-12, et elle n'est pas chez l'utilisateur** :
         Claude desktop (paquet MSIX) virtualise `HKCU\Software` pour tout ce
         qu'il lance, comme il virtualise AppData. Un Pit Box démarré par
         Claude — et CM, et le jeu qu'il lance à son tour — lit une copie
         privée du registre, figée sur un ancien numéro de Steam : 10428 vu de
         l'intérieur, 24432 (le vrai) vu de l'extérieur, au même instant.
         Redémarrer Steam n'y fait rien ; démarrer Pit Box soi-même, hors de
         Claude, si. Le contrôle de Pit Box reste juste — il prédit ce que le
         jeu verra —, mais son conseil (« redémarre Steam ») ne vaut que hors
         de Claude. Rien à corriger dans l'app : un utilisateur ne la lance
         pas par Claude.
      4. **Un jeu planté reste ouvert** derrière la fenêtre de rapport de CSP,
         et CM reste sur « Waiting… » : toute session suivante attend. Le rendu
         dans le jeu (GRILLE§7.1) abandonne alors au bout de cinq minutes et
         vide le reste de sa file.
      5. **CM garde sa boîte d'attente après une journée piste**, même « Skip
         results » coché pour tous les types de session, et ignore alors toute
         nouvelle demande (relevé le 2026-11-11 ; son code est censé la fermer,
         la cause n'est pas trouvée). Contourné : Pit Box demande la fermeture
         du CM qu'il a lui-même démarré, douze secondes après la fin du jeu
         (SESSION§2.7, `cmwatch.rs`). **Même blocage après une course de
         championnat** (relevé le 2026-12-07) : CM reste sur « Waiting for
         extra windows to close… », sans plus aucune fenêtre une fois sa boîte
         fermée par l'utilisateur, et le lancement suivant se perd (les
         lancements de la soirée allaient par deux, à une minute d'écart).
         Contourné : après une session de l'utilisateur, le CM de Pit Box qui
         ne montre plus aucune fenêtre depuis douze secondes est arrêté. Reste
         à voir en vrai qu'il n'est jamais arrêté pendant qu'on lit ses
         résultats.

- [ ] **Sessions au format `.cmpreset` — une seule vérification reste.**
      Livré (SESSION§3.6) : une session enregistrée est un preset Quick Drive
      écrit chez Content Manager, portant en plus une clé `PitBox` avec
      l'instantané complet — le skin du joueur, l'intention météo, les skins de
      circuit et les jetons du vivier, dont **aucun n'a de champ dans le schéma
      de CM**. Les presets de CM sont listés avec un badge, convertis au mieux,
      et jamais supprimés depuis Pit Box.

      **Ce qui reste, et c'est mesurable en une minute** : CM ignore-t-il
      vraiment notre clé ? C'est la valeur par défaut de Newtonsoft (membres
      inconnus ignorés), donc c'est attendu — mais ce n'est pas mesuré, et la
      règle de ce projet est de ne pas déduire un format qu'on peut observer.
      Ouvrir Quick Drive dans CM, charger un preset du dossier `Pit Box`,
      vérifier qu'il se charge et se lance. S'il refusait, le repli est écrit
      d'avance : le bloc part dans un fichier jumeau `<nom>.pitbox.json` à côté
      du preset, et rien d'autre ne bouge.

      **Ce qui ne revient pas d'un preset de CM**, et c'est le format qui le
      dit, pas un manque de travail : le skin du joueur (aucun champ — mesuré,
      deux presets sauvegardés avec deux skins différents sont identiques
      octet pour octet) et la température de piste (`crt` dit qu'une valeur a
      été posée, jamais laquelle). Les deux sont annoncés dans le bandeau
      jaune plutôt que devinés.

- [ ] **Texture updates — la couche développée sur toutes les livrées.**
      Recherche faite, **rien d'implémenté** : tout est dans
      `docs/SPEC-texture-update.md`, y compris les mesures, qui sont la partie
      qu'on ne retrouve pas deux fois. En bref : un dossier de textures à
      recopier dans *chaque* livrée d'une voiture n'est ni une livrée ni une
      couche telle qu'on les pose, et finit aujourd'hui en « autre mod »
      `UNRECOGNISED` — ce qui est exact, faute de mécanisme. La détection est
      possible et **nette** (100 % des fichiers du mod sont des textures de son
      `.kn5`, contre 58 % au maximum pour 75 livrées réelles ; 0 livrée sur
      3585 dépourvue des quatre marqueurs de livrée). Restent deux décisions de
      conception, TEXTURE§5 et TEXTURE§6 de la spec. Ne pas commencer sans les avoir lues.
- [ ] **Harmonisation des libellés**. 68 règles de libellé
      produisent 53 signatures visuelles distinctes : 15 tailles de police,
      7 interlettrages, 9 couleurs. La même fonction visuelle change donc
      d'apparence selon l'écran. Cible : quatre niveaux globaux —
      `.lbl-screen` (titre d'écran), `.lbl-sub` (le sous-titre qui l'explique),
      `.lbl` (rubrique), `.lbl-key` (clé de donnée) — et des
      couleurs redevenues sémantiques (rouge = catégorie/session/destructif,
      bleu = info et fichier mod, vert = règle, jaune = alerte). Fait : fiche
      détail ; titres d'écran passés à `.lbl-screen` sur les quatre zones
      restantes (bibliothèque/lancement/réglages/add-ons) — au passage,
      `.lbl-screen` lui-même corrigé à 18px/600 dans `global.css` (4 écrans
      sur 5 avaient déjà convergé là spontanément, sans classe partagée ;
      Réglages à 15px était l'écart, pas la référence) ; quelques `.lbl`/
      `.lbl-key` ponctuels (`BulkEditPanel`, `OpponentsBlock`, `WeatherBlock`,
      `Transversal`). Tailles relevées sur retour UX (2026-11-27) : `.lbl`
      9 → 10 px, `.lbl-key` 8 → 9,5 px, toujours dans cet ordre — les
      tailles citées par `CIBLE-reglages-session.md` et `LOT2` sont donc
      antérieures. **Explicitement laissé de côté** (décidé avec
      l'utilisateur, à traiter séparément si besoin) : les libellés de champ
      de formulaire (Réglages, Chemins, filtres bibliothèque — rôle différent
      d'une clé de fiche technique en lecture seule, même si visuellement
      proche) et les titres de popup (`OpponentPicker`/`NamedListDialog`,
      13px/majuscules, identiques entre eux mais ne correspondant à aucun des
      quatre niveaux). **Couleurs sémantiques** : le **rouge** a désormais son
      barème, écrit au §7.2ter du SPEC — quatre niveaux, un quota par niveau,
      et la règle « le survol n'introduit jamais de rouge sur un élément qui
      n'y a pas droit au repos ». Appliqué au rail de navigation, à la colonne
      de session, et **aux filtres et à la grille de bibliothèque**
      (2026-09-16). Les neuf emplois hors barème qu'ils portaient se rangeaient
      en trois familles : un **survol qui rougissait un contrôle neutre**
      (bouton « effacer », cœur de favori vide, poignée de largeur de colonne),
      un **focus en rouge** là où il est jaune partout ailleurs — les deux
      champs de recherche des filtres tuaient même l'anneau jaune global par un
      `outline: 0` pour le remplacer par un filet rouge —, et du **rouge sur de
      la structure** (flèche de tri, repère de dépôt d'une colonne). Plus un
      survol de puce qui passait du niveau 3 au niveau 2. Le test de conformité
      du §7.2ter passe maintenant sur les deux zones.
      **Quatre emplois sont des écarts assumés** (2026-09-16, décidés avec
      l'utilisateur après lecture à l'écran) : `.card.sel` en rouge plein quand
      `tbody tr.sel` est en rouge éteint, le cœur de favori, l'épingle d'un
      filtre, et « + Filtre » ouvert. **La réserve du barème ne mord pas ici** :
      il veut que « où je suis » soit jaune, et il l'est — c'est l'anneau de
      `:focus-visible`/`.gp-focus`, qui se distingue nettement du rouge à
      l'usage. Le rouge de `.card.sel` est un second repère, plus grossier, de
      la carte courante ; la carte en session s'en sépare par son filet doublé.
      Le cœur et l'épingle relèvent de l'iconographie (un cœur est rouge) plus
      que du barème. Rien à changer.
      **Reste, et c'est tout ce qui reste : les trois autres couleurs.** Le
      rouge a son barème et il est appliqué partout ; le bleu (info et fichier
      mod), le vert (règle) et le jaune (alerte) n'ont pas le leur — le `--orange`
      ajouté pour « mod inactif » (`StateBadge`) est le premier pas dans cette
      direction (ni le jaune d'alerte, ni le rouge destructif).
- [ ] **Vignettes régénérées de la grille** — **livré et allumé** (2026-11) :
      les trois presets sont arrêtés, Officiel par mesure contre les previews
      du jeu, Catalogue et Vitrine à l'écran. Restent deux limites connues,
      détaillées plus bas : les peintures sombres, plus noires que chez le jeu,
      et le curseur « Reflets des vitres », qui ne sait pas ce qui est du
      verre. Spec dans `docs/SPEC-grille.md`, dont le GRILLE§11 dit ce
      que l'implémentation a changé et pourquoi. La partie A (GRILLE§2 à GRILLE§4) était
      déjà livrée ; la **partie B** (GRILLE§5 à GRILLE§8) l'est — pipeline, tâche de fond,
      écran de réglage, profils à l'installation — et le modèle de **presets**
      est venu après, d'une remarque de l'utilisateur : la preview d'origine
      d'Assetto Corsa est plus *jolie* que notre rendu, le nôtre plus
      *lisible*. Deux objectifs, pas deux qualités d'exécution du même — d'où
      *Catalogue*, *Vitrine* et *Officiel*, embarqués et en lecture seule,
      qu'on duplique pour s'en faire un, et un preset **par densité de
      grille**.
      **Les pièges à ne pas réintroduire**, tous mesurés ou vécus :
      1. **Ne jamais faire passer la génération par `prepare_car_preview`.**
         C'est le GRILLE§5.3, et il a une raison chiffrée : 312 conversions dans un
         cache déjà à son plafond évincent une entrée vivante chacune, donc les
         aperçus que l'utilisateur consulte vraiment. La voie parallèle est
         `preview::prepare_scratch` → brouillon vidé avant chaque conversion,
         jeté après le rendu.
      2. **Le brouillon a un verrou côté frontend** (`withScratch`), en plus du
         verrou de conversion côté Rust. Celui-ci ne protège que la conversion ;
         la fenêtre pendant laquelle three.js va chercher géométrie et textures
         vient après, et la conversion suivante vide le dossier en commençant.
         Symptôme d'un oubli : une voiture blanche, sans texture.
      3. **Un rendu abîmé ne se voit plus une fois le PNG écrit.** Contexte
         WebGL perdu ou textures non arrivées : le fichier existe et son nom est
         valide, donc il est resservi pour toujours. D'où `checkPlausible`
         (réduction à 64×36, refus du vide et du saturé) **avant** l'écriture.
         Le bouton « refaire la vignette » de la fiche a existé puis a été
         retiré, à la demande de l'utilisateur : on parie sur le contrôle, et
         `regenerateGridThumb` reste, un `{#if}` de le ramener si le cas revient.
      4. **Le mat n'entre pas dans l'empreinte d'une vignette** et ne doit
         jamais y entrer : il ne change aucun pixel du PNG. L'y mettre ferait
         régénérer trois cents images pour un changement de couleur de carte.
      5. **Le balayage garde les gabarits de *tous* les presets vivants**, pas
         seulement le dernier appliqué. Sinon chaque changement de densité
         relance cinq minutes de travail, et la coexistence des deux jeux — tout
         l'intérêt du preset par densité — tombe.
      6. **Le mat n'entre dans l'empreinte que quand un preset le cuit**
         (`background > 0`). Toujours le hacher ferait régénérer 312 images pour
         un changement de thème ; ne jamais le hacher laisserait un fond cuit
         qui ne correspond plus à sa carte. Le `renderTemplate` de
         `gridThumbPrefs` est le seul endroit où le gabarit et le mat se
         rejoignent : **tout ce qui rend ou cherche une image passe par lui**,
         jamais par `preset.template` directement.
      7. **`RENDERER_VERSION` s'incrémente dès qu'une correction change les
         pixels produits** (`gridThumbPrefs.svelte.ts`) — même règle et même
         raison que `preview::CONVERTER_VERSION`. Une vignette porte le `.kn5`,
         la livrée, les configs CSP, la version du convertisseur et le
         gabarit… mais rien du code qui dessine : sans cette version, une image
         fausse reste servie pour toujours, parfaitement valide au regard de
         tout ce que son nom sait vérifier. Vécu au premier bug de rendu.
      8. **La génération est un travail de fond, et ça se paie en cœurs.**
         `kn5_gltf::with_background_pool` la borne à la moitié des unités de
         calcul ; sans ça la machine est prise en entier et l'interface saccade
         — d'autant plus visible sur une grosse machine. La file rend aussi la
         main 16 ms entre deux voitures (rendu et écriture du PNG sont sur le
         fil principal), et elle **se suspend au lancement d'une session**,
         jusqu'à la fermeture du jeu. Les deux bouts ne suivent pas le même
         signal : pause **dès le clic** sur « Démarrer », reprise sur la
         disparition du process. C'est la différence avec la musique de Big
         Picture, qui continue pendant tout l'écran de chargement et ne se coupe
         qu'une fois la voiture pilotable — les conversions, elles,
         rallongeraient précisément ce chargement. Le process est déjà surveillé
         par `music/watch.rs` (sondage de `acs.exe`), qui rend maintenant compte
         à une **fermeture** en plus du canal du moteur audio : un seul sondage
         pour deux clients. Les pauses sont un **ensemble de raisons** et non un
         booléen — fermer l'atelier ne doit pas relancer la génération pendant
         que le jeu tourne.
      9. **Un fond cuit rend le contrôle du vide inopérant** : l'image est
         opaque partout, donc « rien n'a été dessiné » ressemble à « tout va
         bien ». D'où le troisième critère de `checkPlausible`, l'écart de
         luminance — un fond seul est un dégradé très doux, une voiture y ajoute
         forcément des clairs et des sombres.
      **Écarts assumés vis-à-vis de la spec** : l'ombre de contact est une vraie
      ombre projetée et non l'ellipse peinte du GRILLE§5.6 ; l'azimut n'a pas été
      « relevé sur les previews Kunos » puisque c'est déjà fait (318°, l'aperçu
      3D) ; la tâche de fond réduite est une barre et non une pastille à anneau
      (la pile bas-droite n'a qu'une forme) ; les six voitures de l'atelier sont
      prises par **catégorie** (plus la voiture de session en tête) et non par
      silhouette, que rien dans les données ne dit ; et le GRILLE§5.7 (versionnage du
      gabarit d'origine) est **supprimé**, rendu inutile par les presets
      embarqués.
      **Trois embarqués**, et ils ne poursuivent pas le même but : *Catalogue*
      (identifier vite, image détourée), *Vitrine* (avoir envie de regarder,
      flaque + reflet cuits dans l'image), *Officiel* (être indiscernable d'une
      `preview.png` du jeu, fond cuit, contenu de base laissé tel quel).
      **Les valeurs des presets embarqués se règlent dans l'atelier**
      (`Réglages › Vignettes`), puis se recopient dans `BUILTIN_PRESETS` :
      il n'y a rien d'autre à coder. Changer une valeur d'un embarqué refait
      ses images chez tout le monde — c'est le fonctionnement normal de
      l'empreinte, pas un accident.
      Trois choses à savoir avant d'y toucher :
      - Catalogue et Vitrine gardent l'orbite arrêtée à l'écran (angle 320°,
        focale 26°), recentrée verticalement (hauteur −7 pour Catalogue, −12
        pour Vitrine, qui monte la voiture pour montrer son reflet), et
        prennent l'étalonnage du jeu. **Officiel s'en est séparé** (2026-11) :
        caméra, sol et étalonnage de l'outil de previews de Kunos, réglés par
        mesure, voiture de base rendue dans l'app à côté de sa propre
        `preview.jpg`. Le détail des mesures est dans le commentaire du preset
        et dans les modules `framing.ts`, `floor.ts`, `look.ts` ;
      - deux écarts qu'aucun réglage ne rattrapait ont été corrigés dans le
        code (2026-11) : la voiture est **centrée sur sa boîte projetée**
        (`RENDERER_VERSION` 4, tous les presets bougent), et la **taille
        réelle** (`trueScale`) prend une distance fixe comme le jeu — mesuré,
        il donne ~26 % de largeur par mètre de rayon, de l'Abarth à la F1.
        La référence (`TRUE_SCALE_RADIUS`, 3,1 m) est calibrée sur douze
        voitures de base. La **lumière ambiante** (`ambient`, ce que la
        peinture reflète) est devenue un réglage de preset, 100 % valant
        l'ancienne constante `ENVIRONMENT` ; Officiel la prend à 160 % ;
      - **reste un écart, et ce n'est pas la lumière** : nos peintures sont
        plus plates et plus saturées que celles du jeu (le noir reste noir, le
        rouge est vif là où le jeu le rend profond et brillant). Mesuré : même
        à 300 % de lumière ambiante, un Cayenne noir garde ses flancs noirs
        pendant que son toit s'éclaire et que les voitures blanches brûlent.
        **La recette de Kunos est dans le SDK du jeu** (2026-11) :
        `sdk/dev/ksPreviewBuilder/`, l'outil avec lequel Kunos a produit ses
        previews. Sa caméra (`dev/showroom_start.ini`, `[PREVIEW_MODE]`) est
        reprise telle quelle par la case « Cadrage du jeu » ; son
        post-traitement (`dev/previews/ppeffects.ini`) **n'a pas
        d'exposition automatique** (`AUTO_EXPOSURE` à 0, exposition fixe 0,2)
        mais un étalonnage fixe, le même pour toutes les voitures : gamma
        1,2, saturation 0,9, luminosité 1,08, contraste 1,05.
        **Essayé (2026-11), et retenu en partie** : les curseurs
        « Saturation » et « Teinte froide » (d'abord une case, devenue deux
        curseurs à la demande de l'utilisateur). Recopié tel quel sur notre rendu, l'étalonnage rend toutes les
        voitures trop claires (nos lumières ne sont pas les leurs) ; mesuré
        sur 17 voitures, seuls la saturation et la teinte froide passent, à
        leurs propres valeurs (saturation 0,75, teinte 0,97 / 1,02 / 1,055) :
        écart de couleur 15,0 → 10,9, de saturation 22 → 9,5. Le gamma 1,2
        n'aide pas ici. Le champ de vision, lui, est juste : 31° ou 32°
        dégradent la silhouette (taille moyenne déjà à +0,6 % du jeu).
        **Sol et vitres** (2026-11, relevés par l'utilisateur). Le sol du jeu
        est plus clair que notre flaque : 60 % la met à son niveau (sous la
        voiture comme en bas du cadre, à moins d'un niveau près). Au passage,
        un vrai défaut : la flaque montait à 200 % mais plafonnait à 100 %
        (c'était une opacité) ; au-delà de 100 % elle s'éclaircit désormais
        (`RENDERER_VERSION` 5). Les vitres du jeu sont pâles, laiteuses ;
        les nôtres sombres. Nouveau curseur « Reflets des vitres », qui
        renforce l'environnement sur le seul vitrage : Officiel à 200 %, gain
        modeste ; au-delà, les vitres teintées virent au vert. **Le reste de
        l'écart n'est pas dans un preset** : chez le jeu, une vitre est
        presque transparente et ce qu'on y voit est le reflet d'un
        environnement clair, alors que le convertisseur donne à nos vitres une
        opacité calibrée pour un studio sombre (`GLASS_MIN_OPACITY`,
        `WINDSCREEN_OPACITY` dans `kn5-gltf`), partagée avec l'aperçu 3D.
        L'habitacle aussi paraît plus clair chez le jeu à travers la vitre. À
        reprendre avec la séance de comparaison de l'aperçu 3D. **Limite connue
        du curseur** (relevée en revue) : faute de savoir ce qui est du verre,
        il renforce tout matériau fondu — une décalcomanie ou un calque de phare
        en fondu prend aussi le reflet. Le convertisseur, lui, le sait
        (`is_glass_shader` dans `kn5-gltf`) mais ne l'écrit pas dans le
        fichier : le poser en `extras` du matériau réglerait le cas, au prix
        d'un `CONVERTER_VERSION` qui reconvertit tout le cache de l'aperçu.
        **Le sol du jeu est un cercle**, relevé ensuite par l'utilisateur :
        contraste poussé, chaque preview montre le même disque éclairé au
        même endroit (le plateau du studio), là où notre lueur faisait une
        ligne d'horizon floue. Mais la forme seule n'y changeait presque
        rien : mesuré en colonnes au bord du cadre, le jeu passe du mur (3–4)
        à **un sol plus sombre** (1–2) puis au disque (11–14), alors que notre
        fond unique restait à 4–5 jusqu'au disque, qui s'y fondait. D'où les
        curseurs « Cercle de lumière » et « Bord du cercle », et un sol
        sombre autour du cercle quand le fond est cuit (fondu, pas un carré :
        son bord droit redessinait un horizon). Officiel : cercle 140, bord
        50 ; profils alignés sur ceux du jeu, recouvrement des silhouettes
        63,6 % (60,9 avec la lueur), écart de couleur 10,3. Catalogue et
        Vitrine prennent la saturation et la teinte du jeu (pas le reste, qui
        coûterait la comparabilité).
        **La case « Exposition automatique » reste**, cochée sur Officiel,
        parce qu'elle aide mesurée avec la caméra du jeu (écart moyen 10,7
        contre 11,5 niveaux, blancs qui ne brûlent plus) — mais ce n'est pas
        ce que fait le jeu. Elle est née d'une erreur de lecture : le
        `system/cfg/ppfilters/default.ini` lu d'abord est le filtre du jeu en
        course, pas celui de l'outil de previews.
        **Fausses pistes mesurées, à ne pas reprendre** : l'espace des
        couleurs (lire les textures sans décodage sRGB délave les rouges
        saturés, Supra rouge rendue saumon dans l'aperçu 3D ; supprimer aussi
        l'encodage de sortie rend les noirs noirs) ; la lumière ambiante
        poussée à 300 % ou des murs quarante fois plus clairs (le toit
        s'éclaire, les flancs restent noirs). L'écart des noirs reste ouvert,
        entre l'étalonnage ci-dessus et la peinture elle-même — à regarder
        aussi pendant la séance de comparaison du chantier de l'aperçu 3D ;
      - **l'angle de vue varie d'une voiture à l'autre chez le jeu**, et
        c'est la caméra de Kunos qui l'explique : fixe, placée par rapport à
        l'**origine propre** de chaque voiture (à 0,7 m de haut et 0,5 m
        devant elle), qui n'est pas au milieu de sa caisse — la 488 dépasse de
        2,80 m devant et 1,93 m derrière, l'Abarth de 1,61 m et 2,09 m. D'où
        une Abarth vue de face et une 488 de flanc. Recouvrement des
        silhouettes avec les images du jeu, sur 16 voitures : **61 %** avec
        la caméra du SDK, 46 % avec la meilleure orbite, 32 % avec la caméra
        de previews de Content Manager (`DarkPreviewsOptions`, dépôt
        `gro-ove/actools`). Une première « caméra fixe » écrite à tâtons
        (azimut, hauteur et distance cherchés par balayage) n'avait rien
        gagné : les bons nombres ne se devinaient pas, ils se lisaient ;
      - la principale de Vitrine à 30 % **n'est pas une coquille** : complément
        et contre-jour s'expriment en pourcentage d'elle, donc la descendre
        éteint tout l'éclairage direct et laisse le showroom seul. La remonter
        remonte aussi les deux autres ;
      - le cadrage d'Officiel a une **mesure** derrière lui (GRILLE§11.4) ;
        s'en écarter est permis, l'ignorer serait dommage.
- [ ] **Vignettes des voitures protégées, rendues par le jeu** (GRILLE§7.1,
      recherche dans `docs/csp-shot-research.md`) — lots 1 et 2 faits
      (2026-11-11) : la preuve de concept (app Lua CSP, `ac.GeometryShot`,
      neuf tours d'essais d'éclairage), puis le clic droit d'une carte, une
      voiture par session, en file, les deux densités d'un coup, suivi dans la
      pile bas-droite (`gameshot.rs`, `inGame.svelte.ts`).
      **Restent** :
      - **à vérifier dans le jeu** (2026-11-12) : les trois lampes ont quitté
        les vignettes de Pit Box, mais le rendu dans le jeu en garde trois
        fixes (principale 100 %, complément 25 %, contre-jour 60 %), faute de
        quoi la prise de vue n'a que l'ambiance du jeu. Vitrine et Officiel les
        avaient plus basses : leurs images rendues dans le jeu peuvent sortir
        plus claires que celles de Pit Box. Comparer une voiture protégée et
        sa voisine rendue par Pit Box ;
      - plusieurs voitures par session (fait le 2026-11-11, douze par
        journée piste) : à essayer sur une vraie série d'une soixantaine de
        voitures protégées, pour vérifier la mémoire et la reprise après un
        plantage en milieu de lot ;
      - **des voitures écartées par Content Manager** (relevé le 2026-11-15) : **cause trouvée le jour même** : Pit Box envoyait sa grille en `ModeId: "manual"`, un vivier où CM tire chaque place au hasard avec remise (`RaceGridViewModel.cs`). Passée en `"custom"`, la grille fixe (SESSION§2). Relevé avant la cause :
        sur une journée piste de sept voitures, la Copen et la E46 nspec85
        manquaient, leurs places prises par une seconde Berlingo HDi et une
        seconde R34 ii_nur (journal de CM, `race.ini`) ; une session suivante
        les prend. Ni une activation tardive ni un `ui_car.json` manquant.
        Contourné par une relance automatique, et chaque cas est noté au
        journal (`gameshot: Content Manager left out …`, avec la grille
        demandée et celle lancée). **Confirmé à l'écran** : après le passage en
        grille fixe, les quatre voitures restées en échec ont toutes été
        rendues du premier coup ;
      - les reflets de peinture : un rouge Officiel sort un peu plus sombre
        et moins brillant que chez Pit Box (le showroom du jeu n'est pas son
        studio). Vitrine et Officiel sont faits (2026-11-11) : sol, reflet,
        fond cuit, disque et exposition automatique posés par le shader de
        l'app ;
      - essayer CSP 0.2.11 (l'utilisateur l'a) : aucune version minimale n'est
        exigée, un CSP qui ne sait pas faire produit `errors.gameShotNoImage` ;
      - le lot 4, la capture d'écran comme photo de la voiture, sur une branche
        à part ;
      - **les véhicules protégés de plus de 7,5 m** (relevé le 2026-11-21) :
        l'app du jeu juge aberrante une boîte englobante plus longue que
        `MAX_CAR_LENGTH` (`pitbox_shot.lua`) et cadre sur une boîte de secours,
        si bien qu'un camion protégé serait mal cadré même depuis que la
        caméra d'Officiel recule pour un véhicule trop long (GRILLE§5.6). Le
        seuil protège aussi des mods à la mauvaise échelle : le relever (quelques
        minutes) demande d'abord un vrai camion protégé pour voir ce que rend
        sa boîte.
      **Pièges payés** :
      - la boîte englobante est celle du jeu (`car.aabbCenter`/`aabbSize`), pas
        `getLocalAABB` du nœud de la voiture, qui descend un mètre sous le sol ;
      - les lampes ne passent pas : `ac.LightSource` n'atteint pas une
        `GeometryShot`. Le shader de l'app les ajoute à partir de deux passes
        (couleur de surface, normale) ;
      - sans tonemapping maison, le PNG garde les valeurs HDR écrêtées ; YEBIS
        perd la transparence ;
      - le skin se patche dans `race.ini` : la voiture du joueur est le
        `MODEL=` de `[RACE]`, `[CAR_0]` porte `MODEL=-` ;
      - un jeu qui plante au chargement (Steam pas prêt, mémoire épuisée) reste
        ouvert derrière la fenêtre de rapport de CSP, et CM attend qu'il se
        ferme avant toute autre session : la file attend alors son délai de
        cinq minutes.
      **Choisi sans demander** : Magione comme piste de prise de vue (contenu
      de base), lampes à ×2 pour une principale à 100 %, exposition 0,8,
      reflet des lampes 0,3, reflets du showroom du jeu.

- [ ] **Aperçu 3D natif des voitures** (fusionné dans `main` ; la branche
      d'origine `feature/3dpreview` ne subsiste que sur `origin`).
      **L'avancement détaillé, les écarts assumés vis-à-vis de la spec et le
      reste à faire sont dans `docs/preview3d-research.md`, et les règles dans `docs/SPEC-preview-3d-kn5.md`** — c'est
      là qu'il faut lire en reprenant, pas ici.
      En bref : **lots 0 à 6 faits et validés à l'écran** — la voiture
      s'affiche dans la fiche, tourne sur son socle, se manipule à la souris,
      porte la couleur de son skin, se règle depuis la fiche et projette son
      ombre sur le sol d'un studio.
      **Ce qu'il faut retenir des neuf écarts de format documentés** (tous dans
      `docs/kn5-format.md`, avec leur méthode de mesure) : **AC renseigne ses
      champs et ses slots standard avec des valeurs que ses shaders n'utilisent
      pas comme on le croirait.** Trois formes rencontrées, dans cet ordre de
      difficulté :
      *un état* (carte de dégâts, saleté de pare-brise) qu'il ne mélange qu'à
      proportion de quelque chose ; *un masque* (la peinture d'un skin, sous
      l'alpha de la diffuse) ; et *un objet entier* (`ksBrokenGlass`, la vitre
      brisée, toujours présente dans le modèle). Un même matériau peut mentir
      sur plusieurs de ses champs à la fois — `ksWindscreen` s'est trompé trois
      fois de suite (texture, opacité, exposant spéculaire). Donc : devant un
      défaut visuel, **ne pas s'arrêter au premier champ coupable**, et
      regarder aussi ce qui est dessiné par-dessus.
      Le choix du LOD par l'utilisateur est **abandonné** (2026-11-15) : il
      visait la vitesse, et une conversion prend 0,5 s même en dev ; un LOD
      plus léger n'apporterait qu'un aperçu moins beau. À rouvrir seulement si
      un modèle trop lourd se montre lent à ouvrir — et alors par un repli
      automatique, pas par un réglage.
      Le réglage de qualité se réduit au suréchantillonnage : une passe SMAA
      a été essayée, déplacée, puis retirée faute de gain visible pour un
      gigaoctet de mémoire. Il subsiste du crénelage sur les lignes claires
      quasi horizontales ; le prochain essai est **en amont** (normales,
      rugosité), pas un filtre de plus. PREVIEW§15 point 8.
      **Proposé : une séance de comparaison systématique**, la `preview.jpg`
      de chaque skin à côté de notre aperçu 3D, sur un large échantillon de
      mods et de voitures de base, pour chasser les défauts de conversion qu'on
      ne voit qu'en regardant voiture par voiture. Le banc des vignettes
      (GRILLE§6.2, bascule « comparer à l'image d'origine ») en donne déjà
      l'outil : même angle, même voiture, même livrée. Premier cas repéré au
      passage (2026-11), et corrigés : les **phares du Cayenne**, bleus chez
      nous, et ceux de la **488 GT3**, jaunes dans le jeu et sombres chez nous
      (écarts n°32 et n°33 de `kn5-format.md`). L'écart n°33 n'est appliqué
      qu'aux caches : à toute la voiture, il noircit les habitacles — à
      reprendre si l'éclairage se rapproche de celui du jeu. Pour juger, comparer formes, matières et couleurs
      plutôt que la luminosité absolue : les `preview.jpg` passent par un
      étalonnage propre à l'outil de Kunos (gamma, saturation, contraste ;
      voir le chantier des vignettes), que l'aperçu 3D ne reproduit pas.
      Relevé à l'écran le 2026-11-11 : quatre défauts corrigés (camions
      « traffic », volant de la R34 Omori, peinture de la 504, vitres des
      vignettes — écarts n°28 à 30), puis deux pistes menées dans la foulée,
      **à juger à l'écran** :
      - **une bande lumineuse à hauteur de voiture** autour du studio
        (`HORIZON` de `showroomEnvironment.ts`, intensité 1,5 choisie sans
        mesure) : les chromes et les réflecteurs de phares avaient tout noir à
        refléter. Elle change le rendu de toutes les voitures, vignettes
        comprises (`RENDERER_VERSION` 7) — y compris Officiel, dont les valeurs
        avaient été mesurées sans elle : à remesurer si l'écart au jeu bouge ;
      - **les cartes de détail répétées** (écart n°31) : le tissage du carbone
        de `ks_lamborghini_sesto_elemento` revient de près dans l'aperçu 3D,
        pas sur les vignettes, où il tombe sous le pixel. La carrosserie reste
        mate : c'est ce que la config livrée avec CSP déclare
        (`Material_CarPaint_Matte`), et le jeu la montre ainsi.
      Reste, de ce relevé, la calandre violette de `peugeot_504`, pas encore
      examinée.
      **Phares sombres, relevé du 2026-11-15.** La bande lumineuse n'y a rien
      changé. Deux corrections, deux causes :
      - l'intérieur d'un phare déclaré par CSP (`INSIDE`) émet sa couleur
        (PREVIEW§6.4) : la Celica est réglée, vu à l'écran ;
      - un matériau `isAdditive = 1` garde sa texture et reçoit un reflet
        ajouté au lieu d'être lu comme un métal (PREVIEW§6.2) : 402 matériaux
        sur 173 voitures. Gain faible sur les phares de la M3 E30 DTM et de la
        458. Chrome vérifié sans régression sur la MX-5 ND (`EXT_Chrome`) ;
        la Fairlady Z S30 et la Skyline R34, d'abord proposées, sont protégées
        et ne se comparent pas. À regarder encore au passage : l'Audi R8 Plus,
        la 718 Cayman S, la Praga R1 (chrome devenu plastique gris = régression).
      Ce qui manquait surtout était la **lumière sur l'avant** de la voiture :
      les phares Kunos sont des photos claires que le jeu éclaire de face, et
      que notre studio, éclairé par le haut, laissait dans l'ombre (même cause
      pour la 595 et la GTA, dont la vitre de phare est une photo opaque
      assombrie par l'écart n°33). Un panneau doux côté caméra
      (`FRONT_FILL` de `showroomEnvironment.ts`, renderer 8) les éclaire :
      jugé « beaucoup mieux » à l'écran, intensité choisie à l'œil. Le preset
      Officiel avait été mesuré sans lui : à remesurer si l'écart au jeu bouge.
      La bande lumineuse, qui n'avait rien changé aux phares, reste à juger
      sur les chromes ; la retirer si elle n'y apporte rien.
      (R et B de `txMaps` : question close, par la négative ; la métallicité
      vient de `fresnelC` — écarts n°7 et n°10 de `kn5-format.md`.)
      Trois règles à ne pas perdre de vue :
      **`preview::CONVERTER_VERSION` s'incrémente dès qu'on touche au rendu
      produit** (sinon les anciens `.glb` restent servis — la version est dans
      le *nom* des entrées de cache, ce qui permet aussi d'effacer les
      périmées) ; **une conversion ne se valide jamais sur une seule voiture**
      — l'atlas de la MX-5 est symétrique et a masqué une erreur de repère
      pendant deux lots ; et **le `preview.jpg` d'un skin est une référence de
      cadrage, pas de luminosité** — il est plus sombre que le rendu du jeu, ce
      qui m'a fait diagnostiquer un écart inexistant.
- [ ] **Enrichissement Wikipédia de la fiche** (fusionné dans
      `main`). Un extrait de l'article du véhicule ou
      du circuit **réel**, dans un onglet à côté de la description de l'auteur.
      Spec : `docs/SPEC-wikipedia-fiche-detail.md`, et son WIKI§1 commande tout —
      la fonctionnalité est **décorative**, donc l'ambiguïté n'affiche rien et
      l'absence n'est jamais une erreur. Son WIKI§2 est juridique et non
      négociable : le texte reste une **collection** (jamais fusionné à la
      description, jamais reformulé, résumé ni traduit — surtout pas par un
      modèle de langage), sinon le ShareAlike de CC BY-SA remonte sur l'app.
      **Fait : les lots 1 à 3, sans interface** — `src-tauri/src/wiki/` : les
      trois tables dans l'overlay (WIKI§3), la chaîne de repli et la remontée d'un
      cran (WIKI§5), le client Action API (WIKI§6), et l'appariement automatique des
      voitures et des circuits (WIKI§4) avec sa commande de calibration.
      **Le `allow(dead_code)` du module est retiré** (2026-09-17). Il datait du
      temps où rien n'appelait le module ; une fois un appelant venu, il
      masquait 13 warnings au lieu de les justifier. Les sept qui n'étaient pas
      le banc de calibration ont été tranchés un par un, et **trois étaient des
      implémentations supplantées** que le code documentait déjà ailleurs :
      `WikiClient::search` et `parse_search` interrogeaient
      `wbsearchentities`, abandonné après mesure — « BMW M3 E30 » n'y rend
      *rien*, l'item s'appelant `BMW M3` — au profit de `search_pages`, dont le
      doc-comment porte la démonstration ; `COORDINATE_LOCATION` nommait une
      propriété que `list=geosearch` résout côté serveur et que la requête
      n'envoie jamais ; `EntityTitles::langs` était doublé par
      `available_langs`, construit dans `api.rs` et seul à alimenter le
      sélecteur. Supprimés. Les trois survivants disent leur raison sur place :
      `ROUTE_TYPES` **porte une décision** — les routes ne s'apparient pas
      automatiquement, et `matchtrack` dit les y laisser pour la correction
      manuelle —, `Candidate::name` sert le banc, `article_lang` sert son
      propre test. Le banc garde une allowance **à son échelle**, dans
      `calibrate.rs`, avec la raison : il est injoignable par conception.
      **Les identifiants Wikidata sont dans `wiki/ids.rs`**, un par un relevés
      sur l'API vivante (WIKI§4.4 l'exige) — le libellé en commentaire est celui
      que l'API a rendu, et chaque entrée dit sur quel item réel elle a été
      confirmée. Ne pas en ajouter de mémoire.
      **Les seuils sont dans `Prefs`** (`wiki_match_*`, `wiki_track_*`) et la
      liste de nettoyage des noms dans `rules/wiki-matching.json`, semée dans
      le dossier de config et éditable — WIKI§4.3 l'exige, et c'est ce qui permet
      de régler la reconnaissance sans release.
      **Pour calibrer** (rien n'est persisté, le rapport sort en Markdown) :
      ```
      PITBOX_WIKI_LIMIT=20 cargo test --lib wiki -- --ignored --nocapture calibrate_the_library
      ```
      Quatre mesures ont corrigé la spec, et elles ne se retrouvent pas deux
      fois :
      - **La recherche géographique des circuits tourne sur Wikidata, pas sur
        Wikipédia.** L'article anglais « Nürburgring » n'a *aucune* coordonnée
        GeoData (Suzuka non plus) : le `list=geosearch` de la WIKI§4.2 ne peut
        structurellement pas rendre le circuit qui lui sert d'exemple. L'item
        Wikidata porte bien P625, et y chercher rend des Q-ids directement.
      - **Le filtre de type porte toute la stratégie circuit.** À 5 m du
        Nordschleife, les vingt items les plus proches sont dix-neuf éditions
        de Grand Prix, un village, un château et un ruisseau — le circuit n'y
        est pas, une vingtaine d'items partageant la coordonnée exacte. D'où
        `gslimit=50` et l'allowlist de `ids::TRACK_TYPES`.
      - **Les coordonnées viennent de CSP, pas des `geotags`.**
        `sun::track_location` les résout déjà pour 445 circuits ; les `geotags`
        des circuits Kunos sont le littéral `["lat", "lon"]`.
      - **L'année n'existe presque jamais** : aucune voiture mesurée ne porte
        P571, seules les générations portent P580/P582. Elle est donc un bonus
        quand elle existe et jamais une pénalité quand elle manque — son poids
        quitte le dénominateur.
      Trois choses à savoir avant d'y toucher :
      - **Le client HTTP est WinHTTP**, via le crate `windows` déjà présent
        (`wiki/http.rs`) : le projet n'avait aucun client HTTP, et deux GET
        JSON ne justifiaient pas une trentaine de crates plus une pile TLS.
        L'OS fournit TLS, proxy, redirections et délais. Les deux solutions
        écartées (`reqwest` + `native-tls`, `ureq`) sont notées dans le fichier
        avec ce qui les ferait gagner — le jour où l'app cesse d'être
        Windows-only, c'est `reqwest`. Corollaire : tout est **bloquant**, donc
        les futures façades passent par `spawn_blocking`.
      - **Les deux formats de réponse ont été relevés sur l'API réelle**, pas
        déduits : `query.pages` est un *tableau* en `formatversion=2`, le
        parent se lit en `claims.P361[0].mainsnak.datavalue.value.id`, et les
        sitelinks mélangent `commonswiki` aux langues. Un test ignoré
        (`talks_to_wikipedia_for_real`) rejoue le tout contre le vrai service —
        c'est la seule preuve que le FFI WinHTTP fonctionne, la CI ne
        l'exécutant pas (WIKI§11 : aucun test ne dépend de Wikipédia).
      - **Un 404 et un réseau coupé ne sont pas le même non-résultat**
        (`api::Fetched`). Les confondre écrirait « pas d'article » dans le
        cache négatif pour 90 jours à cause d'un tunnel.
      **La calibration a tourné** (335 mods) et les seuils livrés sont les
      siens, plus ceux du WIKI§13. Elle a corrigé quatre choses que le raisonnement
      n'aurait pas trouvées, toutes consignées dans le code :
      - `wbsearchentities` **cherche par préfixe de libellé** : « BMW M3 E30 »
        n'y rend *rien*, aucun item ne s'appelant ainsi. C'était la cause
        dominante des 264 échecs du premier passage. La recherche passe
        désormais par le moteur plein texte de Wikipédia, qui rend « BMW M3 »
        en tête — et « Abarth 500 » pour une variante sans article à elle, ce
        que la WIKI§4.1 veut explicitement.
      - **`gsradius` est plafonné à 10 km par l'API**, qui refuse la requête
        entière au-delà. Un rayon de 25 km a transformé *les 24 circuits* en
        « réseau indisponible » d'un coup — c'est à ça que ressemble une panne
        systématique à côté d'une vraie coupure.
      - **Les routes ne s'apparient plus automatiquement** (écart assumé avec
        la WIKI§4.2) : une rue est à portée de n'importe quelle coordonnée, et le
        nom ne peut pas arbitrer puisque la spec a choisi les coordonnées
        *parce que* « Shutoko » ne ressemble pas à « Metropolitan Expressway ».
        Quatre articles faux pour une poignée de justes. Shutoko et les touge
        relèvent désormais de la correction manuelle (WIKI§7.6).
      - **Un item sans libellé anglais revenait sans nom** et marquait 0 contre
        tout — d'où `borrow_labels`, qui reprend le titre trouvé par la
        recherche.
      Résultat : 15 circuits retenus, tous justes (Monza retrouvé par le repli
      sur le nom, ses coordonnées CSP étant celles de Milan), contre 0 avant.
      **Les six lots du WIKI§12 sont faits.** L'onglet vit dans la fiche
      (voitures et circuits), la correction manuelle y est, et
      `Réglages › Wikipédia` porte l'interrupteur, la langue, la purge du cache
      et l'export des corrections.
      **Quatre écarts assumés avec la spec, tous décidés avec l'utilisateur
      après l'avoir vu à l'écran** — ils sont écrits dans le SPEC de la
      fonctionnalité, pas seulement ici :
      - **L'onglet est permanent** : sans article, il propose d'en associer un
        (WIKI§7.1).
      - **L'article entier et rendu** (contre la WIKI§7.3, qui n'en voulait que
        l'introduction en texte brut) : sections, sommaire, tableaux, infobox.
        Le HTML n'est jamais injecté tel quel — `wikiHtml.ts` **reconstruit**
        un arbre depuis une liste blanche, la webview ayant accès à `invoke`.
        Aucune dépendance ajoutée pour ça.
      - **Les images sont affichées** (contre la WIKI§9). Ses trois objections
        étaient exactes et sont traitées, pas contournées : **Commons
        uniquement** (`imagerepository == "shared"`), ce qui écarte
        structurellement l'usage loyal puisque Commons n'accepte que du libre ;
        auteur et licence sous chaque image, non masquables.
      - **Le mot « extrait » quitte l'attribution** (WIKI§7.4) : il était exigé
        parce que ne montrer qu'un fragment est une modification. Montrer le
        texte entier est le régime **plus simple**, pas plus risqué.
      **Reste une seule chose : régler les seuils sur les corrections
      manuelles.** Tout le code est livré ; ce qui manque est une **mesure**,
      et elle demande que l'utilisateur ait corrigé un paquet d'articles.
      **Pourquoi ça attend, et pourquoi ça vaut le coup d'attendre.** Le
      rapport de calibration dit aujourd'hui « score 0,689, marge 0,122 », il
      ne dit jamais *juste ou faux* : sans vérité terrain, un seuil s'arbitre
      au jugé — c'est ainsi que le plancher a été posé à 0,70, en relisant onze
      lignes à la main. Chaque correction faite dans l'onglet est au contraire
      un **exemple étiqueté** (`wiki_link` en `source = 'manual'`). À partir
      d'une cinquantaine, la calibration peut comparer son propre verdict aux
      réponses de l'utilisateur, sortir un vrai taux de justesse, et surtout
      essayer des dizaines de combinaisons de seuils **hors ligne** contre ces
      étiquettes.
      **Pour reprendre à froid :**
      1. Vérifier la matière : `SELECT COUNT(*) FROM wiki_link WHERE
         source='manual'` dans `%APPDATA%\com.pitbox.app\overlay.sqlite`. Sous
         une cinquantaine, il n'y a pas encore de quoi mesurer — demander à
         l'utilisateur de corriger au fil de sa navigation.
      2. Faire tourner la calibration, qui ne persiste rien :
         ```
         cd src-tauri; cargo test --lib wiki::calibrate::tests::calibrate_the_library -- --ignored --nocapture
         ```
         (`PITBOX_WIKI_LIMIT` raccourcit un premier passage, `PITBOX_WIKI_REPORT`
         choisit où le Markdown atterrit ; le rapport par défaut va dans le
         dossier de config.)
      3. Ajouter au rapport la comparaison aux étiquettes : pour chaque mod
         corrigé à la main, le verdict du moteur est **juste**, **faux** ou
         **absent**. C'est ce qui transforme le rapport d'un décompte en mesure.
      4. Balayer les couples (`wiki_match_min_score`, `wiki_match_min_margin`)
         sur ces étiquettes et retenir celui qui maximise les justes sans
         laisser passer de faux — la WIKI§1 échange volontiers du rappel contre de
         la précision.
      **Deux pièges à ne pas réintroduire :**
      - **La calibration doit comparer le verdict brut du moteur aux
        étiquettes, sans jamais lire `wiki_link`.** Sinon elle se note sur ses
        propres copies : les appariements qu'elle a elle-même écrits, et les
        entrées livrées, lui renverraient ses réponses comme si c'était la
        vérité.
      - **Un mod de `no_counterpart` n'est pas un manque.** La séparation
        existe déjà dans le rapport (`rules/wiki-links.json`) et c'est elle qui
        empêche de régler les seuils contre du bruit — 129 « sans candidat »
        dont une bonne part sont des succès ne veut rien dire.
      Diagnostic d'un mod isolé, quand un article n'apparaît pas :
      ```
      $env:PITBOX_WIKI_MOD = "ks_ferrari_sf15t"; cargo test --lib wiki::calibrate::tests::what_the_fiche_gets -- --ignored --nocapture
      ```
      Il dit où la résolution s'arrête — appariement, langue, ou réseau —, trois
      causes que rien ne distingue à l'écran.
      **Les images s'ouvrent en grand**, et c'est `Lightbox` qui le fait —
      la visionneuse partagée des captures et des backgrounds, à qui on a
      ajouté deux choses : le **crédit avec son lien Commons** (WIKI§9 : sans lui
      l'image ne peut pas être affichée du tout) et une **source de repli**,
      parce que MediaWiki refuse d'agrandir au-delà de l'original et que rien
      dans l'URL ne dit où il est — on demande 1600 px, on retombe sur la
      vignette au premier échec.
      **L'erreur à ne pas refaire, elle, vaut d'être écrite** : une deuxième
      visionneuse a d'abord été écrite sans chercher si l'app en avait une.
      Elle fonctionnait à la souris et au clavier, et elle était **cassée à la
      manette** — `nav.inputCapture` est le drapeau par lequel une visionneuse
      dit à `gamepadNav` de se taire, si bien que sans lui le B fermait la
      fiche derrière l'image et gauche/droite changeaient de mod. Le
      commentaire de `gamepadNav.ts` décrivait le piège mot pour mot. Une
      brique recopiée ne coûte pas seulement du style dupliqué : elle **perd
      les comportements que l'originale avait appris**.
      **Idée notée, pas un chantier** (« pas très important », dixit
      l'utilisateur) : **ouvrir les articles liés dans l'app**. Tout le pipeline
      existe déjà — un `/wiki/Titre` se résout, se récupère et se rend comme
      l'article principal. Ce qui retient n'est pas technique : l'onglet
      deviendrait un navigateur, il lui faudrait une pile de retour, et surtout
      il **dériverait du mod auquel il appartient** — on lirait « Grand Prix
      d'Allemagne 1976 » dans la fiche d'une Ferrari. Le cache gonflerait sans
      borne claire et l'attribution devrait suivre chaque page visitée. À
      trancher comme une question d'UX, pas à glisser dans un lot.
      TTL : 30 jours en positif, 90 en négatif.
- [ ] **Signature Authenticode** : le workflow est prêt, il attend un
      certificat. Définir la variable de dépôt `SIGN_COMMAND` suffit à
      l'activer — voir `docs/windows-code-signing.md` (lire **avant** d'acheter,
      deux pièges y sont documentés). Repo passé public, `v0.1.0` publiée,
      README doté de la « Code signing policy » exigée : candidature déposée
      auprès de la SignPath Foundation (certificat gratuit, projet open
      source), réponse attendue par email. Si refus ou trop long, plan B
      documenté : Certum Open Source Code Signing (~49€/an, cloud SimplySign,
      pas de jeton USB).
- [ ] **Refonte de la navigation et des fiches** — **livrée et entièrement dans
      `main`**. Rail à deux rangs, inventaire unique des
      compléments, une seule anatomie de fiche, notes sur toutes les entités.
      **Spec, maquette et plan de livraison dans `docs/`** —
      `PLAN-refonte-navigation.md` porte l'ordre des lots et, surtout, les
      **mesures faites sur la bibliothèque réelle avant de commencer** : elles
      ont supprimé un lot entier (la détection CSP des voitures existe déjà,
      167 sur 311) et démenti le fourre-tout redouté (19 des 28 mods « autres »
      sont des mannequins). **Les neuf lots sont faits** (L1 à L9) **et
      fusionnés** : il ne reste aucune branche et le palier du plan est passé.
      Ce qui suit n'est donc plus du code à livrer, mais des questions ouvertes.
      Le détail lot par lot, avec ses écarts assumés, est dans le plan — ne pas
      le recopier ici.
      **Quatre points de la spec sont tombés à la mesure** plutôt qu'en
      implémentation, et c'est le genre d'information qu'on ne retrouve pas
      deux fois : la détection CSP des voitures existait déjà (167 sur 311),
      l'export des notes n'a nulle part où aller (il n'existe aucun export des
      métadonnées de l'overlay), la valeur d'origine des unités est déjà la
      seule affichée (rien n'est converti), et le retrait des mannequins de
      l'inventaire — pourtant demandé par le REFONTE§5 — s'est révélé **nuisible** :
      la galerie de l'écran Pilote est un sélecteur, elle ne gère rien, et les
      en retirer supprimait le seul endroit d'où on pouvait les désactiver ou
      les supprimer. Les livrées tranchent par l'exemple : **choisir et gérer
      sont deux gestes, ils peuvent avoir deux écrans.**
      **Reste trois questions, aucune ligne de code en attente** : « aussi
      dans … » (REFONTE§4.5, un mod rattaché à plusieurs entités), les points
      ouverts de REFONTE§14 à reposer avec l'inventaire réel sous les yeux, et le
      markdown dans les notes (demandé à l'usage le 2026-09-11, voir le 4bis du
      plan).
- [ ] **Taxonomies (`SPEC-taxonomies.md`) — familles et onglet Catégories
      livrés.** L'index de bibliothèque (`SPEC-index-bibliotheque.md`) est
      fait : `car.category_families` dans les règles, huit familles livrées,
      un filtre `Famille`, et l'onglet Catégories de l'Atelier qui les édite.
      Découpage convenu avec l'utilisateur, un lot à la fois avec une pause
      pour regarder : **Catégories (fait)**, **Pays (fait)**, **Marques
      (fusions) (fait)**, **Marques (logos) (fait, à valider)**. **Reste** :
      **la validation du seuil de fond cuit sur le gros corpus** (l'autre PC,
      via l'outil de relevé — le banc `logos::tests::real_install_logos` en
      est l'amorce). Les emblèmes de TAXO§10 sont posés pour les marques
      (suggestions et jetons de l'éditeur de filtre, puce à valeur unique) ;
      les icônes de famille n'y sont pas encore — le filtre Famille montre
      ses noms seuls. Le raccourci de la fiche vers `Atelier › Marques` est
      une entrée du menu ⋮ (« Éditer la marque … ») plutôt qu'une action sur
      le nom dans le sous-titre : même chemin, sans un second geste caché
      dans une ligne de texte.
      **Marques (logos).** Écarts assumés : (1) la résolution est plafonnée à
      128 px dans l'élection (mesuré : sans ça, un Nissan unique de 4096 px
      battait le logo de sept voitures) ; (2) la pastille reprend `--txt`, le
      ton clair de l'app, plutôt que le `#ececed` de la spec — pas un gris de
      plus pour une surface ; (3) les choix de logo sont indexés par le nom de
      marque : fusionner ou renommer une marque ne les emporte pas (à
      reprendre si ça gêne à l'usage) ; (4) le « fanion de curation » de la
      ligne ne tient compte que des fusions, pas du choix de logo.
      **Marques (fusions).** La marque se décide dans `harmonize::compute`
      (règle, sinon fichier, puis fusions, puis casse/accents) — c'est donc
      `Harmonized::brand` qui porte la marque rangée, pas seulement la
      correction d'une règle ; `ENGINE_VERSION` 6 pour que la bibliothèque
      existante soit rangée au démarrage. La fusion automatique vise
      l'orthographe **majoritaire de la bibliothèque**, faute d'une liste de
      référence comme celle des pays du jeu. **Les règles sur le nom se créent
      aussi depuis l'onglet Marques** (« quand leur nom contient »), sans
      changer de maison : décidé avec l'utilisateur après mesure — la seule
      correction livrée qui agit chez lui range deux VRC Auriel 4 sous Audi,
      et leur champ marque dit `VRC` : une fusion aurait emmené les quatorze
      VRC. **Piège de la première version, relevé à l'usage** : le geste
      partait de la marque de DÉPART (« envoyer ces voitures ailleurs ») et ne
      cherchait que dans ses voitures ; l'utilisateur, dans Lamborghini, a
      tapé `lanzo` et ne trouvait rien — la Lanzo était chez RSS. On pense
      depuis la marque d'arrivée : le mot cherche dans toute la bibliothèque.
      Même relecture pour les libellés : « orthographes fusionnées » et
      « rangées ici par leur nom » ne disaient pas en quoi elles différaient ;
      deux lignes parallèles (« quand leur fichier écrit la marque » / « quand
      leur nom contient ») le disent. **TAXO§8 ne s'applique pas ici** :
      les `brand_fix` sont des règles « le nom contient X », une heuristique,
      pas une correspondance exacte — elles restent dans Règles (REGLES§11 les
      y range aussi). Écarts assumés : pas d'emblème dans la liste (lot
      logos), et la proposition « Nismo → Nissan » de la maquette ne sort pas
      (distance 2 sur cinq lettres, au-delà du seuil) — mieux vaut rater une
      proposition que d'en faire des fausses.
      La tuile de marque de l'index montre désormais le logo élu (TAXO§4) ;
      l'élection provisoire par le plus petit id (`brandBadges`) est retirée.
      **Deux écarts assumés avec les specs, à ne pas « corriger » sans les
      relire.** (1) Les familles sont un filtre **à part** (`family`), pas le
      filtre `category` réinterprété : la puce « même catégorie que ma
      voiture » du bloc Adversaires pose `category` = premier tag `#`, et une
      famille aurait élargi une grille GT3 à toutes les voitures de course.
      La colonne Catégorie du tableau montre donc toujours le premier tag `#`.
      (2) La table des familles n'est **pas** une copie TypeScript : elle vit
      dans les règles Rust, là où l'onglet Catégories l'éditera — la table
      d'alias de pays a eu un doublon TS, et c'est le doublon invisible qui
      gagnait.
      **Mesure qui a fixé le seed** : sur les 359 voitures du corpus (tags des
      `ui_car.json`), seuls 238 portent un tag `#` — des familles construites
      sur les seuls `#` auraient laissé un tiers de la bibliothèque « Non
      classé ». Le seed compare donc tous les tags (sans `#` de tête) : 601
      appartenances, 34 non classées, presque toutes du trafic. `sport` (12
      voitures, surtout DDM) et `jdm` restent hors familles : ambigus, et la
      spec veut que `#jdm` reste un genre.
      **Piège payé sur l'onglet Catégories** : « Rétablir » une famille
      reprenait ses tags d'origine mais laissait tomber ceux qu'elle avait
      gagnés — un `gt3` déplacé dans Classique puis Classique rétablie, et
      `gt3` n'était plus dans aucune famille : Course perdait ses GT3 sans
      qu'on y ait touché. Ils retournent désormais dans la famille qui les
      livre (`restoreFamily`, testé).
      **Pièges payés sur les pays.** (1) La première traduction retrouvait
      le code ISO par le **nom anglais** dans la table de régions du moteur :
      33 des 221 noms du jeu n'y ont pas de correspondance exacte (Tchéquie,
      Russie, Turquie, Hong Kong…), et la correspondance par nom rendait en
      silence des **codes retirés** qui portent encore le même nom — `UK` au
      lieu de `GB`, `FX` (France métropolitaine) au lieu de `FR`, `YU`, `DY`,
      `HV`, `TP`. D'où la table alpha-3 → alpha-2 de `nationalities.rs`, les
      codes retirés exclus et un test qui les nomme. (2) Le drapeau de la puce
      se cherchait **par le libellé** : traduire le libellé l'éteignait. Il se
      cherche désormais par la valeur (`ChipValue`).
      **Écart assumé** : la spec voulait un jeu de drapeaux SVG embarqué
      (TAXO§3.1) ; l'app garde ceux du jeu (`content/gui/NationFlags/`), déjà
      présents, qui couvrent les 221 pays et les quatre nations britanniques
      que l'ISO ne connaît pas. Et le nom rangé reste le nom anglais du jeu, pas
      le code : c'est la clé du drapeau et de la table de CM ; le code n'est
      que dérivé, pour traduire.
      **À surveiller** : chaque modification de l'onglet réharmonise toute la
      bibliothèque (le pays est décidé à l'écriture). Non mesuré sur la
      bibliothèque réelle — si c'est lent, regrouper les écritures.

      **Street et Race, de fourre-tout à résiduelles (2026-12-02).** La classe
      ne nourrit plus aucune famille (`familyTagsOf`, `harmonize::family_tags`,
      `mcp::classification`) ; trois entrées calculées ferment la liste, dans
      l'index, le filtre `family` et Classement › Familles (TAXO§6.1) ; le
      rapport de mise à jour compte les attributions de musique sans effet
      (`music_without_effect`). Mesuré sur 430 voitures, familles du point 3
      créées : GT 48, Hatchback 12, « Autres · route » 33, « Autres · course »
      16, « Non classé » 1, contre 429 voitures dans Street ou Race avant.
      **Reste** : le promote (retrait de `street`/`race`, ajout de `gt` et
      `hatchback` au catalogue, avec les clés `families.*` à retirer), le
      test du catalogue promu, et le regard à l'écran. Pas de famille pour
      `van` (deux Berlingo jouables, pas du trafic) ni pour `cup` (`tt cup`,
      `van` (deux Berlingo jouables, pas du trafic). **Monotype, Stock car et
      Tuner (2026-12-02)** : trois familles de plus dans la surcouche, icônes
      dessinées ; `trans am` rejoint Muscle, `drm`, `group 5` et `group a`
      Touring, `group 3` et `group 4` GT. **Limite connue** : le catalogue
      fusionne `gra` en `#rally` + `group 3`, donc la M3 Groupe A tombe aussi
      en GT, et `rally gr4` ajoute `group 4`, donc ses voitures de rallye
      entrent aussi en GT ; à reprendre côté règles, pas côté familles.
      Deux règles de nom en **mot entier** (`cup` → `#cup`, `tuned` →
      `#tuned`, champ `whole_word` d'une règle `name_to_tag`, absent = comme
      avant) ; l'éditeur de règles le conserve sans l'afficher. **Les
      vitrines ne sont pas un angle mort des règles** : leur squelette garde
      les `ui/`, que le moteur relit ; le test
      `a_showcase_mod_is_reclassified_by_a_new_rule_like_any_other` le fige.
      Les neuf Caterham de la vitrine sans tag de règle n'en ont pas parce
      qu'aucune règle ne reconnaît leurs tags (`trackday`, `lightweight`…) ;
      33 voitures complètes sur 331 sont dans le même cas.
      **`whole_word` est visible et modifiable** dans l'éditeur (case « mot entier »,
      cochée pour une règle neuve). **Effets de bord corrigés (2026-12-02)** :
      `gra` (Groupe A) n'ajoute plus `#rally` ni `group 3`, `rally gr4` n'ajoute
      plus `group 4` — sinon des Groupe 4 de rallye et des Groupe A entraient en
      GT. `lmgt` n'ajoute plus `vintage` (la catégorie a couru de 1999 à 2010 : pas des
      classiques). **Laissé** : `gt2` devient `gt500` dans `pitbox.class.gt500`.
      **`rules:promote` livre tout le contenu de la surcouche**, y compris ce que
      l'utilisateur a ajouté sans y penser : une règle de marque « abflug →
      Toyota » (ABflug est un préparateur, pas une marque) est partie au
      catalogue au promote du 2026-12-02 et a été retirée à la main. **Relire
      `rules:diff` en entier avant chaque promote.** **`set_reverted` repose sur
      un état global du processus** (`PINNED` : le catalogue épinglé que lisent
      `default_rules` et `taxonomy::catalog`) : l'appeler dans un test épingle le
      catalogue pour tous les tests qui tournent en parallèle, donc « Revenir »
      n'est pas testé de bout en bout ; le test de mise à jour rejoue le
      classement sous le catalogue précédent à la place.
      **Classic d'après l'année (2026-12-02, TAXO§7.3), dans le catalogue.** Nouvelle liste de règles `year_to_tag` (crate `catalog`,
      `CarRules`, surcouche, partage, MCP) : `before: 1990` pour l'année connue,
      `unknown_tagged` pour l'absence d'année ; `apply_car` et `harmonize::compute`
      reçoivent l'année, celle de la fiche (`ModRow.year` : correction à la main,
      sinon fichier, sinon table du jeu) ; enregistrer une année sur la fiche
      re-harmonise la voiture. Les deux règles, `pitbox.category.classic-from-year`
      et `pitbox.category.classic-without-year`, sont écrites à la main dans
      `default-tag-rules.json` (le hash de contenu est calculé, `rules:diff`
      ne voit rien en attente) et paraissent dans Classement › Règles (badge
      PIT BOX, bascule, compteur) avec les mêmes gestes que les autres : modifier
      (le seuil d'une règle livrée la dérive), dupliquer, rétablir, supprimer,
      « + ajouter ». Une règle à soi peut lire « année avant », « année dès »
      (`since`) ou « sans année, tagué », et donner le tag d'une autre famille. Le seuil 1990 exclut 1990 : la Corvette ZR-1 1990, la 190E Evo II
      et deux Formula RSS 1990 quittent Classic. Un tag `classic` écrit tel quel
      dans un fichier rattache toujours à la famille (même clé que `#classic`).
      **Six familles de plus (2026-12-02, TAXO§3.2), en cours.** Muscle,
      Supercar, Touring, Offroad, Kart, Misc : écrites dans la surcouche de
      l'utilisateur (`taxonomy.json`, avec une copie
      `taxonomy.before-families-20261202.json`) puis `rules:diff` ; **le
      `rules:promote` attend son feu vert** après relecture dans Classement ›
      Familles. Mesuré sur sa bibliothèque (430 voitures) : 86 voitures
      changent de famille — Supercar en prend 57 et Muscle 6, tous retirés de
      Sportscar (63 le quittent pour de bon, les autres gardent le tag
      `sportscars`) ; Touring en prend 20, **sans qu'aucune quitte Race** (le
      tag de classe `race` les y retient) ; Offroad prend les 3 SUV de Street ;
      Kart et Misc ne remplissent aucune voiture (aucun tag de ce genre dans sa
      bibliothèque : un test sur le catalogue promu les couvre). **À traiter
      plus tard, signalé sans l'être** : (1) Race garde ce que les tags de
      classe y mettent — 188 voitures par `race`, dont les 20 de Touring ;
      (2) les tags composés `vintage touring` (10 voitures), `vintage gt` (16)
      et `vintage supercars` (12, dont 11 reçoivent aussi Supercar par un autre
      tag) restent dans Classic seul ; (3) **l'utilisateur penche pour déduire
      Classic de l'année** plutôt que de tags composés — ce qui ferait d'une
      Touring des années 60 un croisement Touring ET Classic sans tag dédié, et
      supprimerait la famille `vintage *`. Pas décidé : à mesurer sur
      `mods.year` (couverture de l'année dans sa bibliothèque) avant de s'y
      engager.

- [ ] **Catalogue de règles et surcouche (`SPEC-regles.md`) — lots 1 à 5 faits.**
      Ordre convenu avec l'utilisateur : (1) deux couches pour les tables de
      taxonomie **— fait**, avec les marques livré / ajouté / retiré dans les
      onglets et `rules-tool` (`diff`, `promote`) pour promouvoir une
      curation faite dans l'app vers le catalogue ; (2) manifeste des catalogues passés + test « diff
      nul » pour les règles en liste **— fait** ; (3) identifiants stables et surcouche
      pour les règles en liste (marque, classe, fusion de tags, specs) **— fait** ;
      (4) rapport de mise à jour et « Revenir à » **— fait** ; (5) écran
      Règles refait (liste unique, bascules, badges, compteurs d'effet)
      **— fait**. Le lot Marques des
      taxonomies vient **après** le lot 1, pour naître dans le bon format.
      **Mesuré avant de coder**, et ça a décidé de la migration : sur les 9
      versions publiées, les règles embarquées n'ont connu que **2** états
      (v0.1.0→v0.3.1, v0.4.0→v0.7.0) ; les tags de pays sont identiques
      partout ; alias et familles n'ont jamais été publiés. Le `tag-rules.json`
      de la machine de dev, semé le 27 juin, portait encore la liste noire
      `remove` retirée en v0.4 — la preuve que rien ne l'avait jamais atteint.
      **Lot 2, mesuré.** Les règles en liste n'ont **jamais changé** du premier
      commit (63e44ba) à v0.7.0 : seule la liste noire `remove` a disparu (v0.4,
      le moteur ne la lisait plus) et `category_allowlist` est apparue (v0.1).
      Un seul manifeste figé les représente donc toutes
      (`rules/manifests/pre-layer-rules.json`, `rule_manifest.rs`), avec le
      classement de REGLES§13.2 (intacte / supprimée / à l'utilisateur /
      réordonnée), par contenu faute d'identifiants (REGLES§13.3 : une règle
      modifiée se lit comme une suppression plus une règle à lui). Le banc
      « diff nul » (`harmonize::snapshot`) recalcule la classification de toute
      la bibliothèque sans rien écrire ; rejoué sur l'install de dev
      (`cargo test --lib harmonize::tests::real_install_diff_nul -- --ignored
      --nocapture`, sur des copies) : 11 sections intactes, **350 mods, 0
      classé différemment**. C'est lui qui prouvera le lot 3.
      **Lot 3.** 123 identifiants écrits une fois dans le catalogue et dans le
      manifeste (jamais recalculés) ; surcouche par section dans
      `rules-overlay.json` (désactivée / dérivée avec empreinte FNV-1a — pas
      `DefaultHasher`, instable d'une version de Rust à l'autre — / à lui) ;
      `tag-rules.json` migré puis mis de côté en `tag-rules.pre-overlay.json`.
      La crate `pitbox-taxonomy` est devenue `pitbox-catalog` (modules
      `taxonomy` et `rules`). Banc réel : aucune décision, 350 mods, 0 écart.
      **Lot 4.** Découvert en le préparant : **un catalogue amélioré n'atteignait
      jamais la bibliothèque existante** — la classification est stockée, et
      seul un changement de `ENGINE_VERSION` la recalculait au démarrage. Le
      rapport de mise à jour est donc aussi ce qui la recalcule. Écarts avec la
      spec, assumés pour ce lot : pas de compteur **par règle** (« a classé 4
      mods », REGLES§6.3) — le rapport donne le total des mods reclassés, et le
      compteur par règle viendra avec ceux de l'écran Règles (lot 5), qui
      demandent au moteur de noter quelle règle a produit quoi ; pas de bouton
      « Désactiver » sur les lignes du détail ; et le nom d'une version est
      celui de l'app, si bien qu'un build de dev qui change le catalogue sans
      changer de version affiche « Catalogue de règles mis à jour » sans flèche.
      L'interrupteur global « Utiliser le catalogue Pit Box » (REGLES§7) est
      venu avec l'écran Règles (lot 5).
      **Vérifié dans l'app** en simulant une mise à jour (le catalogue « vu la
      dernière fois » privé du tag `tuned` dans Route) : rapport juste, et c'est
      cette vérification qui a trouvé le dernier trou — les **familles ne sont
      pas stockées** (elles se dérivent des tags à l'affichage), donc le banc
      annonçait « 0 mod reclassé » alors que l'index changeait. Le banc les
      calcule désormais : 2 voitures reclassées sur l'install de dev.
      **Mystère non résolu, à surveiller** : sur la machine de dev
      (2026-09-23), un `tag-rules.json` plus ancien est **réapparu deux fois**
      dans le dossier de config, dates d'origine conservées (donc recopié, pas
      réécrit), alors qu'aucun processus de Pit Box ni aucune commande de la
      session ne l'écrivait — une autre session active ou un outil externe
      restent les seules pistes. La mise de côté ne peut plus écraser une copie
      précédente (`tag-rules.pre-overlay-2.json`…), et une réapparition après
      migration laisse désormais un `log::warn!` daté : c'est lui qu'il faudra
      lire à la prochaine occurrence.
      **Piège évité de justesse** : la sauvegarde de démarrage (`backup.rs`)
      copiait `tag-rules.json` mais ignorait les fichiers de décisions — tout
      ce que l'utilisateur fait dans les règles aurait été hors du filet.
      **`promote` pour les règles en liste — fait** (`rules-tool/src/lists.rs`).
      Le fichier est lu en structures typées et non en `serde_json::Value`, qui
      trie ses clés : l'option `preserve_order` qui l'éviterait s'étendrait à
      toute la compilation du workspace, où l'ordre des clés fait l'empreinte
      des dérivations (`content()`). Une promotion à vide rend le fichier à
      l'octet près (testé). Les identifiants retirés vivent dans une liste
      `retired` en tête de fichier, ignorée par l'app : une surcouche qui en
      nomme un garde son entrée sans effet, ce qui était déjà le comportement.
      **Pièges pour la suite.** (a) « La règle utilisateur gagne » (REGLES§3)
      n'a pas le même sens selon le type, **et c'est tranché** : `brand_fix`,
      `class_fix`, `tag_merge` et l'extraction des specs s'arrêtent à la
      première règle qui correspond, `name_to_tag` additionne. Pour les
      premières, la règle de l'utilisateur passe **devant** celles du
      catalogue — c'est déjà là que l'écran Règles l'insère (`unshift`). (b) La couche 4 (corrections manuelles, REGLES§14) existe à
      moitié : tags manuels, nom et description repris, mais rien pour la
      marque, le pays ou la classe d'un mod précis. (c) La liste blanche des
      catégories de circuit est encore une table recopiée : elle rejoint la
      surcouche avec les règles en liste.
      **Lot 5.** L'écran édite la surcouche **geste par geste** au lieu de
      listes entières : chaque bascule, modification ou suppression est écrite
      aussitôt et réappliquée, et la barre « Enregistrer & réappliquer » a
      disparu avec l'aperçu d'impact global — il n'y a plus rien en attente.
      Ce que ça a demandé : (a) le moteur **nomme les règles qui agissent**
      (`Harmonized::fired`), sans rien changer à ce qu'il classe — le champ
      est hors sérialisation, donc hors du banc « diff nul » ; (b) les règles
      de l'utilisateur ont un identifiant (`own-N`), attribué à la
      normalisation et déterministe — c'est à lui que tiennent sa bascule et
      son compteur ; (c) une dérivée faite par l'écran arrive sans empreinte
      d'origine, et c'est Rust qui la remplit — le front ne sait pas calculer
      l'empreinte FNV. Réapplication regroupée en **une transaction** : un
      commit par mod, c'est une synchronisation disque par mod, et chaque
      bascule réapplique désormais. Mesuré sur l'install de dev (350 mods,
      debug) : 0,2 s à l'ouverture, 0,2 s par geste
      (`harmonize::tests::real_install_effect_counters`, ignoré, sur des
      copies). **Écarts assumés** : catalogue éteint, ses lignes disparaissent
      de l'écran plutôt que d'apparaître grisées, et une dérivée y perd son
      `✎` (elle s'applique alors comme une règle à soi, ce qu'elle est) ; les
      règles à soi ne se réordonnent pas entre elles (la plus récente en
      tête) ; le filtre « Mes règles seulement » n'est pas mémorisé.
      **Compteur par règle du rapport et « Désactiver » — faits** : les deux
      classements de la mise à jour (ancien et nouveau catalogue) notent déjà
      qui a agi (`harmonize::snapshot_fired`), le compteur n'a coûté aucune
      passe de plus. Pas de compteur sur les familles et les pays, que le
      moteur ne trace pas. Pas de « Voir » sur une ligne corrigée (la maquette
      de REGLES§6.3 le montre) : la liste des mods reclassés est en bas du
      détail.
      **Export/import — fait** (REGLES§9). Écart assumé avec la spec : elle
      dit qu'une décision visant une règle retirée est « ignorée » à l'import ;
      ici elle est fusionnée et comptée à part, parce que c'est ce que fait
      déjà une mise à jour qui retire une règle (REGLES§4 : éteinte, elle est
      sans effet ; dérivée, elle devient une règle à soi) — deux chemins, un
      seul comportement. L'import **fusionne sans rien retirer** plutôt que
      de remplacer : la question « remplacer ou fusionner ? » n'avait pas de
      bonne réponse avant d'avoir vu le résultat.
      **Reste du chantier** : lancer le relevé sur le gros corpus, ci-dessous.
      **Outil de relevé — fait, dans l'app plutôt que dans `rules-tool`**
      (`survey.rs`, Atelier › Maintenance › « Créer un relevé… »). Changement
      de maison assumé : un contributeur a l'app, pas une chaîne Rust, et la
      moitié du relevé (classement, logos, pays connus du jeu) vit déjà dans
      le crate de l'app. Pour Claude Code sur une autre machine, le même relevé
      sort sans l'app : `cargo test --lib survey::tests::real_install_survey
      -- --ignored --nocapture` (sur des copies, `PITBOX_SURVEY_OUT` pour le
      fichier). Anonyme par construction : identifiants de mods et ce que les
      mods publient, jamais un chemin, un auteur, une note ni un tag saisi —
      un test le vérifie. Il contient aussi les **décisions** de l'utilisateur
      (le contenu d'un export) : c'est exactement ce que `rules-tool promote`
      sait intégrer au catalogue. **Piège payé en le mesurant** : le moteur
      écarte volontairement `street`/`race` (portés par la classe) et les tags
      de pays (qui ne parlent que sans pays déclaré) ; comptés comme
      « inconnus », ils écrasaient la liste (`street` 167, `race` 107, `japan`
      52) — ils sont exclus du décompte. Sur l'install de dev : 324 voitures,
      26 circuits, 1 s, 260 Ko ; 28 voitures sans famille ; en tête des tags
      sans règle, `original` (22), `ddm` (17), `lightweight` (16),
      `#vintage supercars` (12). **Reste** : le lancer sur le gros corpus
      (l'autre PC) — valider le seuil de fond cuit des logos, puis curer et
      promouvoir ce qu'il révèle.
      **Premier relevé réel (2026-09-25)** : 397 voitures, 138 circuits. Il a
      trouvé un défaut du relevé (les tags qu'une famille prend comptés
      « inconnus », corrigé) et un du catalogue (`lmdh` inconnu : les LMDh
      tombaient en `#lmp1`), et donné les propositions de marques RSS/VRC —
      relues par l'utilisateur puis **promues** (2026-09-25) : 46 règles sur
      le nom, 26 packs « pas une marque », 13 fusions de marques, 8 pays, la
      famille Trafic, `lmdh`, `#wsc60`, `#gt1` pour les RSS GT, IMSA GTO. La
      détection des fonds cuits s'est confirmée sur les deux corpus (seul le
      Porsche Kunos, aucune fausse alerte). **Relevé d'un dossier** ajouté
      pour le PC sous Mod Organizer, dont le montage virtuel n'est visible que
      des programmes qu'il lance.
      **Relevé Mod Organizer (678 voitures, 318 circuits)** : deux changements
      décidés avec l'utilisateur. (1) Les familles lisent aussi la **classe**
      (43 non classées → 2). (2) **« Ce n'est pas une marque »** pour les packs
      et séries, la marque lue dans le nom — préféré à une quarantaine de
      règles « le nom contient ferrari → Ferrari », dont la recherche par
      sous-chaîne se trompait (« Formula Ford », « Jordan-Ford », « 2-seater »).
      Limite connue : la recherche ne connaît que les marques de la
      bibliothèque et des fusions ; sur une petite bibliothèque, un
      « Benetton B191 » reste sous son pack faute de Benetton connu. Une liste
      livrée de marques connues lèverait la limite — à faire si ça gêne.

- [ ] **Son d'une voiture Kunos — solution provisoire (B), à reconsidérer
      (2026-10-14).** Pour une voiture Kunos, activer un son écrit dans le
      `sfx/` **du jeu**, hors de `gamebackup.rs`, que la règle d'or n°5 dit
      pourtant de toujours emprunter. L'original est à l'abri dans
      `<lib>/sounds/<voiture>/__original__` (mis de côté tant qu'un mod est
      actif — depuis le 2026-11-29 l'original de la version active, plus une
      copie unique par voiture, §8.3) ; le seul défaut concret était la fenêtre où une app tuée entre
      l'effacement du `sfx/` et la copie du mod laissait la voiture sans son,
      rien ne la réparant hors « son d'origine » à la main.
      - **Fait (B)** : bascule d'un seul geste (préparé dans
        `sfx.pitbox-new`, deux renommages, base écrite avant le nettoyage de
        `sfx.pitbox-old`) et filet au démarrage
        (`submods::recover_interrupted_swaps`, étape `setup.sound_swaps`), qui
        donne à la voiture le son que dit la base. Tout dans `sounds.rs`.
      - **Écarté pour l'instant (A)** : tout faire passer par `gamebackup.rs`,
        fichier par fichier. Ce qu'il faudrait : (1) son balayage de démarrage
        (`restore_orphans`) remet l'original de **toute** sauvegarde que plus
        rien ne réclame — aujourd'hui seuls les ajouts au jeu et les « autres
        mods » réclament —, donc un son actif devrait devenir un troisième
        réclamant, sinon le balayage annulerait le son à chaque démarrage ;
        (2) l'écoute « Origine » (`enginesound::sound_dir`) lit `__original__`
        et lirait la sauvegarde de `game_backup/` ; (3) l'écran Dossier du jeu
        (`gamestate/classify.rs`, `sounds`) classe le `sfx/` par la même
        copie ; (4) reprendre l'existant : les voitures Kunos qui ont déjà un
        son actif avec l'ancienne copie `__original__`. Une session, zone des
        règles d'or, tests d'abord.
      - **Ce qui ferait changer d'avis** : un second mécanisme hors
        `gamebackup.rs` qui écrirait dans le jeu (deux font un motif), un
        bug où `__original__` ne suffit pas (bibliothèque supprimée alors
        qu'un son Kunos est actif : `clean-ac-footprint.ps1` ne le voit pas,
        pas plus qu'il ne verrait `game_backup/`), ou l'envie d'un seul
        registre de ce que Pit Box a changé dans le jeu.

- [ ] **Corrections par mod — reste la classe.** On corrige d'un mod son nom,
      sa description, ses tags (couche 4 de REGLES§14), depuis la fiche
      technique (FICHE§8) son **pays** et sa **fiche technique**, depuis le
      crayon de l'en-tête (2026-10-20, §5bis.3) sa **marque** et son
      **année**, et depuis la puce de catégorie (2026-10-21, §5, REGLES§3)
      sa **catégorie** — voiture forcée, circuit ajouté ou retiré —, qui
      survit à tout recalcul. **Pas encore sa classe.** La couche est celle
      de REGLES§3 : par mod, la plus prioritaire de la cascade, **jamais
      exportée avec les règles ni remontée par le relevé** (elle appartient à
      une bibliothèque, pas à une façon de classer) — elle voyage avec
      l'export de la bibliothèque (`category_user` et `brand_user`, EXPORT§4).
      La marque suit le modèle du nom (une colonne `brand_user` à côté de
      `brand`, que l'harmonisation réécrit, lue devant elle dans
      `overlay::MOD_SELECT`) ; la catégorie a sa table `category_user`, sans
      clé étrangère comme `tech_user`, posée sur le résultat par
      `harmonize::store` et par `categories::apply`, avec le calculé gardé à
      côté. Reste ouvert : (1) la fusion de marques de l'onglet Marques
      s'applique aux marques que l'harmonisation calcule, pas à une marque
      saisie à la main ; (2) une marque ou une catégorie décidée n'est
      « modifiée par vous » que sur la fiche, pas sur la liste ; (3)
      l'historique d'un circuit dit « fiche technique modifiée » quand on
      corrige son année (même décision `tech_user`) ; (4) le champ de tag
      manuel propose les catégories de la bibliothèque, pas les noms traduits
      d'une catégorie de circuit. Demandé par l'utilisateur (2026-09-24) en
      discutant des fausses marques : pour deux ou trois voitures, une
      correction directe est plus simple qu'une règle.

- [ ] **Catégorie calculée : choisir par rang d'exécution des règles
      (REGLES§3), pas par ordre alphabétique.** Aujourd'hui la catégorie
      d'une voiture est le premier tag `#` **par ordre alphabétique** des tags
      que les règles produisent (`rules::pick_category`, un `BTreeSet`) :
      l'ordre d'exécution de REGLES§3 — par couche, puis par rang dans la
      couche — n'y joue aucun rôle, si bien qu'une règle de l'utilisateur
      passée devant celles du catalogue ne change pas la catégorie choisie.
      À faire : garder, pour chaque tag `#` produit, le rang de la règle qui
      l'a produit, et prendre le premier dans l'ordre d'exécution. Change la
      catégorie de voitures existantes : un lot à part, avec un diff attendu
      et expliqué (REGLES§13.5 et REGLES§13.6). Un forçage reste aujourd'hui le seul
      moyen de choisir une autre catégorie sans règle.

- [ ] **Unifier les retours à l'original sur `ManualMark`.** Le nom, la marque
      et l'année reprennent leur valeur d'origine par un lien « Back to
      original » dans le formulaire du crayon de l'en-tête
      (`IdentityEdit.svelte`) ; la catégorie, elle, porte le fanion et le `↺`
      de `ui/ManualMark.svelte` (la valeur calculée en infobulle). Deux
      gestes pour la même idée, selon l'endroit. À faire : le fanion et le `↺`
      de `ManualMark` sur ce que le formulaire a modifié (puce du nom, de la
      marque, de l'année, dans l'en-tête), le lien du formulaire restant un
      raccourci ou disparaissant ; et la même chose pour la description et
      la fiche technique (`↺ revenir`, `TechSheetEdit.svelte`).

- [ ] **Import en masse : l'analyse n'a ni progression ni annulation.** Depuis que
      l'analyse compare les fichiers d'un mod qui ressemble à un doublon
      (SPEC §4.1), réimporter en une fois un dossier déjà entièrement présent la
      fait lire les deux copies de chaque mod : de l'ordre du double de la taille
      du dossier — **estimé, jamais mesuré** (300 Go : une vingtaine de minutes
      sur SSD, plus d'une heure sur disque dur), accepté tel quel par
      l'utilisateur (2026-10-21). Elle ne retient plus la base pendant ce temps
      (`importer::plan_bulk`, puis `BulkPlan::verify`), mais l'écran n'affiche
      rien et rien ne l'interrompt. À faire : une progression dans la pile de
      notifications et un bouton Arrêter, comme les lots qui touchent au disque
      (`bulk:progress`) ; et une mesure sur une vraie bibliothèque avant de
      décider si un palier de plus (la date de modification) vaut son
      imprécision. À l'**exécution** d'un import (pas de l'analyse), la
      comparaison d'un doublon présumé se fait sous le verrou de la base, le
      temps d'un seul mod.

- [ ] **Deux jeux de règles de tags ont divergé — à trancher.**
      `docs/default-tag-rules-enriched.json` **n'est pas ce que l'app charge** :
      elle sème `src-tauri/rules/default-tag-rules.json` dans le dossier de
      config au premier démarrage, et c'est celui-là qui est édité par l'écran
      Règles. Les deux se sont séparés — la copie de `docs/` porte un groupe de
      règles de plus sous `car` et sous `track`, et six jours d'avance
      (2026-08-29 contre 2026-08-23).
      **Pourquoi ça attend.** Reporter ces règles changerait le tagging de
      **toute** la bibliothèque, donc les catégories, donc les filtres et la
      composition de plateau qui s'appuient dessus. Ce n'est pas un ménage,
      c'est une décision sur le contenu — mise de côté avec l'utilisateur
      pendant la passe documentation.
      **Pour reprendre :** comparer les deux fichiers groupe par groupe,
      décider si l'enrichissement de `docs/` est voulu, et s'il l'est, le
      reporter dans `src-tauri/rules/` — puis faire disparaître l'un des deux,
      parce que deux fichiers qui décrivent la même ontologie finiront toujours
      par se séparer à nouveau. L'avertissement est écrit dans
      `docs/README.md` et au §14 de `SPEC.md` en attendant.

- [ ] **Focus rouge sur les tuiles de l'index — à trancher.** Les tuiles et le
      lien de section de l'index (`BrowseIndex.svelte`) dessinent leur focus en
      rouge, comme le voulait INDEX§9, alors que le focus est jaune partout
      ailleurs (`:focus-visible` de `global.css`, §7.2ter de `SPEC.md`). Relevé
      en reprenant les specs (2026-10-18) ; les deux specs disent ce que fait
      l'app, l'incohérence est dans l'app.
- [ ] **Points à vérifier en conditions réelles** (repris de `SPEC.md` §15,
      où ils vivaient sans qu'aucun chantier ne les porte).
      - **Détection de la stack météo** (Pure / Sol / CSP / rien) et la
        correspondance preset → backend.
      - **Table Kunos** (`kunos_content_dates.json`) : noms de dossiers et
        années à valider contre une installation réelle, ligne par ligne.
      - **Musique (§16)** : testée sur ses parties pures, jamais validée à
        l'oreille. Le premier scan d'un dossier (décodage complet pour le RMS)
        bloque le fil du moteur quelques secondes : à confirmer que ce silence
        à la première entrée en Big Picture ne gêne pas, avant d'investir dans
        un scan progressif. **Même réserve pour la musique contextuelle**
        (§16.4 à §16.8, 2026-11-08) : la résolution et le délai sont testés
        (`music/resolve.test.ts`, `engine.rs`), pas le rendu à l'oreille — à
        juger, le délai d'1 s en faisant défiler des fiches (2 s partout au départ, entendu comme du lag sur un clic du rail : ramené à 1 s et réservé aux fiches le 2026-11-10), la reprise
        après une fenêtre réduite en mode `Always`, et l'écoute ▶ qui fait
        taire l'ambiance. Les bandes-son Steam n'ont été essayées sur aucune
        vraie bibliothèque contenant `steamapps/music/`. Choix
        d'implémentation : pas de crate `steamlocate`, le registre et
        `libraryfolders.vdf` étaient déjà lus par `detect.rs`.
      - **Détection `AC_LIVE` (§16.2) et plein écran (§16.9)** : offsets repris
        d'une implémentation tierce, jamais essayés avec une vraie session. La
        musique GRID doit tenir pendant le chargement et se couper quand la
        voiture devient pilotable ; le plein écran doit couvrir l'écran entier.
- [ ] **Refactorings repérés, reportés (2026-09-25, revus le 2026-10-04, le
      2026-10-10, le 2026-10-20 et le 2026-12-30).**
      Classés par bénéfice sur risque ; aucun ne change le comportement,
      aucun ne touche un format persisté. Les actions de la fiche
      (`$lib/detail/actions.svelte.ts`) et la scène de l'aperçu 3D
      (`$lib/preview3d/scene.ts` et voisins) sont sorties le 2026-10-04.
      1. **`importer.rs` : la suite du découpage.** Première passe faite le
         2026-10-04 : `process_found` (618 lignes) est devenue
         `importer/filing.rs`, une étape par question, sous deux tests de
         caractérisation ajoutés d'abord. Deuxième passe le 2026-11-22 :
         `sweep_leftovers` (353 lignes) et `import_leftover` (225) — **le
         cœur de la règle d'or n°3** — sont sorties vers
         `importer/leftovers.rs` et découpées en une fonction par étape du
         tri, après cinq tests de caractérisation
         (`importer/leftover_tests.rs`). Restent `file_extracted` (145
         lignes), `import_one_folder` (139) et `file_tail` (100) ; `exec_one`
         est passée dans `importer/bulk.rs` le 2026-10-20. Même méthode :
         tests d'abord. Risque moyen.

         Les cinq défauts repérés en écrivant ces tests sont corrigés le même
         jour (SPEC §4.2, §7.3, §8.4) : 7-Zip exigé par tout import, restes
         d'un zip imbriqué rattachés à son mod, `apps/` mixte partagé entre
         l'app et les ajouts, zip qui ne contient qu'un zip ouvert, restes
         jetés journalisés.
      2. **Deux longues fonctions rendues visibles par le découpage de
         `submods`** : `submods/skins.rs::import_skin_pack` (116 lignes) et
         `submods/sounds.rs::import_sound` (93). Elles étaient déjà là, noyées
         dans un fichier de 3 000 lignes. Une petite session chacune, risque
         faible à moyen (l'import), couvertes par leurs tests (repéré le
         2026-10-10).
      3. **Assistant de création de championnat (revue du 2026-12-13)** : les
         étapes « week-end » et « plateau » de `CreateWizard.svelte` vers
         leurs composants, comme « saison » et « calendrier » (une session,
         risque moyen : `create()` lit leur état, aucun test de composant, à
         voir à l'écran).
      4. **`pacing.lua`, après son essai en jeu** : `leaderProgress`
         recalcule l'avance du leader sans la protection de `progress`
         contre le compteur de tours en avance ; les unifier peut changer le
         tour où les drapeaux jaunes tombent, donc pas un simple
         refactoring (repéré le 2026-12-30, pas prouvé).

      **Faits le 2026-10-10**, sans changement de comportement, un commit
      chacun : le curseur de régime mis en commun (`EngineRevControls`,
      `f653c39`) ; `inventory::rows_from_disk` découpée par source
      (`30da7d7`) ; `submods.rs` découpé en `submods/` — livrées, habillages
      de circuit, sons (`9b0925d`) ; les sons et les habillages de circuit
      sortis de `DetailPage` (`SheetSounds`, `SheetTrackSkins`, `275bde7`) ;
      `others::place` découpée en `Placement` après deux tests de
      caractérisation (`9ffd715`, `79d6e1c`) ; le démarrage sorti de `lib.rs`
      vers `startup.rs` (`f01ad6e`) — avec un seul déplacement d'étape, les
      appariements Wikipédia passés en tête des rattrapages.

      **Revue du 2026-10-10** : démarrage sans régression (cartes à l'écran
      en 999 ms, 1 064 ms le 2026-10-08, 385 cartes) ; `transfer/files.rs`
      découpé en un module par sujet (`0164f5c`).

      **Revue du 2026-10-20** (77 commits), ses quatre points faits le jour
      même, sans changement de comportement, un commit chacun : l'import en
      masse sorti d'`importer.rs` vers `importer/bulk.rs` (6 073 → 5 444
      lignes, `20d35e3`) ; une seule file d'écritures pour les onglets de
      Classement, recopiée cinq fois (`workshop/writeQueue.ts`, `d2bb7fb`) ;
      le repli des accents (six copies) et la distance d'édition (deux) mis
      en commun dans `src/lib/text.ts` (`a143298`) ; l'assemblage des sources
      de la vignette Online descendu de la façade dans `online/picture.rs`
      (`b3319e6`). **Démarrage non mesuré** : la revue a tourné dans une
      session distante sous Linux, sans le jeu ni la bibliothèque —
      `npm run bench:startup` reste à lancer sur la machine de référence.

      **Revue du 2026-12-29** (102 commits), ses quatre points faits le jour
      même, sans changement de comportement, un commit chacun : le tour de
      formation et la voiture de sécurité sortis du script de l'arbitre vers
      `pacing.lua` (2 243 → 1 693 lignes) ; l'inversion du haut de grille
      écrite une fois (`grid::top_reversed`) ; les tests de `discipline.rs`
      dans leur fichier ; la mise en page de la scène de la fiche dans
      `sceneLayout.ts` (`fitScene`). **Le piège du premier** : LuaJIT ne
      charge pas un fichier de plus de 200 variables locales au premier
      niveau, et il n'en restait que 15 ; il en reste 66, et le banc Lua
      échoue sous 20. **Reste** : un essai en jeu avec tour de formation et
      voiture de sécurité, le banc ne prouvant pas que CSP charge le nouveau
      module. Démarrage sans régression (cartes à l'écran en 989 ms, 962 ms
      le 2026-12-19, 579 cartes).

      **Revue du 2026-12-30, seconde passe** (championnats), sans changement
      de comportement, un commit chacun : `championship/mod.rs` coupé en
      saisons, écran de la saison (`season_view.rs`) et écran de retour
      (`returning.rs`) ; `launch_issues` découpée ; les tests des disciplines
      et ceux de l'assistant (`wizard.test.ts`) rangés par sujet ; les relais
      (`relays.lua`), la dotation de carburant (`fuel.lua`) et les arrêts
      obligatoires (`stops.lua`) sortis de `pitbox_referee.lua` (1 868 → 1 394
      lignes). **Reste** : un essai en jeu d'une course à équipage, avec arrêt
      obligatoire et dotation, le banc ne prouvant pas que CSP charge les
      nouveaux modules. **Démarrage non mesuré** : Pit Box était ouvert.

## Sanctions d'époque (DISC§6.6)

Fait le 2026-12-19 : les périodes du Grand Prix dans `grand-prix.json`
(`sanctions`), le Tourisme, l'app en jeu (faux départ,
voie des stands, amendes, drapeau noir, drapeaux jaunes, « Penalties:
period / modern »), le carton puis le résultat corrigé après l'arrivée.
Repris le 2026-12-19 au soir après relecture : drapeau noir et drapeaux
jaunes dans toutes les disciplines, « sourcé » case par case (astérisque),
faux départ du Grand Prix 2002– selon l'avance, place gagnée sans les
voitures au stand ou arrêtées. Vu sur le banc seulement. Le tour de
qualification perdu à quatre roues dehors avant 2016 a été essayé puis
abandonné le même jour : en qualification, le jeu juge seul.

- [ ] **« Gain net » en course avant 2016** : fait par les places (DISC§6.6),
  vu sur le banc seulement, sans les voitures dépassées qui entraient au
  stand ou étaient arrêtées. Reste, si l'essai en jeu le montre injuste, la
  détection par le temps (le gain chronométré sur le secteur coupé).
- [ ] **Valeurs encore marquées d'un astérisque** : le temps d'une pénalité
  tombée trop tard et le délai avant le drapeau noir, là où aucun règlement
  n'a été lu (colonnes de `docs/rules/sanctions-par-saison.md`). Pour le Grand
  Prix, il manque les règlements d'avant 2008, l'édition de décembre 2008 et
  celle de 2013. Le seuil du faux départ
  selon l'avance (5 m, `jump_heavy_m`) est celui de Pit Box.
- [ ] **Règlements du Tourisme** : appliqués saison par saison depuis les
  courses réelles (`touring.json`, `sanctions`). Restent inconnus (marqués
  d'un astérisque dans `docs/rules/sanctions-par-saison.md`) : la
  voiture de sécurité du BTCC avant 1998 (recherche sans résultat le
  2026-12-19, donc les drapeaux jaunes), la vitesse dans la voie du BTCC
  avant 1998 (le stop-go de 1998 repris), la vitesse dans la voie et les limites de piste
  de la série allemande, son faux départ en 1992–1993, le nombre de sorties
  tolérées en 1998, et l'arrêt incomplet du BTCC 1998 (10 s, à confirmer).
- [ ] **Séries américaines, vocabulaire et voie des stands** (fait le
  2026-12-19, vu sur le banc seulement : `scripts/referee-bench-us.lua`).
  Restent : le ralentissement insuffisant sous jaune d'IndyCar (« warning and a lap
  removed ») n'est pas jugé ; la limite de vitesse par circuit vient du jeu,
  pas des données.
- [ ] **Séries de la FIA sans sanctions sourcées** : prototypes, sport-prototypes,
  formules de promotion et GT européen prennent la période du Grand Prix de leur
  première année (`grand_prix_default`, `discipline.rs`), tout en astérisque ;
  une saison qui enjambe un changement du Grand Prix (formules 2005–2016,
  Groupe C 1991) devrait avoir sa recherche.
- [ ] **GT 1997–1998 et séries américaines** : périodes avec
  la valeur du Grand Prix et un astérisque. Le règlement sportif 1998 archivé
  de la FIA GT n'a pas pu être lu (page d'archive refusée) : à reprendre
  sur son texte. Les autres disciplines FIA (prototypes, formules de
  promotion) sanctionnent encore comme aujourd'hui.
- [ ] **Chicane coupée** : une coupe comptée par le jeu seulement après le
  retour sur la piste serait punie deux fois (stop-go et limites de piste) ;
  à observer en jeu.
- [ ] **Exception de Monaco 1994** : comptée par la position de la manche
  dans le calendrier du championnat ; un championnat 1994 à calendrier
  libre a la limite dès sa quatrième manche, où qu'elle soit.
- [ ] **Essais en jeu** : J6 du plan QA (`docs/qa/plan-de-test-qa.md`),
  dont le signe « € » dans la police de Race control et la voiture du joueur
  retenue au stand après le drapeau noir (`setCarNoInput`).
