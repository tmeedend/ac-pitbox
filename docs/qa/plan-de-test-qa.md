# Plan de test QA — fenêtres Pit Box en jeu (v2)

## Avant de commencer

Ce plan vérifie que chaque fenêtre de Pit Box s’ouvre au bon moment, dit la bonne chose et se lit en roulant. Il se joue en deux temps : d’abord sur le banc d’essai, puis dans le vrai jeu.

Pit Box est un gestionnaire de mods pour Assetto Corsa. Pendant une manche de championnat, une app Pit Box tourne dans le jeu : elle fait respecter le règlement de la saison et l’affiche au pilote dans ses propres fenêtres.

|  | Banc d’essai | Vrai jeu |
| --- | --- | --- |
| Où | http://localhost:4173, lancé avec `npm run referee:live` | Assetto Corsa avec CSP, par Content Manager |
| Ce qu’on vérifie | La logique : quand une fenêtre s’ouvre, ce qu’elle dit, l’ordre des messages | Le rendu : affichage par-dessus l’image, masquage, place des fenêtres, vraies données |
| Durée | Environ 70 minutes pour les neuf scénarios | Environ 105 minutes pour les neuf scénarios |
| Matériel | Clavier ou manette Xbox | Volant ou manette |

**Une seule page de banc à la fois** : la dernière page ouverte prend la course, les autres s’arrêtent. Ne garder qu’un onglet.

**Ce qui est nouveau depuis la version 1**

- Immersion « Period TV » en Grand Prix : duel, ordre de course, résultat final dans le style de l’époque, bandeau de régie pour les alertes urgentes.
- Fenêtres Pit Box masquées pendant un moment TV, puis revenues à leur place.
- Fenêtre Result en cockpit après le drapeau.
- Boutons du banc pour provoquer une faute, un arrêt ou un duel sans piloter.
- Points au barème réel de la saison, et aucun point pour un pilote disqualifié.
- Scénarios dans le vrai jeu.
- Race control fermée par défaut : chaque message passe dans l’alerte. Championship à la demande, limitée à trois pilotes.
- Bandeau de course permanent, et TV moderne pour les saisons depuis 2004.

## Préparation

Avant chaque scénario : ouvrir « Pit Box - Settings » par la barre rouge et mettre toutes les échelles à 100 %, puis cliquer **Load the default layout**. Les fenêtres reviennent à leur place d’origine ; ce bouton ne touche pas aux échelles.

### Les commandes du banc

Cliquer une fois sur l’image de la route avant de piloter.

| Action | Clavier | Manette Xbox |
| --- | --- | --- |
| Accélérer | Flèche haut (ou Z en AZERTY) | RT |
| Freiner | Flèche bas (ou S) | LT |
| Tourner | Flèches gauche/droite (ou Q/D) | Stick gauche |
| Limiteur de la voie des stands | L | Y |
| Passer le volant (endurance) | Ctrl+H | — |

En haut de la page :

- **Discipline**, **saison**, **circuit**, **session** et sa **durée** (minutes, ou tours pour une course). **Restart** recommence, **Next session** passe à la session suivante.
- **Pause**, **+0.1 s** et la vitesse de ×1 à ×60. ×5 ou ×10 sautent les tours sans intérêt ; les éléments TV ne se lisent qu’à ×1.
- **You drive car 0** ou **The scripted player drives** (une voiture pilotée par script, qui commet exprès des fautes).
- **test mode** : à laisser coché.
- **TV camera** : la course est regardée, comme en caméra TV dans le jeu. Les moments TV d’époque s’affichent.

Sous l’horloge, des boutons pour provoquer une situation sans piloter :

| Bouton | Effet |
| --- | --- |
| Box next lap | Le joueur rentre au stand au prochain tour. Cases : « on the limiter », « stop at the box ». |
| don't serve penalties (case) | Le pilote scripté ne rentre plus purger ses pénalités, et reste dehors tant qu’il en doit une : le drapeau noir à la fin du délai de la saison (trois tours, deux en monoplaces américaines). |
| Force a duel | Place une voiture à moins de 2 s du joueur juste avant la ligne. |
| Wheels off | Quatre roues hors piste, une fois. |
| Wheels off until +5 s | Hors piste jusqu’à la pénalité ; refusé quand l’époque ne compte pas les limites de piste. |
| Gain a place off track | Quatre roues hors piste, et retour sur la piste devant la voiture qui précédait le joueur. |
| Pit lane too fast | Excès de vitesse dans la voie des stands. |
| Jump start | Départ anticipé ; recommence la séance. |

### Les fenêtres à reconnaître

Les fenêtres s’ouvrent et se ferment d’elles-mêmes : le testeur n’a normalement rien à ouvrir.

| Fenêtre | Quand elle est ouverte | Ce qu’elle montre |
| --- | --- | --- |
| Race control | Jamais d’elle-même : barre rouge (ou Ctrl+Maj+R dans le jeu) | Messages de la direction de course ; pénalités en attente en bas |
| Qualifying | En qualification | Type de qualification, meilleur tour, place, écart à la pole |
| Championship | En qualification qui paie des points ; en course, sur la grille, dans la voie des stands, sous tour de formation ou voiture de sécurité, après l’arrivée, et dix secondes tous les 5 tours ; sinon barre rouge (ou Ctrl+Maj+C dans le jeu) | Le joueur et ses deux voisins, « if it ended now » |
| Race strip | En course, selon l’époque (Grand Prix depuis 1994) | Place, tours restants, écarts devant et derrière avec leur tendance, dernier et meilleur tour ; ce qu’il faut tenir sous voiture de sécurité |
| Pit board | En course, dix secondes au passage de la ligne ; jamais quand Race strip est affichée | Le panneau du stand |
| Pit stop | Quand un arrêt est demandé ou obligatoire | La fenêtre d’arrêt, « BOX » quand il faut rentrer |
| Pace | Voie des stands, tour de formation, voiture de sécurité | La vitesse à tenir |
| Alert | Quelques secondes, au centre | Ce qu’il ne faut pas manquer |
| Result | Après le drapeau, en cockpit | Le résultat final, la ligne « Your race », les points |
| Settings | Si on l’ouvre | Tailles, rappel de Championship, Race strip (Always, Period, Never), immersion (Driver ou Period TV), « Hide my windows during TV », disposition par défaut |
| Pit Box Referee | Par défaut | L’état de l’app, « Call the safety car » |

En immersion **Period TV**, des éléments sans fenêtre s’affichent par-dessus l’image pendant un moment TV : duel, ordre de course, meilleur tour, pilote filmé, feuille de résultat, et bandeau de régie « YOU · … ». Une saison depuis 2004 a la TV moderne : tour de classement, duel, meilleur tour, bandeau « RACE CONTROL ».

**Quand un scénario cite Race control, l’ouvrir d’abord par la barre rouge** : elle reste ouverte jusqu’à ce qu’on la ferme.

## Scénarios sur le banc

Neuf scénarios, environ 75 minutes. Chaque case cochée est un ✅ ; une case qui ne se coche pas est un ❌ avec sa fiche (dernière section).

### B1 — Prise en main (5 min)

Réglages : **Touring**, **Super Touring 1998**, **Silverstone**, session **Race**, **5** tours, **You drive car 0**.

