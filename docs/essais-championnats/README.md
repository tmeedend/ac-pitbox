# Essais en jeu des règlements de championnat

L'app Pit Box en jeu (`resources/csp/pitbox_referee/`, DISC§6) arbitre la
course : elle tient les IA en file, les appelle au stand, donne des
drive-through, coupe le DRS. Son banc (`npm run test:lua`) prouve ses
décisions, **pas ce que le jeu en fait** : chacun des appels CSP qu'elle
emploie reste à voir en jeu. Ce dossier sert à le faire en peu d'essais.

| Fichier | Quoi |
| --- | --- |
| `README.md` | ce plan : les essais, leur ordre, ce que chacun doit montrer, le relevé des passages |
| `matrice.md` | généré, versionné : les règlements livrés regroupés en profils, et le plus petit jeu d'essais qui voit toutes les règles |
| `apercu/profiles/` | généré, non versionné : le travail de chaque profil, que lisent la course de contrôle et le banc en direct, et `rulesets.json`, chaque règlement avec son profil et son vrai calendrier |
| `apercu/bench-state.lua`, `apercu/bench-prefs.json` | non versionnés : ce que le banc en direct garde d'un lancement à l'autre |

## Pourquoi une poignée d'essais suffit

Une discipline n'est qu'un jeu de paramètres : l'app reçoit le même travail
(`job.json`) pour toutes les saisons d'un même profil. Les 181 règlements et
épreuves livrés n'en font que 45, et **8 essais voient chaque règle et ses
variantes** (`matrice.md`, premier tableau). Ce qui n'est pas en jeu — points,
grilles, week-ends, jugement au retour — est couvert par les tests Rust.

## Générer la matrice, courir chaque profil

```powershell
npm run referee:race
```

Écrit la matrice, puis court une course simulée par profil avec LuaJIT (celui
de la variable `LUAJIT`, sinon du PATH ; sans lui, seule la matrice est
écrite) : le joueur y suit un script qui déclenche chaque règle une fois
(départ anticipé, quatre sorties, un contact, un arrêt trop rapide dans la voie
des stands), une IA s'arrête en piste après la mi-course, et le script de l'app
doit finir chaque course sans erreur. **À relancer après tout changement d'un
règlement livré ou de l'app** : la matrice versionnée montre alors dans le diff
ce qui change pour l'app en jeu.

## Le banc en direct

```powershell
npm run referee:live
```

puis http://localhost:4173 (dans Claude : la configuration « banc de l'arbitre
en direct » de `.claude/launch.json`). **Le script même de l'app** tourne dans
LuaJIT, le Lua de CSP, contre un simulacre du jeu (`scripts/referee-game.lua`) :
rien n'est réécrit, rien n'est enregistré, la course avance pendant qu'on la
regarde. Le banc n'est pas livré avec Pit Box.

- **On pilote la voiture 0** au clavier (flèches, ou ZQSD sur un clavier
  AZERTY, `L` pour le limiteur, Ctrl+H pour passer le relais) ou à la
  manette Xbox (RT, LT, stick gauche, Y), après un clic sur l'écran ; ou on la
  confie au joueur scripté, qui passe le relais à chaque arrêt. Les
  stands se prennent en serrant du côté des garages au panneau « PIT », la
  sortie de piste se fait en quittant le bitume, un contact en touchant la
  voiture devant. Le limiteur tient la limite de la voie que donne le jeu.
- **On choisit la discipline, puis la saison** : la course est celle de son
  profil, sur une manche de **son vrai calendrier** quand le circuit est
  installé (les saisons qui en ont un), sinon sur n'importe quel circuit
  installé qui a une ligne d'IA, ou sur l'anneau du jouet. Le dossier d'AC est
  celui de la variable `AC_DIR`, sinon celui des réglages de Pit Box ; le banc
  ne lit que la ligne d'IA et celle des stands, et n'écrit rien dans le jeu.
- **On choisit la session**, parmi celles du week-end de la saison (le vrai
  quand il est sourcé, sinon celui que le règlement conseille), avec sa durée
  comme dans CM : des minutes, des tours pour une course. L'app voit ce que le
  jeu lui montrerait : le type de la session, son rang dans le week-end, les
  sessions du travail. Hors course, chacun part de son stand, les IA l'une
  après l'autre pour un tour de lancement et trois tours chronométrés, et le
  classement suit le meilleur tour ; un tour hors piste ne compte pas.
  « Next session » passe à la suivante **dans le même jeu**, comme en jeu :
  l'app garde ce qu'elle sait (le meilleur temps d'une première
  qualification) ; « Restart » ou une session choisie dans la liste repart
  d'une app neuve.
- **On provoque ce qu'on veut voir**, le joueur pilotant ou non : « Box next
  lap » envoie la voiture 0 au stand au prochain passage (cases : au
  limiteur ou non, arrêt au stand ou simple traversée) ; « Wheels off »,
  « Wheels off until +5 s », « Gain a place off track » (hors piste, et de
  retour devant la voiture qui précédait), « Pit lane too fast » et « Jump start » (qui
  relance la session) déclenchent la faute au prochain moment possible. Une
  pastille dit ce qui est en attente.
