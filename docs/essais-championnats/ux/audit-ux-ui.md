# Audit UX/UI — fenêtres Pit Box en jeu (Super Touring 1998)

15 décembre 2026

## Synthèse

Le fond est bon, mais à l'échelle par défaut un pilote ne peut pas lire le règlement en roulant. Les fenêtres disent les bonnes choses au bon moment : avertissement, pénalité, fenêtre d'arrêt, vitesse dans la voie des stands. Mais la mise en page par défaut cache des informations hors de l'écran. L'alerte recouvre d'autres fenêtres. Et trois états importants ne sont jamais annoncés.

> **À confirmer en jeu.** Tous les constats de position (fenêtres hors écran, chevauchements, empilement après Restart) viennent du banc d'essai, qui simule Assetto Corsa. En jeu, ces problèmes n'ont pas été vus jusqu'ici. Ils peuvent venir de la façon dont le banc place les fenêtres ou lit l'échelle. Les constats sur le contenu, les couleurs, la hiérarchie et les messages manquants ne dépendent pas de la position et restent valables.

Le style noir et rouge colle bien à ACC et Assetto Corsa EVO. Il paraît « triste » parce que toutes les fenêtres ont le même poids : même fond, même liseré, titres gris pâles, beaucoup de vide. Rien ne signale ce qui est urgent.

Les 5 priorités :

1. **Réparer la disposition à 167 %.** Le panneau de stand affiche ses valeurs (P6, +0.7, L3, BOX) au-delà du bord droit de l'écran. On ne voit que les libellés. « Championship » déborde aussi, de 181 px.
2. **Recentrer et alléger l'alerte.** Elle est décalée de 187 px à droite. Elle masque la pénalité en cours dans « Race control ». Et un simple avertissement y a le même poids qu'une pénalité.
3. **Annoncer les états muets :** drive-through purgé, arrêt obligatoire manqué (« MISSED » sans conséquence affichée), fin de course et fin de séance.
4. **Mettre « BOX » là où on l'attend.** Il doit apparaître dans la fenêtre « Pit stop », en grand, tant que l'arrêt reste à faire.
5. **Donner une hiérarchie visuelle.** Prévoir trois niveaux (information, avertissement, pénalité) avec une couleur, une taille et une durée chacun, et supprimer le vide dans les fenêtres.

Les maquettes de la section « Direction visuelle » montrent ces corrections appliquées.

## Méthode

Audit fait sur le banc d'essai (localhost:4173), discipline Touring, saison Super Touring 1998, Silverstone, écran simulé de 1920 × 1080, échelle par défaut des fenêtres (167 %). Le pilote scripté conduit : il commet exprès une faute de chaque type. Chaque fenêtre a été relevée toutes les 100 ms pour mesurer ce qu'elle affiche, quand et combien de temps. Les captures sont prises à la taille réelle de l'écran de jeu.

| Séance | Réglages | Ce qui a été vu |
| --- | --- | --- |
| 4. Race | 5 tours puis 10 tours, ×5 à ×10 | Feux, départ anticipé, drive-through, limites de piste 1 à 3 puis +5 s, arrêt obligatoire ouvert puis manqué, voie des stands, excès de vitesse dans la voie, fin de course |
| 2. One-lap qualifying | 10 min, ×10 | Bannière de séance, tour de lancement, tour lancé, temps final, fin de séance |
| 1. Qualifying | 10 min, ×10 | Meilleur tour, place, écart à la pole |
| Settings | Échelle globale 167 % puis 100 % | Curseurs, disposition par défaut |

Pas encore vu : un tour lancé invalide en qualification sur un tour (le pilote scripté ne sort pas de la piste pendant ce tour), et la conduite au clavier. Les autres disciplines viendront dans un second temps.

## Constats transverses

Le problème principal est la place des fenêtres. Leur contenu vient ensuite. Toutes les fenêtres sont positionnées pour une échelle de 100 %, alors que l'échelle par défaut est de 167 %.

> Mesuré sur le banc d'essai uniquement : à revérifier dans Assetto Corsa avec CSP, à 167 % et en 1920 × 1080, avant de corriger le code. Si le jeu place bien les fenêtres, le problème est dans le banc, pas dans Pit Box.

### Disposition à l'écran

| Fenêtre | Position | Largeur à 167 % | Bord droit | Effet en jeu |
| --- | --- | --- | --- | --- |
| Pit board | 1660, 560 | 367 px | 2027 px | Valeurs et « BOX » hors écran (107 px coupés) |
| Championship | 1550, 200 | 551 px | 2101 px | Colonne des points hors écran (181 px coupés), barre rouge de CSP par-dessus |
| Alert | 680, 230 | 935 px | 1615 px | Centre à 1147 px au lieu de 960, couvre Race control et Championship |
| Race control | 750, 40 | 701 px | 1451 px | Pas centrée, 250 px de haut avec souvent une seule ligne |
| Pace | 750, 720 | 701 px | 1451 px | 437 px de haut, couvre la route au milieu de l'écran dans la voie des stands |
| Pit stop | 40, 900 | 551 px | 591 px | Couvre l'affichage de vitesse et de position du jeu en bas à gauche |