- [ ] Survoler la barre rouge : la liste des fenêtres Pit Box apparaît. Fermer puis rouvrir « Championship » : elle revient au même endroit.
- [ ] Faire glisser une fenêtre : elle reste où on la lâche.
- [ ] Dans Settings, monter l’échelle commune à 150 %, puis **Load the default layout** : les fenêtres reviennent à leur place et l’échelle reste à 150 %. À 100 %, aucune fenêtre n’en recouvre une autre.
- [ ] Cliquer sur l’image, accélérer, tourner : la voiture répond au clavier ou à la manette.
- [ ] Pause puis lecture, puis ×5 : la course s’arrête, repart sans saut, puis accélère.

### B2 — Course Super Touring 1998 (12 min)

Mêmes réglages que B1, puis **Restart**. Règlement : départ anticipé puni d’un stop-go de 10 s, 3 avertissements de limites de piste puis +30 s, vitesse limitée dans la voie des stands (stop-go de 10 s), un arrêt obligatoire entre 15 % et 70 % de la course, voiture de sécurité.

1. **Départ**
   - [ ] Cinq feux rouges s’allument un par seconde puis s’éteignent.
   - [ ] Sur la grille, Championship et Pit stop sont ouvertes ; au départ, Championship se ferme. Pit board s’ouvre dix secondes à chaque passage de la ligne, puis se ferme. Race control et Qualifying restent fermées, et Race strip aussi (Tourisme d’avant 2000).
   - [ ] Championship revient dix secondes au cinquième tour (course plus longue), dans la voie des stands et sous « Call the safety car » : trois lignes, le joueur au milieu, les points qui le séparent des deux autres.
2. **Départ anticipé** (bouton « Jump start »)
   - [ ] « Stop-go 10 s: box within 3 laps », et « STOP-AND-GO 10 S » en attente dans Race control.
   - [ ] « Box next lap » avec « stop at the box », rester 10 s à l’arrêt : « Stop-and-go served », l’attente disparaît.
3. **Limites de piste** (« Wheels off » quatre fois)
   - [ ] « Track limits: warning 1 of 3 », puis 2, puis 3.
   - [ ] À la quatrième, « Track limits: +30 s » en grand au centre (Alert), puis « +30 S AT THE FINISH » en attente.
4. **Plusieurs alertes d’affilée**
   - [ ] Deux fautes rapprochées : les deux alertes passent l’une après l’autre, aucune n’est perdue.
5. **Arrêt obligatoire** (« Box next lap », case « on the limiter » cochée)
   - [ ] Avant l’ouverture, Pit stop dit « Opens this lap », « Opens next lap » ou « Opens in N laps », jamais « Opens in 0 laps ».
   - [ ] Pit stop affiche « BOX » quand la fenêtre d’arrêt est ouverte.
   - [ ] Pace s’ouvre dans la voie, à droite de l’écran, et montre la vitesse autour de la limite ; pas de pénalité. En piste (tour de formation, voiture de sécurité), elle est à la même place.
6. **Vitesse dans la voie** (« Pit lane too fast »)
   - [ ] « Speeding in the pit lane: stop-go 10 s », et Pace dit la même sanction : « Too fast: stop-go 10 s ».
   - [ ] À la sortie : « Stop-go 10 s: box within 3 laps ».
7. **Fin**
   - [ ] « Race over: Pn on the road » dans Race control.
   - [ ] Pit board, Pit stop et Pit lane se ferment, Championship revient ; Result s’ouvre en bas à droite, sans recouvrir d’autre fenêtre.
   - [ ] Le joueur classé au-delà des six premiers (après une pénalité) : la voiture juste devant lui figure aussi dans Result, aucune place ne manque à huit voitures.
   - [ ] Result : écarts qui croissent de place en place, ligne « Your race » avec les pénalités, points au barème de la saison.

### B3 — Qualification sur un tour (8 min)

Réglages : **Super Touring 1998**, session **One-lap qualifying**, **10** min, **You drive car 0**.

- [ ] La voiture part de son stand, sans feux ; les IA restent dans leurs garages toute la séance.
- [ ] Qualifying affiche « ONE FLYING LAP » ; Race control, Pit board et Pit stop sont fermées.
- [ ] Au passage de la ligne, l’alerte « Flying lap » arrive aussitôt.
- [ ] Le tour fini, le temps s’affiche et la fenêtre quitte l’état « Flying lap ».
- [ ] Refaire en sortant de la piste pendant le tour lancé : le tour est annoncé invalide, et un message de fin de séance arrive quand même.
- [ ] À 10:00, « Qualifying over ».
- [ ] Depuis un championnat, une qualification lancée sans course (deux qualifications, par exemple) : à la fin, « Leave the game now » ; si on reste, la course qui démarre affiche en grand « LEAVE THE GAME NOW » jusqu’à ce qu’on quitte, sans aucune pénalité. Quitter alors : Pit Box garde le résultat de la qualification.
- [ ] Entrer au stand trop vite (« Pit lane too fast ») : en qualification, Pit Box ne dit rien et ne sanctionne rien, et la fenêtre Pit lane ne s’ouvre pas (le Tourisme n’a pas d’amende sourcée).
- [ ] Saison **Grand Prix 1998**, session **Qualifying** : « Wheels off » pendant un tour lancé annonce « Lap invalid: no time this lap », et ce tour ne donne aucun temps (le banc compte toujours une coupe ; en jeu, seule une coupe comptée par le jeu perd le tour, à toute époque).

Dans Pit Box, sur un championnat **Grand Prix 2003**, **2004** puis **2005** créé avec les réglages conseillés :

- [ ] 2003 : deux séances sur un tour, vendredi et samedi ; 2004 : deux le samedi ; 2005 : une le samedi et une le dimanche matin aux six premières manches, une seule ensuite.
- [ ] La page de la manche dit l’ordre de passage de chaque séance ; à la première manche, sans place ; dès la deuxième, « Ton passage : n sur N ».
- [ ] « Avec l’essence de la course (rappel, non vérifié) » figure sur la dernière séance seulement ; aucune sanction ni correction d’essence.
- [ ] En jeu, à l’ouverture : « Running order: you go out n of N », puis « This lap is run on race fuel » sur la dernière.
- [ ] 2005, manche 1 : la grille suit la somme des deux tours. 2003 et 2004 : le second tour seul.
- [ ] Fiches 2003 et 2005 : l’astérisque et ce qu’il couvre.
- [ ] Un championnat 2004 créé avant garde sa qualification ordinaire, sans avertissement d’écart.

### B4 — Qualification en plusieurs parties (6 min)

Réglages : une saison à Q1, Q2 (GT ou Grand Prix récent), session **Qualifying**, ×5.

- [ ] Qualifying affiche « BEST LAP COUNTS », votre meilleur tour, votre place, l’écart à la pole.
- [ ] **Next session** vers Q2 : le meilleur tour de Q1 reste affiché (« YOUR BEST · Q1 »).
- [ ] Le bouton Next session se grise à la dernière session du week-end.

### B5 — Endurance : départ lancé, voiture de sécurité, relais (12 min)

Réglages : **GT**, **GT — endurance**, session de course, **8** tours, ×5.

