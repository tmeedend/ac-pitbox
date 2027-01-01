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
- **les boutons d'essai**, chacun un ou plusieurs appels de CSP et rien
  d'autre, sur la voiture choisie par « Car: < 1 > » (une IA), rangés en
  groupes repliés : « Pits », « Fuel », « Safety car », « 2026 », « Name »,
  « No input ». « Tyres in box » et « Cancel on exit » s'arment : ils
  agissent une seule fois, au stand et à la sortie de la voie ;
- **« Dump cars »** et les trois dernières lignes de **la trace** (plus bas) ;
- **les derniers messages** de l'app, avec leur moment : une bannière ratée,
  ou recouverte par la suivante, se relit là ;
- **les derniers événements du journal** : ce que l'app a noté, de quelle
  voiture, à quel tour.

### La trace

On conduit : la trace note à la place du pilote. Elle s'écrit dans le journal
de CSP, `Documents\Assetto Corsa\logs\custom_shaders_patch.log`, en lignes
qui contiennent `pitbox_probe`. **Le jeu réécrit ce fichier à chaque
lancement** : le copier avant de relancer. Chaque ligne donne le temps de la
séance en secondes, les tours bouclés par la voiture et son numéro, puis :

- à chaque appui, l'appel tel qu'il est fait, ses arguments et sa réponse
  (« not in this CSP » quand cette version ne l'a pas) ;
- pour toute IA déjà visée par un bouton, chaque changement : appelée au
  stand, dans la voie, à son stand, gomme, essence (par demi-litre), pneus
  remis à neuf, rapport au stand, arrêt et départ ;
- « Dump cars » : la version de CSP, le circuit, l'accès à la physique, puis
  chaque voiture (gommes, essence, tours restants, DRS, programmes du MGU-K).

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
      à sa taille (400 × 740), sans ligne coupée ;
- [ ] **une capture d'écran d'une bannière « Pit Box »** : l'aperçu s'y calera,
      comme il s'est calé sur celle de la fenêtre.

### E0bis — Les fenêtres de Pit Box (Super Touring 1998, une manche)

Les fenêtres du DISC§6.5, à voir pour la première fois dans le jeu :

- [ ] en qualification, « Pit Box - Qualifying » et « Pit Box - Championship »
      s'ouvrent seules, sans rien ouvrir à la main ; en course, « Pit
      board » et « Pit stop » à leur place, « Championship » sur la grille
      puis à la demande, la qualification refermée ;
- [ ] **une capture d'écran de chaque fenêtre** : la taille du texte
      (l'unité de `ui.dwriteDrawText` est à confirmer), les polices, le fond
      sur la piste ;
- [ ] une sortie de piste : le message dans l'alerte, **jamais de
      bannière de CSP** ; « Race control » s'ouvre par Ctrl+Maj+R ;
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

### E9 — Les stands de l'IA (15 min)

Monza de Kunos **non modifié**, voitures Kunos à au moins deux gommes sèches,
5 IA, 10 tours, un règlement sans ravitaillement interdit.

- [ ] `Dump cars` sur la grille : `physics.allowed()` répond oui sur un
      circuit d'origine ;
- [ ] `Tyres now` en piste sur la voiture 1 : la gomme change-t-elle
      aussitôt, ou au prochain arrêt ?
- [ ] `Call` puis `Tyres in box` sur la voiture 2 : change-t-elle de gomme ?
      les quatre `tyreVirtualKM` repartent-ils de zéro ?
- [ ] `Call` seul sur la voiture 3 : que fait le jeu de lui-même (gommes,
      essence) ? revient-elle au tour suivant ?
- [ ] `Call` et `Cancel on exit` sur la voiture 4 : ne revient-elle plus ?
- [ ] `+20 L, 1 lap` sur la voiture 5 : rentre-t-elle d'elle-même ?
      prend-elle 20 L, ou jusqu'au niveau demandé ? Puis `+20 L, default` : ne
      rentre-t-elle plus ?
- [ ] `Rename` : le nom change-t-il dans le classement et au-dessus de la
      voiture ?

### E10 — La sortie de la voiture de sécurité (10 min)

Même course (Monza d'origine), groupe « Safety car » de la fenêtre de test, sur
une IA. **Le joueur est la voiture 0** : regarder l'IA nommée dans la fenêtre,
pas la sienne. Demandée une seule fois, l'attente n'a retenu personne (essai J) :
les appels sont maintenant refaits à chaque image. **Une IA par façon** :

- [ ] voiture 1, `Hold: wait` : reste-t-elle à son stand un tour entier ?
- [ ] voiture 2, `Hold: wait + brake` : la même question ;
- [ ] voiture 3, `Hold: no throttle` : la même question ;
- [ ] `Release` sur chacune de celles qui sont restées : sort-elle seule par la
      voie des stands ? en combien de secondes ?
- [ ] sinon `Gear 1` : part-elle ?
- [ ] `80 km/h` une fois en piste : les IA qui arrivent derrière la
      suivent-elles ou la doublent-elles ?
- [ ] `Call` : rentre-t-elle à son stand ?
- [ ] voiture 4, `Put ahead`, la route libre devant soi : apparaît-elle 500 m
      devant, dans le bon sens, déjà à 80 km/h ? repart-elle sans secousse ? la
      voit-on apparaître ?

### E11 — Grand Prix 2026 (20 min)

Le règlement `builtin-gp-2026`, **une seule voiture pour tous** (une monoplace
hybride de 2026, à l'essai Formula Hybrid X 2026), 7 IA, 10 tours, aucun arrêt
demandé à la main.

- [x] sur la grille d'une longue course : « No refuelling: … » se lit (essai
      N) ; jamais avant, le jeu ne montrant aucune app dans son menu.
- [x] `Dump cars` juste après le départ : l'essence de chaque IA vaut-elle
      tours × consommation × taux, plus 10 % (141 L pour la V12-R, 35 tours au
      Red Bull Ring à ×2) ? Oui, 141,37 L (essai N).
- [x] laisser courir au-delà du tour 10 : aucune IA ne rentre d'elle-même pour
      de l'essence, aucune ne tombe en panne (essai N, douze tours) ;
- [x] sans toucher à un bouton, chaque IA rentre-t-elle une fois, entre le 4e
      et le 8e tour, et repart-elle avec une autre gomme ? pas toutes au même
      tour ? `Dump cars` avant et après : gomme changée, essence inchangée ; Oui (essai O), sauf l'essence
      quand une pénalité suit aussitôt l'arrêt ;
- [ ] usure ×5 : une IA en gomme tendre rentre-t-elle avant d'avoir les pneus
      détruits ? `Dump cars` : que valent `km`, `wear` et `grip` ?
- [x] le joueur seul en piste : son aileron s'ouvre-t-il à chaque tour, sans
      voiture devant ? dès le premier tour ? les IA ouvrent-elles le leur ? Oui
      pour tous (essai O).
- [ ] `Delivery +1` : quel programme correspond au mode dépassement ? l'IA y
      reste-t-elle, ou la voiture le refuse-t-elle ?
- [ ] « Call the safety car » : retardés, relance, **toutes** les IA reprennent
      leur rythme (doute de `csp-en-jeu.md`) ;
- [ ] au retour : une seule gomme courue disqualifie le joueur, deux non.

### E12 — Les pneus pluie (10 min)

Une voiture **qui n'a pas de pneu pluie à elle** : la Ferrari F2004 de Kunos,
5 IA, n'importe quel circuit, 8 tours. Le règlement importe peu.

- [ ] une course sous une **forte pluie** dès le départ : `Dump cars` sur la
      grille. La liste `tyres=[…]` compte-t-elle un pneu « Rain » (`WET`) en
      plus des trois gommes sèches ? lequel est monté sur les IA, et sur le
      joueur ?
- [ ] une course qui **commence sèche et finit sous la pluie** : les IA
      rentrent-elles d'elles-mêmes changer de pneus ?

### Dans tous les essais : les messages

- [ ] deux messages au même instant (« Green flag » et « Jump start » au
      départ lancé) : le second remplace-t-il le premier, ou s'enchaînent-ils ?
      L'aperçu montre les deux comportements.

## Relevé des passages

Une ligne par passage : la date, le commit, et pour chaque essai ✅, ❌ ou ➖
(pas fait), avec ce qui a cloché.

| Date | Commit | E0 | E1 | E2 | E3 | E4 | E5–E8 | E9 | E10 | E11 | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2026-12-30 | `a056c4d3` | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ✅ | ❌ | ➖ | Monza, essai J. E9 : tout a répondu, sauf `+20 L, 1 lap` (l'IA ne rentre pas) ; `+20 L, default` pas fait, le nom affiché pas noté. E10 : `Hold` ne retient pas l'IA, le reste ne peut pas être jugé |
| 2026-12-30 | `cb2e169f` | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ✅ | ✅ | ➖ | Monza, essai K. Les trois façons retiennent l'IA, `Release` la fait sortir seule en 8 s, `Put ahead` et `Rename` marchent. Pas fait : `80 km/h` (les autres suivent-elles ?), `Call` depuis la piste, une attente de plus de deux minutes |
| 2026-12-31 | `cb2e169f` | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ✅ | ➖ | Monza sous la bruine, essai L. `Hold: wait` tient 205 s, `Release` la fait repartir. `80 km/h` et `Call` pas faits : trois IA sur cinq sont sorties de la piste au premier tour et ont fini au stand. **À refaire sur piste sèche** |
| 2026-12-31 | `cb2e169f` | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ⚠️ | Red Bull Ring, essai M, course A : 35 tours, essence ×2. Tout le monde part trop court. Reste à voir ce que font les IA quand l'essence manque, et toute la course B, avec la Formula Hybrid X 2026 (la V12-R n'a pas de programme de MGU-K) |
| 2026-12-31 | `bcbd60e1` | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ⚠️ | Red Bull Ring, essai N, course A rejouée : les IA partent avec 141 L et ne rentrent pas pour de l'essence en douze tours. Voiture de sécurité virtuelle pour une IA arrêtée sur la piste, IA ralenties puis relâchées au vert. Deux IA et le joueur renvoyés à leur stand par le jeu. Reste la course B |
| 2026-12-31 | `d536c7b1` | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ⚠️ | Red Bull Ring, essai O, course B, 11 tours, essence ×7, usure ×5. Les trois IA restantes changent de gomme aux tours 6, 8 et 9 ; pneus trop usés avant. Excès de vitesse au stand pour toutes, puis plein interdit gardé. Deux IA perdues au premier virage |
| 2027-01-01 | `26ac54fa` | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ✅ | ➖ | Red Bull Ring, sec, essai P : la fin de E10. Les autres IA doublent la voiture à 80 km/h ; `Call` la fait rentrer à son stand. E10 est fini |