&#91;image: Écran entier au départ : l'alerte couvre Race control et Championship\]

*L'alerte « Drive-through: jump start » couvre Race control et Championship. Championship déborde à droite.*

&#91;image: Pit board tel qu'on le voit en jeu\]

&#91;image: Pit board : la partie hors écran\]

*En haut, ce que voit le pilote : seulement les libellés. En bas, la même fenêtre décalée pour montrer ce qui est hors écran : P6, +0.7, -0.2, L3 et BOX. Le trait rouge vertical marque le bord de l'écran.*

À 100 %, tout tient à l'écran, mais les titres tombent à 10 px et les libellés à 13 px : c'est trop petit pour être lu d'un coup d'œil à 70 cm d'un écran 1080p. Il faut donc garder 167 % et ancrer les fenêtres au bord de l'écran dont elles sont proches, au lieu de positions absolues.

### Hiérarchie de l'information

- Toutes les fenêtres ont le même habillage : fond presque noir à 86 % d'opacité, liseré rouge de 5 px à gauche, titre en capitales gris (#86868F). Le rouge, couleur de la marque, sert aussi de décor partout. Il ne signale donc plus rien.
- Le gris des heures dans « Race control » (#4A4A55 sur #08080C) a un contraste d'environ 2:1, sous le minimum lisible de 4,5:1. Les anciens messages et les titres (#86868F, 5,5:1) restent lisibles, mais sans marge sur un fond de piste clair vu à travers la fenêtre.
- Les étiquettes d'état sont bien pensées (LIMITS 0/3 puis 3/3, OPEN, MISSED, NO PENALTY, DRIVE-THROUGH) mais trop petites : environ 17 px dans une fenêtre de 700 px. C'est pourtant l'information la plus utile.
- Beaucoup de vide : « Race control » réserve 3 lignes et une ligne de pied même quand il n'y a qu'un message, et « Pace » laisse un grand bloc vide entre la jauge et le message.

### Couleurs et sens

Les couleurs suivent une logique (vert sous la limite, rouge au-dessus, jaune pour une fenêtre ouverte) mais elle n'est pas appliquée partout :

- l'alerte est toujours rouge, qu'il s'agisse d'un avertissement 1 sur 3 ou d'une pénalité ;
- « +5 S AT THE FINISH » est en orange dans « Race control » et « Track limits: +5 s » en rouge dans l'alerte ;
- « Pit board » a un liseré rouge en haut au lieu d'à gauche, seule exception à la règle des autres fenêtres.

### Typographie

Deux polices : Segoe UI pour le texte, Consolas pour les chiffres. Les grands chiffres de « Pit board », « Qualifying » et « Pace » se lisent très bien. Le Consolas en petit corps pour les heures est en revanche le texte le moins lisible de l'interface. Les messages longs passent sur deux lignes au milieu d'un mot dans l'alerte (« drive-through / at the exit »).

### Timing

| Message | Où | Durée mesurée (temps de jeu) |
| --- | --- | --- |
| Alerte (pénalité ou avertissement) | Centre | 5 s |
| Panneau de stand | Droite | 10 s après la ligne, valeurs mises à jour en direct |
| Bannière jaune « Pit Box » (qualification) | Haut | 6 à 7 s |
| Fenêtre d'arrêt ouverte | Race control seulement | Reste dans l'historique |

5 s pour une pénalité, c'est court quand on est en bagarre. Ce n'est pas grave si « Race control » garde l'information visible, mais aujourd'hui l'alerte la cache pendant ces 5 s.

## Fenêtre par fenêtre

### Race control

Bonne idée de fond : un journal de course, le plus récent en haut et surligné, avec en pied l'état des pénalités (NO PENALTY, DRIVE-THROUGH, +5 S AT THE FINISH) et en haut à droite le compteur LIMITS x/3.

- Le pied n'est pas fiable : après l'excès de vitesse dans la voie, il affiche « +5 S AT THE FINISH » et oublie le drive-through à purger.
- Le compteur LIMITS passe de gris à jaune à 3/3, puis rouge à la pénalité : bonne gradation, mais trop petite pour être vue en roulant.
- Les messages longs passent à la ligne (« Speeding in the pit lane: drive-through at / the exit »).
- 250 px de haut pour souvent une ligne utile.

### Alert

Le bon réflexe de jeu vidéo : un message au centre, gros, quelques secondes.

- Décalée de 187 px à droite, largeur fixe de 935 px même pour un message de quatre mots.
- Elle recouvre le pied de « Race control », donc la ligne « +5 S AT THE FINISH » au moment précis où elle apparaît.
- Utilisée aussi pour « Track limits: warning 1 of 3 » et 2 of 3, avec le même rouge qu'une pénalité : le pilote ne sait plus ce qui est grave.
- Elle répète mot pour mot la ligne de « Race control » et, dans la voie, le message de « Pace » : trois fois la même phrase à l'écran.

&#91;image: Alerte +5 s qui masque le pied de Race control\]

*L'alerte « Track limits: +5 s » cache la ligne « +5 S AT THE FINISH » de Race control.*

### Pit board

Le meilleur design de la série : quatre libellés, de grandes valeurs en chiffres fixes, « BOX » en jaune. C'est le langage d'un vrai panneau de stand.

- À 167 %, les valeurs et « BOX » sont hors écran : le pilote ne voit que POS, AHEAD, BEHIND, TO GO.
- « TO GO L3 » est ambigu : tours restants de course ou de fenêtre d'arrêt ?
- AHEAD +0.7 et BEHIND -0.2 : les deux signes demandent un temps de réflexion pour savoir qui gagne du terrain. Une flèche ou une couleur (vert = je me rapproche) se lit plus vite.
- Mises à jour en continu pendant les 10 s d'affichage : les chiffres défilent, alors qu'un panneau de stand se lit figé.

### Pit stop (Mandatory stop)

Une barre de course avec la fenêtre d'arrêt en jaune et un curseur blanc pour la position actuelle, une étiquette d'état (NOT YET, OPEN, MISSED).

- La barre n'a aucune légende : ni 15 % ni 70 %, ni tours. On ne sait pas combien de tours il reste pour rentrer.
- « BOX » n'apparaît pas ici, contrairement au plan de test : il est dans « Pit board », et seulement 10 s par tour.
- « MISSED » s'affiche sans aucun message ni pénalité annoncée. Le pied de « Race control » reste à NO PENALTY.
- Elle masque l'affichage de vitesse et de position en bas à gauche.

&#91;image: Fenêtre Mandatory stop, état OPEN\]

*Fenêtre ouverte : pas de BOX, pas de repères de tours sur la barre. L'affichage de vitesse du jeu passe dessous.*

### Pace (voie des stands)

Très lisible : la vitesse en très grands chiffres, verte sous la limite et rouge au-dessus, « limit 80 km/h » à droite.

- La jauge est trompeuse : la zone verte va de 0 à la limite et le curseur blanc est la vitesse. À 78 km/h, le curseur est juste avant la fin du vert, ce qui ressemble à « presque trop vite » sans l'être. Le curseur ne change pas de couleur.
- 701 × 437 px au milieu-bas de l'écran, avec un grand bloc vide : la fenêtre cache la voie des stands et les garages au moment où on cherche son stand.
- « Pit lane: 80 km/h at most » répète « limit 80 km/h ».

&#91;image: Fenêtre Pace dans la voie des stands\]

*Pace couvre le milieu bas de l'écran pendant le drive-through ; la zone verte est la plage autorisée, le trait blanc la vitesse.*

### Qualifying

Clair et bien hiérarchisé : type de qualification en étiquette jaune, meilleur tour en grand, place, écart à la pole en jaune.

- Il manque ce qui aide pendant le tour : temps de séance restant, état du tour (lancement, lancé, invalide), écart en direct.
- « P2 » sans « sur 8 ».
- En qualification sur un tour, la place reste « - » jusqu'à la fin de la séance, et la fin n'est jamais annoncée.
- Le titre « ONE-LAP QUALIFYING » et l'étiquette « ONE FLYING LAP » disent deux fois la même chose.

### Championship

Lisible, avec « You » surligné et les gains ou pertes de places en vert et rouge.

- La colonne des points est hors écran à 167 %.
- « IF IT ENDED NOW » en gris très sombre, à peine visible, alors que c'est ce qui donne son sens au tableau.
- Affichée aussi en qualification, où « si ça s'arrêtait maintenant » ne veut rien dire : il n'y a pas encore de résultat de course.

### Bannière « Pit Box » (qualification)

Le ton est bon et direct (« Your flying lap: no second chance »). « You can leave » est vague : quitter la piste, ou la séance ? La bannière est petite et grise : en jeu, c'est celle de CSP, qui n'est pas à modifier.

### Settings et Pit Box Referee

Ce sont des fenêtres CSP standard : elles n'ont pas à suivre le style Pit Box. Dans Settings, les curseurs commencent après chaque libellé, donc ils n'ont pas la même longueur et les poignées à 100 % ne sont pas alignées. Le changement d'échelle est net, sans flou. L'échelle globale par défaut de 167 % surprend : 100 % devrait être la taille recommandée.

## Comprendre le règlement en roulant

Un pilote comprend chaque règle au moment où elle s'applique, mais rarement ce qui l'attend ensuite. Le test pour chaque règle : en un coup d'œil de moins d'une seconde, sait-il ce qui s'est passé, ce qu'il doit faire, et ce que ça lui coûte ?

| Règle | Ce qui s'est passé | Quoi faire | Ce que ça coûte | Verdict |
| --- | --- | --- | --- | --- |
| Départ anticipé | Oui (alerte + Race control) | Non : rien ne dit « rentre au stand avant N tours » | Oui (DRIVE-THROUGH en pied) | Partiel |
| Drive-through purgé | Non : aucun message, le pied repasse à NO PENALTY | — | — | Manquant |
| Limites de piste 1 à 3 | Oui | Oui (implicite) | Oui (LIMITS x/3), mais trop petit | Bon |
| Limites de piste, +5 s | Oui | — | Oui, mais le pied « +5 S AT THE FINISH » est masqué par l'alerte pendant 5 s | Bon, à dégager |
| Vitesse dans la voie | Oui (vitesse rouge) | Oui (limite affichée) | Oui (alerte + Pace + Race control) | Bon, trop répété |
| Arrêt obligatoire, fenêtre ouverte | Oui (OPEN + Race control) | Partiel : « BOX » seulement 10 s par tour et hors écran | Non : rien ne dit ce qui arrive si on ne s'arrête pas | Partiel |
| Arrêt obligatoire manqué | À peine (MISSED, petite étiquette) | — | Non : aucune pénalité annoncée | Manquant |
| Fin de course | Non : aucune fenêtre Pit Box ne l'annonce | — | Non : pénalités appliquées et points non résumés | Manquant |
| Qualification sur un tour | Oui (bannière à chaque étape) | Oui | Oui (« no second chance ») | Bon |
| Qualification classique | Oui (BEST LAP COUNTS) | Oui | Oui (place, écart à la pole) | Bon |

La règle de rédaction qui ressort : chaque message de pénalité doit dire l'action et l'échéance, pas seulement la sanction. Par exemple « Drive-through · rentre d'ici N tours » (N selon le règlement de la saison) au lieu de « Drive-through: jump start », puis « Drive-through purgé » quand c'est fait.

## GT — endurance

Le départ lancé et la voiture de sécurité sont bien guidés, mais le relais de pilote, règle propre à l'endurance, n'est presque jamais lisible. Testé à Monza, course de 8 tours, pilote scripté, ×5 à ×30, avec un appel manuel de la voiture de sécurité. Règlement : départ lancé, départ anticipé « Graduated », 2 arrêts obligatoires entre 0 et 30 min avec changement de pilote, relais de 10,7 min au plus, équipages de 3.

### Ce qui marche

- Le tour de formation : « Formation lap: hold your place, green on the line », et une fenêtre « Pace » avec la vitesse cible (90 km/h) et l'écart à la voiture de devant (15 m). La plage à tenir est dessinée comme une bande et le curseur montre où on est : c'est la meilleure jauge de l'app.
- L'alerte change de couleur selon le message : jaune pour le tour de formation, la voiture de sécurité et le temps de conduite, rouge pour les pénalités. Le système à trois niveaux proposé plus haut existe donc déjà en partie. Il manque surtout aux avertissements de limites de piste, qui restent rouges.
- La voiture de sécurité : alerte, ligne dans Race control, Pace qui passe en « SAFETY CAR » avec la vitesse et l'écart, puis « You lead: hold 90 km/h » quand on est en tête.

&#91;image: Tour de formation GT\]

*Tour de formation : alerte jaune, Pace avec la plage de vitesse et l'écart à la voiture de devant.*

&#91;image: Voiture de sécurité GT\]

*Voiture de sécurité : même logique, en jaune. Rien ne dit que les stands restent ouverts, alors que le règlement le permet.*

### Ce qui manque ou se perd

| Moment | Constat | Gravité |
| --- | --- | --- |
| Passage au vert (3:56) | Trois messages en même temps : Green flag, départ anticipé, fenêtre d'arrêt ouverte. L'alerte « Green flag » est remplacée aussitôt : le pilote ne la voit jamais. | Haute |
| Départ anticipé | « Jump start: time added at the finish » sans dire combien. Le pied de Race control reste à NO PENALTY, et la ligne sort de la liste dès trois messages plus tard : la pénalité disparaît de l'écran. | Haute |
| Changement de pilote (14:25) | Le message « Ctrl+H: hand over to Teammate 1 » n'apparaît dans aucune fenêtre : il arrive en même temps que « Driving time » et l'alerte ne garde que le dernier. Le pilote repart sans changer (driver\_changed=false). | Haute |
| Temps de conduite | Aucune fenêtre n'affiche le temps de relais restant. Seule alerte : « Driving time: box within two laps », déclenchée une fois en piste et une fois… dans la voie des stands. Les deux relais du joueur ont duré 14,3 et 13,5 min pour un maximum de 10,7 min, sans aucun autre message. | Haute |
| Fenêtre d'arrêt | « from 0:00 to 30:00 · 0/2 made » dans une course qui dure 28 min : la barre ne correspond pas à la course. Rien ne dit qu'il faut changer de pilote. | Moyenne |
| Arrêt sans changement de pilote | Compté « 1/2 made » alors que le règlement demande un changement de pilote. À vérifier côté règles. | À vérifier |
| Fin de course | Terminée avec 1 arrêt sur 2 : la fenêtre reste « OPEN », pas de MISSED. Le pied affiche « +5 S AT THE FINISH » mais oublie le drive-through et le temps du départ anticipé. | Haute |
| Panneau de stand | Pendant la voiture de sécurité, il s'ouvre vide au passage de la ligne. | Faible |

&#91;image: Passage au vert GT\]

*À 3:56 : l'alerte affiche déjà le départ anticipé, « Green flag » n'est resté que dans Race control. Le pied indique NO PENALTY.*

Le problème de fond : dans l'alerte de Pit Box, le dernier message arrive et efface le précédent (test fait avec l'option du banc « a new banner replaces the one shown » ; l'option « banners queue » reste à essayer). En endurance, plusieurs messages tombent souvent ensemble. Il faut une file d'attente avec priorité (pénalité > obligation > information), et une fenêtre « Stint » permanente : temps de relais restant, pilote suivant, « Ctrl+H » en grand une fois arrêté au stand.

## Grand Prix — 1991 comparé à 2021

Les règles suivent bien l'époque, mais les fenêtres sont identiques en 1991 et en 2021, et quelques détails cassent l'immersion. Testé à Imola : course de 6 tours et deux séances de qualification en 1991, course de 6 tours en 2021, pilote scripté.

### Ce que le règlement de chaque époque change déjà à l'écran

|  | 1991 | 2021 |
| --- | --- | --- |
| Règles du banc | Départ anticipé en drive-through, limites de piste, ravitaillement interdit | Départ anticipé « Graduated », limites de piste, vitesse dans la voie, ravitaillement interdit, deux gommes sèches, DRS dès le tour 3, voiture de sécurité |
| Voie des stands | Pas de fenêtre Pace : pas de limite, comme à l'époque | Pace et sanction pour excès de vitesse |
| Pied de Race control | NO PENALTY ou la sanction | « 2ND COMPOUND DUE » tant que la deuxième gomme n'est pas montée : très bonne idée, à généraliser |
| Message propre à l'époque | « Refuelling is banned: fuel put back » au stand | « Two dry compounds: done » |

### Constats

| Constat | Saison | Gravité |
| --- | --- | --- |
| « You lead: hold 90 km/h » affiché sous voiture de sécurité alors que le panneau de stand indique P8. | 2021 | Haute : information fausse |
| « Two dry compounds: done » n'apparaît pas dans l'alerte : il tombe en même temps que le message sur le ravitaillement. Le problème des messages perdus vu en GT revient, et l'option du banc « banners queue » ne change rien à l'alerte de Pit Box. | 2021 | Haute |
| Le temps ajouté pour départ anticipé n'est ni chiffré ni repris dans le pied, qui affiche « 2ND COMPOUND DUE » puis « +5 S AT THE FINISH ». Le pied sait afficher deux sanctions à la fois (vu : « DRIVE-THROUGH » et « +10 S AT THE FINISH »), mais il oublie celle-ci. | 2021 | Haute |
| Aucune fenêtre ne parle du DRS (autorisé ou non, à moins de 1 s ou non). | 2021 | Moyenne |
| Course finie sous voiture de sécurité sans aucun message de fin. | 2021 | Moyenne |
| Deuxième séance de qualification : « YOUR BEST » repart à zéro, le 1:31.800 (P4) de la première séance n'est plus visible. En 1991, la grille prend le meilleur temps des deux séances : le pilote doit voir le temps à battre. | 1991 | Haute |
| Le championnat projette des points pour les 8 places (+3 à +15). En 1991, seuls les 6 premiers marquent (10, 6, 4, 3, 2, 1). À vérifier : barème de la saison ou données de test du banc ? | 1991 | À vérifier |
| Limites de piste avec avertissements puis +5 s, et drive-through pour départ anticipé : ce sont des sanctions modernes, que la F1 de 1991 n'appliquait pas sous cette forme. Choix de jeu possible, mais à assumer si l'immersion d'époque est le but. | 1991 | À décider |

### Pistes pour un style d'époque (lot ultérieur)

- **1991** : panneau de stand façon vrai panneau (lettres blanches sur fond noir, position, écart en secondes et dixièmes, tours restants), pas d'écart en direct dans le cockpit. Race control réduit au drapeau et au texte du directeur de course, sans compteur de limites de piste.
- **2021** : écarts en direct, état DRS, gommes utilisées, comme aujourd'hui avec le nouveau style.
- Une première exploration 1991 est sur le canevas, en bas : [Exploration — Grand Prix 1991](maquettes/html/Era1991.html). Elle montre un panneau tenu au-dessus du muret, un communiqué tapé à la machine et un drapeau de commissaire.

## Cas du plan joués au clavier

Le banc se pilote bien au clavier, et la plupart des cas restants du plan passent. Ce qui coince : l'annonce tardive du tour invalide, la perte des positions après Restart, et l'entrée au stand, que je n'ai pas réussi à viser par script. Super Touring 1998, Silverstone.

| Scénario | Cas | Résultat |
| --- | --- | --- |
| 1 | Piloter au clavier, déplacer une fenêtre, pause, ×5 | ✅ La voiture répond, la fenêtre suit la souris et reste où on la lâche. Après Restart, le banc reste en pause s'il l'était : il faut relancer avec Play. |
| 3 | Sortie de piste pendant le tour lancé | ✅ « Your lap is invalid: no time. You can leave the session » et « Lap invalid: no time » en rouge dans Qualifying. Mais l'annonce arrive à la fin du tour, 65 s après la sortie : le pilote finit le tour à fond sans savoir qu'il est perdu. Il faut un état « INVALID » dès la sortie. |
| 3 | Tour de lancement | À vérifier : sortie du stand à 101,6 km/h en qualification, sans aucun message, alors que la limite de la voie s'applique en course. |
| 6 | Curseur global à 150 % | ✅ Toutes les fenêtres changent de taille, nettes. |
| 6 | Curseur d'une seule fenêtre (Qualifying à 130 %) | ✅ Seule celle-ci change. |
| 6 | Deux fenêtres déplacées, puis Restart | ✅ Elles restent en place si aucun réglage n'a changé. ❌ Si on change un réglage (ici le nombre de tours) puis Restart, elles repartent en 0,0, et y restent après rechargement de la page. 5 fois sur 5. |
| 6 | Load the default layout | ✅ Les positions reviennent. Les tailles réglées (150 %, 130 %) restent : à préciser dans le libellé, ou à remettre aussi à zéro. |
| 2 | Entrer au stand avec le limiteur pendant la fenêtre d'arrêt | Non joué jusqu'au bout. Par script, je n'ai visé l'entrée de la voie qu'une fois sur trois, et sans limiteur : drive-through pour excès de vitesse, compté « servi » au même passage (à vérifier). Les deux autres essais sont sortis de la piste et ont coûté 2 × +5 s. À jouer à la main, ou à faciliter dans le banc. |

## Direction visuelle proposée

On garde le noir et le rouge d'ACC et d'Assetto Corsa EVO. Le rouge ne sert plus qu'à la marque et aux pénalités, et une couleur par niveau de message donne le rythme. Les maquettes sont sur ce canevas : [Maquettes fenêtres Pit Box — Super Touring 1998](maquettes/html/Main.html). On y trouve deux planches : un écran de course complet au tour 5/10, et un kit des états de chaque fenêtre.

&#91;image: Maquette : écran de course au tour 5/10\]

*Maquette de l'écran de course : même situation que les captures (+5 s, arrêt à faire), tout tient à l'écran et rien ne se chevauche.*

| Élément | Aujourd'hui | Proposé |
| --- | --- | --- |
| Cadre | Liseré rouge vertical de 5 px, même fond partout | En-tête de 44 px plus clair (#17181E), marque rouge en biseau à gauche du titre, corps #0B0C10 à 92 % |
| Titres | Gris #86868F, 17 px | Blanc cassé, Barlow Condensed 22 px, espacés |
| Niveaux | Rouge pour tout | INFO bleu #4CA8FF · WARNING ambre #FFB81C · PENALTY rouge #E1251B · CLEARED vert #2FD47A, en étiquettes pleines |
| Chiffres | Consolas | Barlow Condensed gras, chiffres à chasse fixe |
| Alerte | Largeur fixe 935 px, décalée | Largeur du texte, centrée, barre de couleur du niveau en haut, durée selon le niveau (3, 4 ou 6 s) |
| Race control | Hauteur fixe, pied à une valeur | Hauteur selon les messages, pied « PENDING » qui liste toutes les sanctions et obligations en cours |
| Pit stop | Barre sans repères | « BOX within 3 laps » en grand, repères Lap 2 / Lap 7 et « You · lap 5 » sur la barre, états NOT YET, LAST LAP, DONE, MISSED |
| Pace | Grand panneau au centre, jauge ambiguë | Panneau compact, barre = vitesse, trait blanc = limite, tout le cadre passe au rouge au-dessus de la limite |

Les textes entre crochets dans les maquettes (\[N\] tours, \[PENALTY\], \[PTS\]) dépendent du règlement de chaque saison : ils ne sont pas inventés. Les maquettes restent en anglais comme l'app ; si une version française est prévue, les libellés condensés laissent de la marge pour des mots plus longs.

## Bugs et écarts au plan de test

| Constat | Reproduit | Gravité |
| --- | --- | --- |
| Après Restart avec un réglage changé (séance, nombre de tours, vitesse), toutes les fenêtres Pit Box s'empilent en 0,0, en haut à gauche. « Load the default layout » les remet en place. | 4 fois sur 4, sur le banc | Haute si ça arrive aussi en jeu, sinon bug du banc. Contredit le scénario 6 (« elles sont restées où on les a mises ») |
| Valeurs de « Pit board » et points de « Championship » hors écran à l'échelle par défaut | Toujours, sur le banc (à confirmer en jeu) | Haute |
| « BOX » absent de « Pit stop » ; il est dans « Pit board » (scénario 2, étape 5 du plan) | Toujours | Moyenne : le plan ou le code est à aligner |
| Le pied de « Race control » n'affiche que « +5 S AT THE FINISH » alors qu'un drive-through est aussi à purger | 1 fois | Moyenne |
| Arrêt obligatoire manqué : pied toujours à NO PENALTY | 2 fois | Moyenne : soit la pénalité manque, soit son affichage |
| Le serveur du banc s'est arrêté au tour 4/5 (7:18), au moment de « Track limits: warning 3 of 3 ». Pas reproduit à la course suivante. | 1 fois sur 2 | À surveiller : regarder la sortie de `npm run referee:live` |
| Plan de test : scénario 2 écrit « session 4. Race » mais la liste propose aussi « 3. Sprint race » ; le week-end compte 4 séances | — | Faible : préciser dans le plan |

&#91;image: Fenêtres empilées en haut à gauche après Restart\]

*Après Restart : Mandatory stop, Championship et Race control empilées en 0,0 pendant les feux.*

Le pilote scripté commet aussi un départ anticipé à chaque course : utile pour le scénario 2, mais il faut le savoir pour ne pas le prendre pour un bug.

## Plan d'action

Par ordre d'impact sur le pilote, du plus utile au moins urgent.

- [ ] Ancrer chaque fenêtre à son bord d'écran et la garder entièrement visible, quelle que soit l'échelle (corrige Pit board et Championship).
- [ ] Garder les positions après Restart (bug du 0,0).
- [ ] Centrer l'alerte sur l'écran, lui donner la largeur de son texte, la placer sous « Race control » sans la recouvrir.
- [ ] Trois niveaux de message : information (blanc, pas d'alerte), avertissement (jaune, alerte courte), pénalité (rouge, alerte longue). Les avertissements de limites de piste passent en jaune.
- [ ] Ne dire chaque message qu'une fois à la fois : l'alerte au centre, puis la ligne reste dans « Race control ».
- [ ] Annoncer : drive-through purgé, arrêt obligatoire manqué et sa sanction, fin de course avec pénalités appliquées, fin de séance de qualification avec la place.
- [ ] « Pit stop » : « BOX » en grand tant que l'arrêt est à faire et la fenêtre ouverte, tours restants dans la fenêtre en chiffres, repères sur la barre.
- [ ] « Pace » : réduire de moitié et monter au-dessus de l'horizon ; curseur qui change de couleur au-delà de la limite.
- [ ] « Race control » : hauteur selon le nombre de messages, pied des pénalités qui liste tout ce qui est en attente, heures plus contrastées.
- [ ] « Qualifying » : temps de séance restant, état du tour (lancement, lancé, invalide), « P2 / 8 ».
- [ ] Masquer « Championship » en qualification, ou afficher « classement actuel ».
- [ ] Style : réserver le rouge aux pénalités et à l'accent de marque, titres plus clairs, en-tête de fenêtre légèrement plus clair que le corps (voir maquettes).
- [ ] Alertes en file d'attente avec priorité (pénalité > obligation > information) : plus aucun message perdu quand plusieurs tombent ensemble (GT : Green flag, Ctrl+H).
- [ ] Fenêtre « Stint » en endurance : temps de relais restant, pilote suivant, « Ctrl+H » en grand une fois au stand, et un message quand le relais dépasse le maximum.
- [ ] Fenêtre d'arrêt basée sur la durée réelle de la course, avec « changement de pilote obligatoire » quand la règle l'exige.

## Lots proposés

On corrige d'abord le fond, puis le style, puis l'immersion par époque. Chaque lot se vérifie sur le banc avant le suivant.

1. **Lot 0 — banc d'essai** : de quoi rejouer chaque cas à coup sûr.
2. **Lot 1 — correctifs de logique et de contenu** : rien ne change visuellement, mais plus aucune information n'est perdue ou fausse.
3. **Vérification en jeu** des problèmes de position (fenêtres hors écran, retour en 0,0) avant d'y toucher.
4. **Lot 2 — nouveau style** d'après les maquettes, une fois la question des polices tranchée.
5. **Lot 3 — immersion par époque et discipline** : thèmes, app Radio, HUD standard, moments TV.

### Lot 0 — demandes pour le banc

- [ ] Commande « rentrer au stand au prochain tour » pour la voiture du joueur (avec ou sans limiteur, avec ou sans arrêt).
- [ ] Déclencher une faute précise au moment voulu : avertissement de limites, +5 s, excès de vitesse, départ anticipé.
- [ ] Arrêt obligatoire effectué dans la fenêtre, pour voir l'état « fait ».
- [ ] Option « positions comme en jeu », pour savoir si le placement des fenêtres vient du banc ou de Pit Box.
- [ ] Comprendre pourquoi le serveur s'est arrêté deux fois.

### Lot 3 — à faire, avec maquettes

Décisions validées : ce que voit le pilote pendant qu'on roule, le style TV d'époque aux moments spectateur, trois niveaux d'aide pour les pneus, une app Radio séparée de Race control.

- [ ] Réglage « Immersion : Pilote / TV d'époque ».
- [ ] Maquettes TV années 90, sans logos ni marques : duel au passage de la ligne (carrés jaunes numérotés et écart), grille, classement de fin de qualification, résultat final.
- [ ] Famille « TV années 90 » déclinée par discipline : touring, endurance (tour de chronométrage), stock car (bandeau).
- [ ] Pneus en trois niveaux : d'époque (info par radio ou panneau seulement), aidé (témoin quand c'est important, par défaut), complet (app Assetto Corsa).
- [ ] App Radio : messages de l'équipe avec expéditeur, priorité et durée ; fréquence selon l'époque ; lecture à voix haute plus tard.
- [ ] HUD standard à redessiner par époque et discipline, par ordre d'impact : classement en course, écran de résultats, tableau de bord (vitesse, rapport, régime), feux et drapeaux, temps au tour, spotter, carburant et stratégie, carte, météo et dégâts.
- [ ] Grand Prix 1991 : panneau physique, communiqué du directeur de course, drapeaux de commissaires (première exploration sur le canevas).

## Vérification des correctifs (lot 0 et lot 1)

Sur le banc, presque tous les correctifs tiennent ; deux restent partiels (points 7 et 10) et la vérification a fait apparaître 4 nouveaux problèmes. Rejoué le 16 décembre 2026 avec les nouveaux boutons du banc : Super Touring 1998, GT endurance, Grand Prix 1991 et 2021. Rien n’est vérifié en jeu.

| # | Correctif | Résultat |
| --- | --- | --- |
| 1–2 | Box next lap, fautes à la demande | ✅ Tous les boutons marchent, y compris en pilotant. |
| 4 | Positions après Restart | ✅ Après « Load the default layout » une fois, les fenêtres restent en place quand on change un réglage puis Restart. |
| 5 | File d’alertes | ✅ Départ GT : « Jump start: +10 s at the finish », puis « Green flag » 4 s plus tard. Course ST : « Drive-through served » puis la nouvelle pénalité 2 s après. |
| 6 | Annonces manquantes | ✅ Drive-through purgé, arrêt manqué et sanction (« disqualified at the finish »), fin de course (« Race over: P1 on the road, disqualified »), fin de qualification (« Qualifying over: P4, 1:31.800 »). ⚠️ Rien en fin de qualification sur un tour quand le tour est invalide. |
| 7 | Tour invalide immédiat | ⚠️ Partiel : l’alerte « Lap invalid: no time this lap » arrive bien à la coupe, mais la fenêtre Qualifying affiche encore « Flying lap: no second chance » jusqu’à la fin du tour (76 s plus tard). |
| 8 | Pied de Race control | ✅ Toutes les sanctions en étiquettes : « DRIVE-THROUGH », « +5 S AT THE FINISH », « STOP 0/1 DUE », « JUMP START +10 S », « STINT … LEFT · NEXT ». Elles restent quand la liste défile. |
| 9 | Départ anticipé chiffré | ✅ « +10 s » en GT. |
| 10 | Fenêtre Pit stop | ✅ en Super Touring : « BOX · 4 LAPS LEFT » → 3 → 2 → « LAST LAP » → « MISSED ». ❌ en GT : voir nouveaux problèmes. |
| 11 | Relais en endurance | ✅ « STINT 0:09 LEFT · NEXT: TEAMMATE 1 », Ctrl+H → « Handed over to Teammate 1 », arrêt compté 1/2 avec changement de pilote, dépassement chiffré (« +40 S AT THE FINISH »). |
| 12 | « You lead » | ✅ « Nobody to follow on the track: hold 90 km/h » à la place, en P4. |
| 13 | Deux qualifications | ✅ GP 1991 : la 2e séance affiche « YOUR BEST · Q1 · 1:31.800 · P4 ». |
| 14b | Drive-through « servi » | ✅ « Drive-through served: jump start », puis le nouveau drive-through pour vitesse. |

### Nouveaux problèmes trouvés

| Problème | Où | Gravité |
| --- | --- | --- |
| Le championnat compte les points d’un pilote disqualifié : après « disqualified », « You » passe P2 avec +16 points. | Super Touring 1998 | Haute |
| La fenêtre d’arrêt annonce plus de tours qu’il n’en reste : « BOX · 11 LAPS LEFT » au tour 3 sur 9, puis « 8 LAPS LEFT » au tour 4. Elle compte sur 12 min alors que la course finit avant. | GT endurance, 8 tours | Haute |
| Le relais semble compter le tour de formation : « Driving time: box within two laps » pendant le tour de formation, et « STINT 0:09 LEFT » au drapeau vert. À vérifier : peut venir des relais raccourcis par le banc pour une course de 8 tours. | GT endurance | Moyenne |
| Un drive-through jamais purgé reste « DRIVE-THROUGH » dans le pied après l’arrivée, sans dire ce qu’il devient (temps ajouté ? disqualification ?). Ici masqué par la disqualification : à rejouer avec l’arrêt fait. | Super Touring 1998 | Moyenne |