- [ ] Tour de formation : « Formation lap: hold your place, green on the line », Pace montre la vitesse.
- [ ] Au passage de la ligne : « Green flag » en grand au centre.
- [ ] Pit stop ouverte ; le compte des tours restants ne dépasse jamais la fin de course.
- [ ] **Call the safety car** (fenêtre Pit Box Referee) : « Safety car », Pace s’ouvre avec la vitesse à tenir (un tour 35 % plus long que le rythme de course, plus 90 km/h), « Safety car in this lap » au début du dernier tour, puis retour au vert.
- [ ] Au vert, toutes les IA reprennent leur rythme, dernières comprises.
- [ ] Voiture de sécurité dehors, **Restart** du jeu : la nouvelle course part sans elle, sans pénalité en attente.
- [ ] Au départ, une IA lente à quitter la grille ne fait pas sortir la voiture de sécurité avant 40 s.
- [ ] En Grand Prix 2026, une voiture arrêtée sur la piste : « Virtual safety car », personne ne se regroupe, « Virtual safety car ending » puis le vert 12 s après. Arrêtée plus de 30 s : la vraie voiture de sécurité. Pareil en Formule 2 et Formule 3 d’aujourd’hui et en Formule 2 2015–2016 ; en 2012–2014, la vraie sort d’emblée.
- [ ] En **GT — endurance**, une voiture arrêtée sur la piste : « Full course yellow: hold 80 km/h », le même nom dans le bandeau, Pace (TARGET 80 KM/H) et la tour de TV moderne, jamais « Virtual safety car » ; « Full course yellow ending » puis le vert 12 s après. Rouler plus vite : drive-through au vert.
- [ ] Case « mph (game setting) » cochée : « hold 80 km/h (50 mph) » dans Race control, le bandeau et la dernière ligne de Pace ; le bandeau garde tout son texte.
- [ ] En **prototypes, championnat du monde** (ou 2024, ou série européenne) : « Full course yellow, pits closed: hold 80 km/h ». Entrer aux stands plus de 5 s après : « Pits closed under the full course yellow » et drive-through. En GT et en championnat du monde 2014–2016 : les stands restent ouverts, rien.
- [ ] Même chose avec une pénalité à purger : « No drive-through under the full course yellow ».
- [ ] L’horloge du relais démarre au vert, pas pendant le tour de formation.
- [ ] Ctrl+H : le relais passe au coéquipier, les messages de temps de conduite restent lisibles.

### B6 — Grand Prix 1998 en TV d’époque (12 min)

Réglages : **Grand Prix**, **Grand Prix 1998**, **Monza**, session **Race**, **3** tours, **The scripted player drives**, ×1. Dans Settings : immersion **Period TV**, « Hide my windows during TV » coché.

1. **En cockpit** (TV camera décochée)
   - [ ] Aucun élément TV ne s’affiche.
2. **Masquage** (« Box next lap », attendre que Pit stop s’ouvre, puis cocher TV camera)
   - [ ] Toutes les fenêtres Pit Box s’effacent, Race strip et Race control (ouverte à la main) comprises.
   - [ ] Décocher TV camera : elles reviennent à la même place, Race control aussi.
   - [ ] Fermer une fenêtre à la main, passer en TV puis revenir : elle reste fermée.
3. **Duel et ordre de course** (TV camera cochée, « Force a duel »)
   - [ ] Le duel s’affiche : deux carrés jaunes numérotés, noms sur bandeau bleu nuit, écart en jaune au centre.
   - [ ] L’ordre des six premiers s’affiche avec « LAP n / N », jamais en même temps que le duel.
4. **Bandeau de régie** (TV camera cochée, « Jump start » au départ)
   - [ ] « YOU · 10 S STOP-GO · JUMP START » s’affiche en style d’époque ; aucune fenêtre moderne ne s’ouvre.
   - [ ] Les autres messages attendent le retour en cockpit.
5. **Fin**
   - [ ] TV camera cochée après le drapeau : seule la feuille de résultat d’époque s’affiche, aucune fenêtre.
   - [ ] TV camera décochée : seule la fenêtre Result s’affiche.
   - [ ] Points au barème 1998 : 10-6-4-3-2-1 (P6 = +1, P7 = 0).
6. **Réglages**
   - [ ] Restart avec « Hide my windows during TV » décoché : les fenêtres restent en TV.
   - [ ] Restart en immersion **Driver** : aucun élément TV, même TV camera cochée.

### B7 — Grand Prix 1991 en TV d’époque (8 min)

Mêmes réglages que B6, saison **Grand Prix 1991**.

- [ ] Pas d’écart en direct : l’ordre de course montre le tour et les noms seuls.
- [ ] Le meilleur tour s’affiche quand il tombe ; le pilote filmé montre sa place dans un carré blanc, son nom, son numéro.
- [ ] Feuille de résultat finale au style 1991, points 10-6-4-3-2-1.
- [ ] Race strip fermée en cockpit (avant 1994) ; Settings, « Race strip : Always » : elle s’ouvre.

### B7bis — Saison récente : bandeau de course et TV moderne (10 min)

Réglages : **Grand Prix 2026**, session **Race**, **12** tours, **The scripted player drives**, immersion **Period TV**.

1. **En cockpit** (TV camera décochée)
   - [ ] Race strip au pied de l’écran : place, tour et tours restants, écarts AHEAD et BEHIND avec le nom, dernier et meilleur tour ; aucun chiffre coupé.
   - [ ] Un écart qui change d’un tour à l’autre porte une flèche et « S/LAP » ; vers le bas quand il fond, verte quand c’est bon pour le joueur.
   - [ ] « Call the safety car » : la variante jaune, « HOLD 15 M BEHIND … », puis « IN THIS LAP » au dernier tour ; Championship s’ouvre.
   - [ ] Pendant toute la neutralisation, la voiture de tête roule à la vitesse annoncée par Pace (132 km/h à Barcelone) ; aucune voiture ne s’échappe devant la file.
   - [ ] Pit board ne s’ouvre pas au passage de la ligne, et aucune fenêtre vide ne reste à l’écran. Race strip fermée à la main : Pit board la remplace.
   - [ ] « Pit lane too fast » : l’alerte nomme la sanction, « +5 s », « drive-through » ou « stop-go 10 s » selon l’excès, jamais « penalty » ; Pace dit la même.
   - [ ] « Pit lane too fast », « don't serve penalties » coché : une fois la sanction appelée, une case orange au bout de Race strip, à la place de LAST LAP, « DRIVE-THROUGH · 3 LAPS » (ou « STOP-AND-GO 10 S · 3 LAPS »), puis 2 ; rouge à « 1 LAP » ; le drapeau noir tombe au passage suivant de la ligne. Rien n’est coupé, Race strip ne change pas de largeur.
   - [ ] « Call the safety car » pendant qu’elle attend : la case reste au bout du bandeau jaune.
   - [ ] Sans pénalité, « Box next lap » avec « stop at the box » : « BOX » au même endroit, jusqu’à l’entrée dans la voie des stands.
   - [ ] Settings, « Race strip : Never » : elle se ferme ; Pit board dit alors « BOX » et la pénalité au passage de la ligne.
2. **TV moderne** (TV camera cochée)
   - [ ] Tour de classement à gauche, la ligne du joueur en blanc ; Race strip et les autres fenêtres effacées.
   - [ ] « Force a duel » : la carte du duel en bas à gauche, l’écart sous 1 s au centre.
   - [ ] Meilleur tour en violet en bas à droite quand il tombe.
   - [ ] « Wheels off until +5 s » : le bandeau jaune « RACE CONTROL » en haut, sans l’alerte.
   - [ ] « Call the safety car » : l’en-tête de la tour passe au jaune, plus de duel.
   - [ ] Après le drapeau : la feuille de résultat dans le même style que la tour (couleurs d’écurie, ligne du joueur en blanc), sans numéro ni nationalité.

### B8 — Pénalités qui changent le classement (6 min)

Réglages : **Super Touring 1998**, course de **3** tours, **The scripted player drives**.