- **Les fenêtres de l'app** montrent ce que son script dessine à l'instant, à
  leur taille sur un écran 1920 × 1080 : leurs boutons, cases et curseurs
  fonctionnent (« Call the safety car », « Autopilot », les échelles des
  réglages…). La barre rouge au bord droit est
  celle du jeu, avec les seules apps de Pit Box ; une fenêtre se déplace par sa
  barre de titre (celles de Pit Box, qui n'en ont pas, par n'importe quel
  point), celles du manifeste se replient et se ferment par leurs boutons.
- **La route** est celle du circuit, vue de derrière la voiture, en aplats :
  les virages, le relief, des arbres et des tribunes semés au hasard (toujours
  les mêmes pour un circuit). **La voie des stands** se voit comme telle : la
  zone hachurée de l'entrée, les lignes et panneaux du limiteur, le muret, les
  garages aux couleurs des équipes. Une carte vue de haut montre tout le
  circuit, la voie des stands en jaune et chaque voiture. Un départ arrêté a
  ses cinq feux rouges, allumés un par seconde, éteints au départ.
- **Il se souvient**, comme le jeu : les fenêtres de l'app gardent leur place
  et leur état d'un lancement à l'autre (une fenêtre du manifeste fermée,
  « Pit Box Referee » ou sa fenêtre de test, le reste) ; celles qui dépendent
  du règlement s'ouvrent selon lui, comme en jeu. La page garde la discipline,
  la saison, le circuit et la lecture.
- La lecture va de ×1 à ×60, avec pause et pas d'un dixième ; on change de
  saison ou de circuit, ou on recommence, à tout moment, et une page
  rechargée reprend la course où elle en est. **Une seule page à la fois** :
  la dernière ouverte prend la course, les autres s'arrêtent et le disent
  (deux pages la faisaient avancer chacune à son rythme, par à-coups).

