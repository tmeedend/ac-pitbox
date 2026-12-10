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
| `apercu/index.html` | généré, non versionné : l'affichage en jeu de chaque profil, rejoué sur une course simulée |

## Pourquoi une poignée d'essais suffit

Une discipline n'est qu'un jeu de paramètres : l'app reçoit le même travail
(`job.json`) pour toutes les saisons d'un même profil. Les 181 règlements et
épreuves livrés n'en font que 45, et **8 essais voient chaque règle et ses
variantes** (`matrice.md`, premier tableau). Ce qui n'est pas en jeu — points,
grilles, week-ends, jugement au retour — est couvert par les tests Rust.

## Générer la matrice et l'aperçu

```powershell
$env:LUAJIT = "C:\chemin\vers\luajit.exe"; npm run referee:race
```

L'aperçu s'ouvre dans le navigateur intégré de Claude par la configuration
« aperçu des essais de championnat » de `.claude/launch.json` (un serveur local,
le fichier seul n'y étant pas affiché), ou dans tout navigateur.

Sans LuaJIT, seule la matrice est écrite. **À relancer après tout changement
d'un règlement livré ou de l'app** : la matrice versionnée montre alors dans le
diff ce qui change pour l'app en jeu.

**L'aperçu** rejoue, pour chaque profil, une course de 8 voitures hors du jeu :
la bannière « Pit Box » pendant ses 6 s, les fenêtres de l'app avec ce que son
script y dessine vraiment, avec ou sans le mode test, à leur taille sur un écran
1920 × 1080, l'état de la course (formation, voiture de sécurité), et
la chronologie complète (messages, journal, appels au jeu). Le joueur y suit un
script qui déclenche chaque règle une fois (départ anticipé, quatre sorties,
un contact, un arrêt trop rapide dans la voie des stands), et une IA s'arrête
en piste après la mi-course. **Il montre ce que l'app décide et quand, pas ce
que le jeu en fait** : les voitures sont un jouet (vitesses constantes, IA
obéissantes). **L'apparence des fenêtres** est calée sur une capture du jeu ;
**celle de la bannière** reste approchée, faute de capture.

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

Le DISC§13.2, la qualification d'abord courue pour avoir un ordre, **le
volant en main** (l'autopilote de CSP invalide le tour du joueur) :

- [x] au début de la séance, **toutes les voitures restent au stand**, le
      joueur compris (2026-12-10) ;
- [ ] « Race control » s'ouvre et dit d'attendre au stand, et combien de
      voitures passent avant le joueur ;
- [ ] **les IA sortent de leur stand** toutes les dix secondes, font un tour
      de lancement puis leur tour lancé, sans se toucher (fantômes) ; chaque
      temps tombe dans « Race control » avec sa place. Au premier essai,
      téléportées au point de hotlap, elles n'en étaient jamais reparties ;
- [ ] **le tour d'une IA compte** : la fenêtre du mode test, sur le joueur,
      dit si le sien est valide ; si aucune IA n'a de temps au classement du
      jeu, c'est que couper les collisions invalide chaque tour, pas
      seulement le premier ;
- [ ] « Pit Box - Qualifying » dit « ONE FLYING LAP », puis le nombre de
      voitures avant le joueur ; **le joueur part seul**, une fois les
      voitures d'avant rentrées, et personne ne part pendant son tour ;
- [x] après son tour, le joueur est **ramené au stand et y reste**
      (2026-12-10) ;
- [ ] on lui dit de rester jusqu'au dernier passage, puis qu'il peut partir ;
      la fenêtre de qualification le dit aussi, en bas ;
- [ ] au retour dans Pit Box, la grille du sprint suit les temps de la
      séance.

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