- [ ] « Jump start » puis ne pas purger le stop-go : en 3 tours, le drapeau noir n’a pas le temps de tomber, la pénalité devient du temps. À l’arrivée, Result montre d’abord « YOUR PENALTY · +30 S » seul quelques secondes (20 s plus les 10 s du stop-go), puis le résultat corrigé (« Your race: +30 s added, Pn »), le joueur descendu derrière ceux arrivés moins de 30 s après lui.
- [ ] Même chose en course de **5** tours : trois tours après l’appel, « Black flag: disqualified, jump start not served », la voiture revient à son stand et y reste (le drapeau noir vaut aussi en Tourisme).
- [ ] Même chose avec TV camera cochée : le carton « YOU · +30 S » sur la TV, puis la feuille de résultat d’époque corrigée.
- [ ] Un arrêt obligatoire manqué donne « disqualified at the finish », et Championship ne donne aucun point au pilote disqualifié.

### B8bis — Sanctions d’époque (22 min)

Réglages : **Grand Prix**, session **Race**, **5** tours, **You drive car 0**, la saison dite à chaque bloc.

1. **Grand Prix 1975**
   - [ ] « Jump start » : « Jump start: +1 min at the finish », et « JUMP START +60 S » en attente dans Race control ; aucun drive-through.
   - [ ] « Wheels off » quatre fois : aucun avertissement, rien en attente.
   - [ ] Entrer au stand, même trop vite : ni fenêtre Pit lane, ni message, ni sanction.
   - [ ] La fenêtre de l’app propose « Show yellow flags », pas « Call the safety car » : « Yellow flags: slow down, no overtaking », puis « Track clear » un tour complet du premier plus tard (pas à son prochain passage sur la ligne) ; personne n’est retenu.
2. **Grand Prix 1998**
   - [ ] « Jump start » : « Stop-go 10 s: box within 3 laps », « STOP-AND-GO 10 S » en attente.
   - [ ] « Box next lap » avec « stop at the box », rester 10 s à l’arrêt : « Stop-and-go served », l’attente disparaît.
   - [ ] « Pit lane too fast » : « Speeding in the pit lane: stop-go 10 s ».
   - [ ] Ne pas purger ce stop-go pendant trois tours : « Black flag: disqualified, pit lane speed not served », la voiture revient à son stand et y reste, « BLACK FLAG: DISQUALIFIED » dans Race control. Même chose avec **The scripted player drives** et « don't serve penalties » coché.
   - [ ] Après le drapeau noir, plus aucun message ni pénalité pour le joueur.
   - [ ] Continuer de rouler malgré le drapeau noir (You drive car 0) : ni fenêtre Safety car ni fenêtre Pit lane ; passer la ligne en tête : Result ne s’ouvre pas. Il s’ouvre quand le premier classé passe la ligne, avec ses tours (5 sur 5) et « DQ You » en dernier.
   - [ ] « Call the safety car », puis doubler deux voitures sous elle : un seul « Stop-go 10 s: box within 3 laps ». En Grand Prix 2005, un seul « Drive-through: box within 3 laps ».
   - [ ] Grand Prix 2010 : une pénalité à purger, puis « Call the safety car » ; le nombre de tours restants ne baisse pas derrière elle, et reprend au vert. En Grand Prix 2005, il baisse à chaque tour.
   - [ ] Même essai en 2010 : « No drive-through under the safety car » quand elle sort. Passer par les stands derrière elle : le même message, la pénalité reste en attente. Au vert : « Drive-through: box within N laps » ; repasser par les stands la purge. En Grand Prix 2005, elle se purge derrière elle, sans message.
   - [ ] Grand Prix 2016, neutralisation virtuelle : « No drive-through under the virtual safety car », même effet. En 2015, la pénalité se purge sous la virtuelle.
3. **Hors course** (session **Qualifying**)
   - [ ] Grand Prix 2015, « Pit lane too fast » : la fenêtre Pit lane montre la limite ; à la sortie, « Pit lane speeding: €N fine » dans l’alerte, en bleu, sans pénalité.
   - [ ] Grand Prix 2010, même chose : « Pit lane speeding: €N fine », 200 € par km/h entamé, sans plafond.
   - [ ] Grand Prix 2008, même chose, en dollars : « Pit lane speeding: $N fine », 250 $ par km/h entamé. En 2007, sans montant.
   - [ ] Grand Prix 1998, même chose : « Pit lane speeding: fine », sans montant.
4. **Penalties: modern**
   - [ ] Settings montre « Penalties », sur **Period** ; une saison Trans-Am TA2 ne le montre pas.
   - [ ] **Modern**, puis **Restart** en Grand Prix 1998 : « Jump start » donne « Drive-through: box within 3 laps », et « Wheels off » compte de nouveau trois avertissements.

5. **Tourisme**
   - [ ] Série allemande 1988, « Jump start » : « Jump start: +1 min at the finish » ; la fenêtre de l’app propose « Show yellow flags ».
   - [ ] Série allemande 1991, « Call the safety car », puis doubler la voiture devant pendant le dernier tour derrière elle : « Black flag: disqualified, passed at the restart », la voiture revient à son stand et y reste. Doubler plus tôt sous la voiture de sécurité donne un drive-through.
   - [ ] Super Touring 1995 : la fenêtre de l’app propose « Show yellow flags », pas « Call the safety car » (pas de voiture de sécurité connue, les drapeaux jaunes ont existé à toutes les époques) ; « Pit lane too fast » donne « Speeding in the pit lane: stop-go 10 s ».
6. **Place gagnée hors de la piste** (« Gain a place off track » : quatre roues dehors, retour devant la voiture qui précédait)
   - [ ] Grand Prix 1998, en conduisant : « Track limits: place gained, give it back ». Lever le pied pour laisser repasser la voiture : « Place given back », rien en attente.
   - [ ] Même chose avec **The scripted player drives** : si la voiture ne repasse pas, un tour plus tard « Stop-go 10 s: box within 3 laps ». Si elle repasse d’elle-même, « Place given back ».
   - [ ] Grand Prix 1975 : une place non rendue un tour plus tard donne « Place not given back: +1 min at the finish ».
   - [ ] Grand Prix 2021 : « Track limits: warning 1 of 3 » et « Track limits: place gained, give it back » ; rendue, « Place given back », rien en attente ; gardée un tour, « Place not given back: +5 s ».
   - [ ] Grand Prix 2024 : la même place gardée donne « Place not given back: +10 s ».
   - [ ] Super Touring 1998 : la place gardée donne « Place not given back: +10 s », la sortie comptée à côté (« Track limits: warning 1 of 3 »).
7. **Chicane coupée, série allemande 1995**
   - [ ] « Wheels off » en course (le banc compte une coupe du jeu) : « Stop-go 10 s: box within 3 laps », sans « Track limits: warning » en plus.
   - [ ] Même chose en série allemande 1994 : « Track limits: warning 1 of 3 », aucun stop-go.
8. **Faux départ selon l’avance** (le banc s’élance d’un mètre)
   - [ ] Grand Prix 2005 : « Drive-through: box within 3 laps ».
   - [ ] Grand Prix 2021 : « Jump start: +5 s at the finish ».