**Il montre ce que l'app décide et quand, pas ce que le jeu en fait** : les
voitures sont un jouet (vitesses franches, IA obéissantes, qui suivent le
circuit sans le piloter, un tour en une minute et demie quel que soit le
circuit ; la grille d'une course ne vient pas de sa qualification).
**L'apparence des fenêtres** est calée sur une capture du jeu ; **celle de la
bannière** reste approchée, faute de capture.

## Le mode test

Une **version de développement** de Pit Box (`npm run tauri dev`) lance l'app
en jeu en mode test ; une version livrée, jamais. Une seconde fenêtre de l'app
(« Pit Box Referee - test », dans la barre d'apps de CSP, à ouvrir soi-même)
montre alors, la fenêtre principale restant la même :

- **« Autopilot »** : la voiture du joueur confiée au pilote automatique, et
  rendue au second clic : un essai se mène sans volant, à la manette ou les
  mains libres ;
- **les derniers messages** de l'app, avec leur moment : une bannière ratée,
  ou recouverte par la suivante, se relit là ;
- **les derniers événements du journal** : ce que l'app a noté, de quelle
  voiture, à quel tour.

## Les essais

Course **courte** (5 à 8 tours), **5 IA**, contenu Kunos, circuit court avec
une voie des stands — Monza quand le DRS est en jeu. Un règlement livré par
essai, choisi dans « Utiliser pour ce championnat ». L'ordre est celui du
risque : ce que beaucoup de disciplines emploient et que le jeu n'a jamais
exécuté d'abord.

### E0 — L'app tourne (5 min, n'importe quel règlement)

- [ ] la fenêtre dit `watching` et `Physics: allowed` ;
- [ ] après la fermeture du jeu, le bloc *Incidents* du résultat montre un
      contact provoqué exprès ;
- [ ] la version de CSP, à noter : elle fixera la version minimale (DISC§7.4) ;
- [ ] la fenêtre « Pit Box Referee - test » s'ouvre à côté de la principale,
      à sa taille (400 × 520), sans ligne coupée ;
- [ ] **une capture d'écran d'une bannière « Pit Box »** : l'aperçu s'y calera,
      comme il s'est calé sur celle de la fenêtre.

### E0bis — Les fenêtres de Pit Box (Super Touring 1998, une manche)

Les fenêtres du DISC§6.5, à voir pour la première fois dans le jeu :

- [ ] en qualification, « Pit Box - Qualifying » et « Pit Box - Championship »
      s'ouvrent seules, sans rien ouvrir à la main ; en course, « Race
      control », « Championship », « Pit board » et « Pit stop » à leur
      place, la qualification refermée ;
- [ ] **une capture d'écran de chaque fenêtre** : la taille du texte
      (l'unité de `ui.dwriteDrawText` est à confirmer), les polices, le fond
      sur la piste ;
- [ ] une sortie de piste : le message dans « Race control », **pas de
      bannière de CSP** ; la fenêtre fermée à la main, la bannière revient ;
- [ ] le panneau au passage de la ligne, dix secondes, puis plus rien ;
      « BOX » dans la fenêtre d'arrêt (15–70 %) ;
- [ ] la fenêtre « Pit Box - Settings » (à ouvrir à la main) : l'échelle
      commune et celle d'une fenêtre agrandissent sans étirer ; « Load the
      default layout » remet tout en place.

### E0ter — La qualification sur un tour (Super Touring 1998, une manche)

Le DISC§13.2, **le volant en main** (l'autopilote de CSP invalide le tour),
contact et démarreur attribués pour une voiture qui les demande
(`csp-en-jeu.md`) :

- [ ] au début de la séance, **les IA restent au stand**, toute la séance ;
      « Race control » dit un tour de lancement puis un seul tour lancé ;
- [ ] le joueur sort quand il veut ; « Pit Box - Qualifying » dit « ONE
      FLYING LAP », puis « Flying lap » au passage de la ligne ;
- [ ] son tour fini, « Race control » donne **son temps** (ou « invalide »)
      et dit qu'il peut partir ; la fenêtre du mode test montre le fait
      `one_lap` au journal ;
- [ ] au retour dans Pit Box, la séance est **classée avec son temps et
      ceux des IA**, marquée simulée, et la grille du sprint la suit.

### E1 — GT endurance : départ lancé, arrêt, relais, voiture de sécurité

Le plus riche : à lui seul, il voit la moitié des règles.

- [ ] **départ lancé** : les IA en deux files à 90 km/h, relâchées ensemble
      quand le premier repasse la ligne ; le feu vert ne tombe pas dès le
      premier passage (le compteur de tours du premier reste à 0 juste après
      le départ arrêté du jeu) ;
- [ ] **faux départ** : doubler la voiture suivie avant la ligne — message
      « Jump start » ;
- [ ] **arrêt obligatoire** : à l'ouverture de la fenêtre, les IA rentrent au
      stand et y restent le temps voulu ; changent-elles de pneus ?
- [ ] **relais** : à l'arrêt, Ctrl+H confie la voiture au coéquipier
      (pilote automatique, nom changé), Ctrl+H à un arrêt suivant la rend ;
- [ ] **voiture de sécurité** : s'arrêter 10 s en piste (ou « Call the safety
      car ») ; la file se forme-t-elle en trois tours ? une IA arrêtée est-elle
      dégagée par le jeu avant 10 s ?
- [ ] **vitesse dans la voie des stands** : y entrer sans limiteur — le
      drive-through est-il donné par le jeu, alors que ses pénalités sont
      coupées ?

### E2 — Grand Prix 2012 à 2019 : DRS, ravitaillement, gommes

- [ ] **DRS** : refusé à plus d'une seconde, il reste fermé jusqu'à la fin de
      la zone (`allowCarDRS`, déprécié, ou `setCarDRS`) ;
- [ ] **ravitaillement interdit** : l'essence ajoutée au stand est retirée à
      la sortie ;
- [ ] **deux gommes sèches** : une course sans changer de gomme est
      sanctionnée au retour ;
- [ ] **retardés** sous voiture de sécurité : ils font le tour pour rejoindre
      la fin de la file.

### E3 — Stock-car 2017 à 2026 : étapes et stands fermés

- [ ] une neutralisation à chaque fin d'étape (30 % et 60 %) ;
- [ ] entrer au stand sous neutralisation, stands fermés : averti, puis
      drive-through ;
- [ ] seul le premier retardé reprend son tour.

### E4 — Groupe C, épreuve de 24 h : allocation de carburant

- [ ] l'essence au départ ramenée à l'allocation ;
- [ ] une IA ne prend pas plus que son reste (`overrideAIRequestedFuel` :
      une quantité ou un niveau ?).

### E5 à E8 — Les variantes

- [ ] **F2 2005** : fenêtre d'arrêt en part de la distance ; les pneus changés
      se comptent-ils roue par roue (`tyreVirtualKM` remis à zéro) ?
- [ ] **Groupe C 1982** : le nombre de ravitaillements compté ;
- [ ] **Grand Prix 2005** : un changement de pneus au stand sanctionné au retour ;
- [ ] **GT sprint** : l'arrêt mesuré de l'entrée à la sortie de la voie.

### Dans tous les essais : les messages

- [ ] deux messages au même instant (« Green flag » et « Jump start » au
      départ lancé) : le second remplace-t-il le premier, ou s'enchaînent-ils ?
      L'aperçu montre les deux comportements.

## Relevé des passages

Une ligne par passage : la date, le commit, et pour chaque essai ✅, ❌ ou ➖
(pas fait), avec ce qui a cloché.

| Date | Commit | E0 | E1 | E2 | E3 | E4 | E5–E8 | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