9. **Délai avant le drapeau noir** (**The scripted player drives**, « don't serve penalties » coché, « Pit lane too fast »)
   - [ ] Grand Prix 2026 et Super Touring 1998 : « box within 3 laps » ; la case de Race strip (Grand Prix) compte 3, 2, puis 1 en rouge, et le drapeau noir tombe.
   - [ ] American open-wheel 2021 : « Drive-through: box within 2 laps » ; la case compte 2, puis 1 en rouge, et le drapeau noir tombe un tour plus tôt.
   - [ ] Stock car 2026 : « Pass-through: box within 3 laps ».
   - [ ] Au drapeau noir, en American open-wheel et en Stock car : « Black flag: no longer scored, pit lane speed not served » (« pit road speed » en stock-car), « BLACK FLAG: NOT SCORED » dans Race control ; à l’arrivée, le carton « NOT SCORED », puis « NS You » en dernier et « Your race: not scored ». La voiture continue de rouler ; la case de Race strip dit « DRIVE-THROUGH · NOT SCORED » en rouge (« PASS-THROUGH » en stock-car), sans déborder de sa case. Le mot « disqualified » n’apparaît nulle part ; aucun point dans Championship.
   - [ ] Même chose, puis décocher « don't serve penalties » après le drapeau noir : la voiture rentre purger, « Scoring resumes: 2 laps lost » (le nombre de tours bouclés entre-temps), « 2 LAPS LOST » dans Race control ; à l’arrivée, le carton « -2 LAPS », puis « Your race: 2 laps lost, P… », classée derrière les voitures qui ont plus de tours.
   - [ ] Stock car, course de 6 tours à départ lancé : Result dit « 6 LAPS », et le temps du vainqueur ne compte pas le tour de formation.
   - [ ] Grand Prix 2008 ou 2009, « Jump start » en 3 tours sans purger : « Race over: … +25 s (+25 s unserved) », et Result montre « +25 S » ; en 2010, +20 s (drive-through).
   - Le drapeau noir immédiat (Grand Prix d’avant 1991) ne se voit avec aucun règlement livré : les tests automatiques le couvrent.

### B9 — Réglages et mémoire des fenêtres (5 min)

- [ ] Premier curseur de Settings à 150 % : toutes les fenêtres grandissent, cadre compris, sans texte coupé ni flou.
- [ ] Curseur d’une seule fenêtre : seule celle-ci change.
- [ ] Déplacer deux fenêtres, **Restart**, recharger la page : elles sont restées à leur place et à leur taille.
- [ ] Changer de discipline puis **Restart** : aucune fenêtre ne se retrouve empilée en haut à gauche.
- [ ] **Load the default layout** : tout revient à sa place d’origine.

## Scénarios dans le vrai jeu

Neuf scénarios, environ 105 minutes. Ils vérifient ce que le banc ne peut pas montrer. Les quatre premiers sont prioritaires : si J1 échoue, la TV d’époque ne s’affiche pas du tout.

Avant de commencer, noter la version de CSP, la résolution de l’écran et si le jeu est en plein écran. Séance type : **Grand Prix 1998, Monza, course de 3 tours contre l’IA**, immersion **Period TV**, puis **Load the default layout** dans Settings.

### J1 — Le calque TV s’affiche (bloquant, 10 min)

- [ ] En course, passer en caméra TV (F3) : l’ordre de course apparaît par-dessus l’image à chaque tour du leader.
- [ ] Regarder une autre voiture qui se bat à moins de 2 s : le duel s’affiche au passage de la ligne.
- [ ] Pendant qu’un élément TV est affiché, cliquer sur la barre d’apps et déplacer une fenêtre : le calque ne bloque pas la souris.
- [ ] Les éléments TV restent lisibles : rien de coupé, rien hors de l’écran.

### J2 — Masquage des fenêtres (10 min)

- [ ] Demander un arrêt au stand comme on le fait dans le jeu : « BOX » apparaît au bout de Race strip (saison récente) ou sur Pit board au passage de la ligne, et disparaît à l’entrée des stands. À observer : le jeu ne le signale peut-être pas pour la voiture du joueur.
- [ ] Demander un arrêt pour ouvrir Pit stop, puis passer en F3 : toutes les fenêtres Pit Box disparaissent, Race control (ouverte à la main) et Race strip comprises.
- [ ] Ctrl+Maj+R ouvre et ferme Race control, Ctrl+Maj+C Championship ; les deux touches se changent dans les contrôles du jeu.
- [ ] Revenir dans le cockpit : elles reviennent au même endroit, avec un fondu court visible.
- [ ] Fermer une fenêtre à la main, passer en TV puis revenir : elle reste fermée.
- [ ] Les apps d’Assetto Corsa et des autres mods ne bougent pas.
- [ ] Immersion **Driver** : suivre une autre voiture (Ctrl+flèches). Race strip, Pit stop, Pace, Qualifying et le bas de Race control parlent d’elle et la nomment ; Championship met sa ligne en avant ; les messages et l’alerte restent ceux du joueur. Revenir sur sa voiture : les siens reviennent.

### J3 — Ce qui compte comme « regarder la course » (10 min)

Pour chaque vue, noter si la TV s’affiche et si les fenêtres s’effacent.

| Vue | TV attendue | Observé |
| --- | --- | --- |
| Cockpit | Non |  |
| Capot ou pare-chocs | Non |  |
| Poursuite (F1) | Non |  |
| Caméra TV (F3) | Oui |  |
| Caméra libre (F5) ; caméras embarquées (F6) à observer | Oui |  |
| Autre voiture regardée | Oui |  |
| Replay | À observer : Assetto Corsa met la course en pause |  |

### J4 — Fin de course et résultat (10 min)

- [ ] Passer la ligne derrière une ou deux IA : la feuille donne l’ordre de passage de la ligne, avec des écarts croissants et crédibles.
- [ ] Rester dans le cockpit : Result s’ouvre en bas à droite sans recouvrir les apps du jeu ; Pit board et Pit lane se ferment.
- [ ] Passer en F3 : seule la feuille TV d’époque reste.
- [ ] P6 donne +1 point (barème 1998).
- [ ] Deuxième course avec une pénalité non purgée : la ligne « Your race » l’explique.
- [ ] Quitter le jeu : Pit Box ouvre le retour de course, avec le circuit et la voiture de la manche, la place, les places gagnées depuis la grille, les points et le classement mis à jour ; les noms sont ceux vus en jeu.
- [ ] Lancer la séance suivante depuis cet écran, la courir, revenir : son onglet s’ouvre, et la barre propose la séance d’après, jamais celle qu’on vient de courir.
- [ ] Quitter une séance avant le premier tour bouclé : l’écran dit « Lecture du résultat… », puis au bout d’une dizaine de secondes que ce lancement n’a donné aucun résultat, et la barre se libère. Une qualification sans tour valable dit « Aucun temps ».
- [ ] « Passer la qualification… » avant un départ qualification + course : la confirmation nomme la séance, puis la barre propose la course seule ; dans le jeu, vous partez dernier. Avec Q1, Q2 et Q3, les trois se passent d’un coup. Au retour, la qualification porte « simulé ».
- [ ] Quitter une qualification sans tour bouclé, puis « Grille au classement » : la course part dans l’ordre du championnat.
- [ ] Incidents : les contacts du joueur d’abord, une ligne par adversaire avec le nombre, ceux entre IA repliés ; la pénalité est dans « ··· » ; le classement se voit au-dessus.
- [ ] « Passer cette manche… » sur la manche suivante : le joueur y est « Non partant », sans point, et la saison avance d’une manche.
- [ ] « Passer cette manche… » en karting monotype à 10 karts, puis en Groupe C 1982 à 4 voitures : la manche est « courue », le bouton disparaît, aucun message d’erreur. Le repêchage du karting, sans partant, est « passé ».
- [ ] Accueil d’une saison multiclasse sans classement général (Le Mans, WEC) : le classement et le podium sont ceux de la classe du joueur, nommée dans leur titre ; la dernière manche donne sa place et ses points de classe.

### J5 — Vraies données des voitures (5 min)

- [ ] Sur la feuille TV et le duel : numéros de voiture, nationalités et noms corrects pour le mod de voitures utilisé.
- [ ] Un nom long ou finissant par un chiffre s’affiche sans déborder.

### B8ter — Séries américaines sur le banc (8 min)

Réglages : **Stock-car — 2021** (puis **Monoplaces américaines — saison**), session **Race**, **12** tours, départ lancé, **You drive car 0**.

- [ ] Stock-car : tout est dit en vocabulaire NASCAR : « Caution », « Pace car », « Pass-through », « Pit road », « Speeding on pit road » ; jamais « Safety car » ni « Pit lane ». Monoplaces américaines : « Caution » et « Pace car », mais « Drive-through », « Pit lane » et « Speeding in the pit lane ». Les vitesses suivent le réglage d'unité du jeu (Options > General), pas la série : en MPH, « LIMIT 50 MPH » et « Pit lane: 50 mph at most (80 km/h) » hors séries américaines ; en KM/H, « LIMIT 80 KM/H » et « Pit road: 80 km/h at most (50 mph) » en stock-car. Les distances de la fenêtre Pace passent en « ft » en MPH. Le banc a une case « mph (game setting) » pour le simuler.
- [ ] Stock-car, vitesse excessive dans la voie des stands sous caution (même à la fin d'une étape) : l'alerte dit « Speeding on pit road: tail of the field », puis « Go to the tail of the field: let N cars by » à la sortie, et jamais de pass-through ; entrer avant l'ouverture de la voie : même chose.
- [ ] Le tableau de bord dit « LAP 1 / 12 » au premier tour de course, pas « LAP 2 / 13 » : le tour de formation ne compte pas.
- [ ] Appeler une caution : « Caution », puis « Pit road closed ». Entrer dans la voie des stands : « Pass-through: pit road closed », la raison est écrite sous le BOX du tableau de bord, sans coupure.
- [ ] La voie ouvre quand le peloton est regroupé (« Pit road open »), d'abord aux voitures du tour du premier, puis aux voitures à un tour.
- [ ] Sous caution, entrer dans la voie fermée ou y rouler trop vite, avec des voitures derrière soi dans le tour : « Go to the tail of the field: let N cars by », pas de pass-through. Les laisser passer avant le vert : rien. Les garder derrière soi au vert : « Pass-through: tail of field ».
- [ ] Une fin d'étape : « Stage 1 over, pit road open », et on peut s'arrêter. Deux tours avant la fin d'une étape sous le drapeau vert, la voie ferme.
- [ ] Stock-car 2026 : une caution à dix tours ou moins de la fin de l'étape 1 la termine (« Stage 1 over »), et les points d'étape se prennent à ce tour-là dans le classement de la manche.
- [ ] Monoplaces américaines : « Two dry compounds: fit the other one » tient sur une ligne de Race control à 100 %.

### J6 — Pénalités vues par le vrai jeu (10 min)

- [ ] Faux départ : « Stop-go 10 s: box within 3 laps » ; 10 s à l’arrêt au stand le purgent. **Aucune bannière d’Assetto Corsa** ne s’affiche, à aucun moment.
- [ ] Excès de vitesse dans la voie des stands : « Speeding in the pit lane: stop-go 10 s ».
- [ ] Rouler les quatre roues sur un large vibreur, au-delà de la ligne blanche : ni Pit Box ni le jeu ne disent rien (le vibreur compte comme piste).
- [ ] Quatre roues dans l’herbe ou le gravier, en course, saison qui compte les sorties (2016 et après) : « Track limits: warning 1 of 3 », et le jeu signale la coupe.
- [ ] Même chose en doublant une voiture : « Track limits: place gained, give it back », avant 2016 comme en saison récente (2016 et après, avec « Track limits: warning 1 of 3 » en plus). Gardée un tour en saison récente : « Place not given back: +5 s » (2016–2023) ou « +10 s » (2024 et après).
- [ ] Sortir quatre roues sans doubler personne, avant 2016 : aucun avertissement, rien en attente.
- [ ] Doubler une voiture en coupant une chicane, quatre roues dehors : « Track limits: place gained, give it back » ; la laisser repasser : « Place given back ». Recommencer sans la rendre : un tour plus tard, « Stop-go 10 s: box within 3 laps ».
- [ ] Sortir quatre roues pendant qu’une voiture devant entre dans la voie des stands, et rejoindre devant elle : aucune place à rendre.
- [ ] Pénalité appelée dans les deux derniers tours et non purgée : Result la montre en temps (+30 s pour un stop-go, 25 s en 2008 et 2009), sans drapeau noir.
- [ ] Série allemande 1995 : couper une chicane en course (le jeu compte la coupe) : « Stop-go 10 s: box within 3 laps », sans avertissement de limites de piste en plus.
- [ ] Drapeau noir : la voiture revient au stand et ne repart pas, le joueur comme une IA. En série américaine, elle continue de rouler ; au retour, Pit Box affiche « Non classé » et « Comptage arrêté », ou « Tours perdus −N » si la pénalité a été purgée ensuite, jamais « Disqualification ».
- [ ] Amende en qualification : le signe « € » s’affiche correctement dans Race control.
- [ ] Une pénalité en caméra F3 : le bandeau « YOU · … » apparaît au bon moment.
- [ ] Saison récente en caméra F3 : la tour de classement montre la vraie initiale du pneu, les couleurs des écuries du championnat et des noms en trois lettres justes.

### J7 — Disposition et lisibilité (5 min)

- [ ] Monter puis relâcher un curseur d’échelle, commun puis d’une seule fenêtre : la fenêtre ne scintille pas et reste montrée en entier, à 150 % comme à 200 %, à la place où **Load the default layout** la mettrait. Une fenêtre déplacée à la main garde sa place. **Load the default layout** ne change pas l’échelle.
- [ ] À l’échelle 100 %, après Load the default layout, puis avec l’échelle de l’interface réglée dans Content Manager : aucune fenêtre ne couvre la barre d’apps, le tableau de bord du cockpit ou les rétroviseurs virtuels.
- [ ] Saison récente : la route se voit à travers les fenêtres, et tout reste lisible au soleil. Grand Prix jusqu’en 2003 : fond presque opaque.
- [ ] Aucun texte coupé, surtout dans Result, Race control et le bandeau.
- [ ] Si possible, refaire dans une autre résolution (1440p, ultra-large) et noter l’échelle qui semble juste.

### J8 — Endurance (plus tard, 10 min)

Séance : **GT — endurance**, course courte avec voiture de sécurité.

- [ ] Tour de formation et drapeau vert au bon moment.
- [ ] **Call the safety car** : les IA roulent à la vitesse que montre Pace ; au vert, toutes accélèrent aussitôt.
- [ ] En stock-car, la vitesse est celle que NASCAR publie pour le circuit (Daytona et Talladega 70 mph, Bristol 35).
- [ ] Une IA coincée dans le gravier : 20 s plus tard, elle est à son stand et abandonne, sans voiture de sécurité.
- [ ] Une IA arrêtée sur la piste : voiture de sécurité ; après une minute, l’IA est retirée et la course repart un tour plus tard.
- [ ] Course sans ravitaillement (Grand Prix depuis 2010), 50 L à bord pour 35 tours : « No refuelling: 50 L on board, at least … L to finish » sur la grille ; rien si le plein suffit.
- [ ] La même course : aucune IA ne rentre pour de l’essence, aucune ne tombe en panne avant l’arrivée.
- [ ] Grand Prix 2026, 10 tours sur le sec : chaque IA rentre une fois entre le 4e et le 8e tour, pas toutes ensemble, et repart avec une autre gomme sèche, sans essence ajoutée. Sous la pluie, aucune n’est appelée. Usure ×5 : celles en gomme tendre rentrent plus tôt.
- [ ] La même course, la caméra sur une IA qui ne s’est pas arrêtée : la direction de course montre « 2ND COMPOUND DUE », et plus rien après son arrêt.
- [ ] Après chaque arrêt d’une IA : aucune pénalité de vitesse, aucun deuxième arrêt aussitôt, l’essence reste celle d’avant l’arrêt.
- [ ] La même course en autopilote : votre voiture change de gomme d’elle-même, une fois, et n’est pas disqualifiée ; sous voiture de sécurité, elle garde l’allure.
- [ ] Grand Prix 2026, Formula Hybrid X 2026, 11 tours au Red Bull Ring, tout suit le temps (×7) : l’assistant avertit dès l’étape du week-end que le plein ne tient pas la course ; la manche le redit avec le tour de la panne, avant de lancer. Moins de tours ou moins de consommation : l’avis disparaît. La consommation envoyée au jeu reste celle réglée.
- [ ] Grand Prix 1986 (195 L par voiture, sans ravitaillement) : au départ, aucune IA n’a plus de 195 L.
- [ ] Ctrl+H : passage de relais reconnu par le jeu.
- [ ] L’horloge du relais ne compte pas le tour de formation.

### J9 — Les appels de CSP à essayer (version de développement, 45 min)

Quatre essais à la fenêtre « Pit Box Referee - test », décrits pas à pas dans `docs/essais-championnats/README.md` ; la trace fait le relevé.

- [ ] **E9** : les stands de l’IA (gommes, essence, annulation, nom).
- [ ] **E10** : la sortie de la voiture de sécurité, depuis le stand.
- [ ] **E11** : Grand Prix 2026 (arrêt des IA pour la deuxième gomme, aileron, mode dépassement).
- [ ] **E12** : les pneus pluie, sur une voiture Kunos.

## Scénarios dans l’application

### A1 — Voitures et circuits, Session (10 min)

- [ ] Démarrer une course depuis « Voitures et circuits », puis depuis la galerie de « Session », sans ouvrir les réglages : un clic dans les deux cas.
- [ ] Changer de type dans la galerie, puis revenir à Course : le plateau et les réglages sont intacts, et le résumé de la colonne les dit.
- [ ] Depuis Online, puis Réglages : « Voitures et circuits » ramène à la dernière bibliothèque, « Session » à la galerie.
- [ ] Type Hotlap, envoyer des adversaires depuis la bibliothèque : le passage en Course se dit et s’annule.
- [ ] Fermer l’app sur la galerie, la rouvrir : la galerie. Même chose sur les réglages. Sur l’historique : l’écran d’avant.
- [ ] Retour souris : bibliothèque, galerie, réglages, puis retour deux fois.
- [ ] À la manette et en Big Picture : le curseur arrive sur le type retenu ; Start, depuis Online, mène à la galerie sur le bouton de lancement ; B depuis l’historique revient en arrière.
- [ ] Les six langues : aucun libellé du rail ni du bloc Session ne déborde.
- [ ] 1080p, zoom 150 %, en fenêtre puis en Big Picture : le rail se resserre et montre toutes ses entrées sans défiler ; à 100 %, il garde ses marges.
- [ ] Course, adversaires, un mod désactivé, Enregistrer et Charger affichés : la colonne ne défile pas.
- [ ] Réduire peu à peu la hauteur de la fenêtre : les photos du circuit et de la voiture rétrécissent sans être rognées, puis passent en fond de leur bloc ; rien ne clignote. Déplier Performance : même chose.
- [ ] Circuits, en tableau : la colonne Année est là, et se trie. Les circuits Kunos ont la leur (Monza 2014, Silverstone 1967), en tableau comme en grille confortable ; Drift, Drag, Highlands et Black Cat County n’en ont pas.
- [ ] Fiche de Monza : une vraie description, annoncée « Texte de Pit Box » ; « Voir l’original » montre « Autodromo di Monza », et le bouton ramène le texte. Changer la langue de l’app change le texte. En écrire une à soi la remplace ; la vider la fait revenir.
- [ ] Fiche de Spa : la description de Pit Box est là. Ouvrir le crayon et enregistrer sans rien changer : rien ne change.
- [ ] Fiche de Spa : une petite carte à côté de la position, où l’on reconnaît la Belgique et ses voisins ; un clic ouvre OpenStreetMap sur le circuit. Réseau coupé, elle revient pour un circuit déjà vu ; pour un circuit d’un autre continent, « Voir sur la carte » la remplace. Réglages › Général l’éteint.
- [ ] Demander à l’IA de traduire un mod en néerlandais : sous sa description, une liste propose « Nederlands ». Le choisir : le texte change, et le choix reste après un redémarrage. Un mod sans néerlandais n’a pas la liste et s’affiche comme avant.
- [ ] Exporter ce mod en `.zip`, puis l’importer sur un autre Pit Box : ses traductions sont là. Une traduction déjà présente là-bas n’a pas changé.

### A2 — Championnat : usure et carburant (3 min)

- [ ] Réglages, « Chaque manche », vitesse du temps ×4, « Dégâts, carburant, usure » : choisir « Suivent la vitesse du temps » : les curseurs disparaissent, la ligne annonce 400 % pour les deux.
- [ ] Choisir « Valeurs choisies » : deux curseurs à 100 %, la vitesse du temps ne les change pas. Choisir « Écran de session » : la ligne le dit, plus de curseur.
- [ ] Sur une manche, choisir une autre source, puis « rétablir » : la manche reprend celle de la saison.

- [ ] Fiche du règlement GT — endurance, et règles d’une manche : « neutralisation à 80 km/h (full course yellow) pour un incident court », suivie en prototypes actuels de « entrée des stands fermée pendant cette neutralisation » ; en F2 et F3 : « voiture de sécurité virtuelle » ; en GT 2016, ni l’une ni l’autre.

### A3 — Championnat : Grands Prix d’époque (6 min)

- [ ] Nouveau championnat, Grand Prix 1967 : voitures conseillées Ferrari 312/67 et Lotus 49. 1962 : Lotus 25. 1970 : Lotus 72D. 1975 : Ferrari 312T. Chacune se dit installée quand elle l’est.
- [ ] 1962, 1970, 1975 : 9, 13 et 14 manches, du 20 mai au 29 décembre 1962, du 7 mars au 25 octobre 1970, du 12 janvier au 5 octobre 1975. Le plateau réel est dit non sourcé.
- [ ] 1970, avec le Spa d’aujourd’hui seulement : la manche belge court « à la place de » l’ancien tracé. Avec le Red Bull Ring seulement : la manche autrichienne ne le dit pas installé comme Österreichring.
- [ ] 1975, distance réelle : Montjuïc fait 284 km (75 tours), pas les 29 tours courus ; départ à 12:30, dit « horaire de la saison réelle ». Buenos Aires garde un horaire typique, suivi d’un astérisque (survol : « horaire typique »). Kyalami affiche 14:00* : le survol dit que l’heure vient d’une seule source.
- [ ] Fiche du règlement 1975 : demi-points en Espagne et en Autriche.
- [ ] Grand Prix 2010 : 19 manches, du 14 mars au 14 novembre, voiture conseillée RSS Formula 2010. Suzuka : qualification le dimanche à 10:00, course à 15:00. Bahreïn : sans tracé « Endurance » installé, la manche court « à la place de ».
- [ ] Grand Prix 1986 : 16 manches, du 23 mars au 26 octobre, voiture conseillée Lotus 98T. Monaco part à 15:30, sans astérisque ; Detroit affiche 15:00* (une seule source).
- [ ] Fiche du règlement 1986 : « Allocation de carburant pour la course », 195 L pour la course.
- [ ] En jeu, 1986, Lotus 98T, course à 10 % de la distance, consommation à 100 % : au départ, l’essence est ramenée à 20 L environ et le message dit « Fuel allocation: start fuel cut to the allocation », puis ce qu’il reste. Les IA finissent sans panne.
- [ ] Même saison, une IA en RSS Formula 2010 (1,1 km par litre) : l’écran de la manche et la Préparation disent « Les IA en … tomberont en panne sèche vers le tour N. » ; la course se lance quand même. La donner au joueur : « Votre … tombera en panne sèche vers le tour N, sauf à économiser l’essence. » Consommation à 0 % : plus d’avertissement. Avec des Lotus 98T seules : aucun.
- [ ] Même saison, une voiture sans consommation dans ses fichiers, sur deux IA puis pour le joueur : « … : consommation inconnue, à surveiller. », une seule ligne par modèle ; rien en 1991 ni à consommation 0 %.
- [ ] Grand Prix 1990 et 1991 : Hockenheim demande l’ancien tracé (« Old »), comme en 1986 et en 2000.
- [ ] Grand Prix 1979 : 15 manches, du 21 janvier au 7 octobre, voiture conseillée RSS Formula 1979 (dite absente ou à activer si elle l’est). Long Beach part à 13:00, Montréal à 14:20 ; Buenos Aires garde un horaire typique avec astérisque. Monza, distance réelle : 290 km. Résultats retenus : 4 sur les 7 premières manches, 4 sur les 8 dernières.
- [ ] Grand Prix 1994 : 16 manches, du 27 mars au 13 novembre, aucune voiture conseillée. Deux qualifications d’une heure à 13:00, vendredi et samedi ; à Monaco, jeudi et samedi, course à 15:30. Aida accepte Okayama. Interlagos : horaire avec astérisque.
- [ ] Grand Prix 1997 : 17 manches, du 9 mars au 26 octobre, aucune voiture conseillée. Quatre essais (11:00, 13:00, 9:00, 10:15), une qualification à 13:00. Buenos Aires demande le tracé 6, Hockenheim l’ancien. Tous les résultats comptent.
- [ ] Même course, vitesse du temps ×10 et « Suivent la vitesse du temps » : le plein de 195 L reste entier.

### A4 — Championnat : années de « Même époque » (4 min)

- [ ] Nouveau championnat, Grand Prix récent, étape du plateau, « Même époque » : un curseur « Années » à deux poignées, de dix ans avant la saison à dix ans après (jamais au-delà de l’année en cours) ; les poignées partent des dix ans d’avant et de la saison. Avec un autre choix d’adversaires, il disparaît.
- [ ] Resserrer les années : le nombre de « Même époque », la grille et les voitures écartées suivent ; les voitures sans année connue sortent, et leur nombre est dit. Couvrir de nouveau les dix ans d’avant et la saison : elles reviennent.
- [ ] Grand Prix 1967 : le curseur va de 1957 à 1977, poignées sur 1957 et 1967. Pousser la poignée de droite : des voitures d’après 1967 entrent.
- [ ] Amener les deux poignées sur la même année : elles restent côte à côte et se reprennent toutes les deux. Pousser l’une au-delà de l’autre l’entraîne.
- [ ] Resserrer jusqu’à manquer de voitures : l’étape reste sur « Même époque » et dit que les livrées se répètent, ou que seule la voiture du joueur courrait.
- [ ] Créer le championnat avec des années resserrées : l’onglet Plateau n’a que des voitures de ces années, celle du joueur mise à part.
- [ ] À la manette : chaque poignée s’atteint, se règle après validation et se quitte.

### A5 — Championnat : circuit d’une manche et voiture du joueur (2 min)

- [ ] Page d’une manche, champ Circuit : taper « spa » puis « monza » en entier : le circuit reste proposé à la dernière lettre, et « Monza 1966 » avec Monza.
- [ ] Nouveau championnat, étape du plateau : l’année suit le nom de la voiture du joueur ; rien si elle est inconnue.

- [ ] Onglet Plateau : cocher deux voitures d’une écurie, puis Maj-clic sur une ligne d’une autre : toutes celles d’entre elles se cochent. « Remplacer… » les change toutes, chacune dans une livrée différente ; pilotes et écuries n’ont pas bougé. La case d’une écurie la coche entière. Cliquer une ligne la montre à droite sans rien décocher.
- [ ] Même onglet, trois voitures cochées dont la vôtre : changer leur écurie les déplace ensemble ; « Invité » laisse la vôtre classée ; « Retirer (2) » laisse la vôtre, et « Annuler » à droite remet les deux à leur place.

### A6 — Questions et messages (4 min)

- [ ] Supprimer une couche, une app, une manche ; purger le cache de Wikipédia (Annuler à chaque fois) : la question est aux couleurs de Pit Box, Annuler à gauche, Confirmer à droite. Aucune fenêtre grise de Windows, hors choix d’un fichier ou d’un dossier.
- [ ] Une question posée depuis une autre fenêtre (championnat, Hiérarchie, écraser les valeurs) : Échap ne ferme que la question. Entrée confirme.
- [ ] Réglages, modifier un chemin puis changer d’onglet : trois réponses ; « Rester ici » laisse sur l’onglet, le changement intact.
- [ ] À la manette : la question prend le curseur, B y renonce, LB/RB ne changent pas l’écran derrière.
- [ ] Notification de mise à jour, liens arrivés, propositions de l’IA : Ignorer est à gauche, l’action à droite.

## Signaler un problème

Pour chaque ❌, une fiche :

- **Où** : banc ou jeu, avec le scénario et l’étape (ex. « B6, étape 3 » ou « J2 »).
- **Réglages** : discipline, saison, circuit, session, durée, qui pilote, vitesse de lecture ou caméra.
- **Dans le jeu** : version de CSP, résolution, échelle des fenêtres.
- **Attendu / observé**, en une phrase chacun.
- **Capture d’écran** de l’écran entier, avec l’heure de course (ex. « 4:12 · lap 3 / 5 »).
- **Reproductible ?** Après Restart ou une nouvelle séance, le problème revient-il ?

À signaler aussi, même sans ❌ : un texte coupé ou illisible, une fenêtre qui en masque une autre, un message qui arrive trop tard ou disparaît trop vite, un terme incompris, un élément TV qui jure avec l’époque.

Ce que le banc ne montre pas, et qui n’est pas à signaler sur le banc : la physique des voitures, la caméra (le banc reste derrière la voiture même en « TV camera »), l’aspect exact de la bannière jaune, les vraies nationalités et numéros des pilotes, la grille de départ.
