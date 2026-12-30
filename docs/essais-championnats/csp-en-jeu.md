# Le CSP en jeu — ce que fait vraiment chaque appel

Ce que l'app Pit Box (`src-tauri/resources/csp/pitbox_referee/`) a appris en
jeu de l'API du CSP et du jeu lui-même, là où la documentation du SDK
(`extension/internal/lua-sdk/ac_apps/lib.lua`) ne suffit pas ou se trompe.
Le banc (`npm run test:lua`) ne prouve que les décisions de l'app : ce que le
jeu en fait ne se voit qu'ici. **À lire avant d'appeler une fonction de
`physics` qu'on n'a jamais vue marcher**, et à compléter après chaque essai.

Chaque entrée : ce que dit le SDK, ce qu'on a vu, l'essai (date, numéro
d'essai de la qualification sur un tour, `E0ter`), et la règle qu'on en tire.
Confiance : ✅ vu marcher, ❌ vu échouer, ❓ à revérifier — un doute sur la
cause.

**Piège de méthode** : certaines voitures (les VRC, entre autres) demandent
de mettre le contact et de lancer le moteur à la main, chacun par sa touche.
Sans ces touches attribuées, la voiture du joueur ne part pas — ce qui
ressemble trait pour trait à une commande bloquée par l'app. Les essais 2 à 5
du 2026-12-10 ont été passés ainsi : ce qu'ils disent du joueur est ❓.
L'autopilote, lui, démarre le moteur de lui-même.

## Rejouer un appel à la main

La fenêtre de test (version de dev de Pit Box, le mode test du README) a ses
boutons d'essai : chacun fait l'appel tel quel, rien d'autre —
`setCarNoInput` mis et levé, `lockUserControlsFor(10)` puis `(0)`,
`setAINoInput` sur la voiture 1, mis et levé. Pour un ❓ : n'importe quelle
séance, contact et démarreur attribués, et l'on note ce que fait la voiture
après chaque bouton.

## Retenir et relâcher une voiture

| Appel | Vu en jeu | Confiance | Règle |
| --- | --- | --- | --- |
| `physics.setAINoInput(i, true)` | l'IA reste garée à son stand (essais 2 et 3) | ✅ | garer une IA qui ne doit plus rouler |
| `physics.setAINoInput(i, false)` | l'IA garée ne repart jamais, ni de son stand (essai 2) ni du départ du hotlap (essai 1). Rejoué au bouton (2026-12-10, voitures VRC) : relâchée, l'IA tourne le volant et accélère moteur, mais n'avance pas, comme si elle ne passait pas de vitesse ; pareil avec une voiture Kunos, le même jour : ce n'est pas la voiture | ❌ | ne jamais garer par `setAINoInput` une IA qu'on veut relâcher : la retenir et la relâcher par `setAITimeToStart` |
| `physics.setAITimeToStart(i, 1e6)` | l'IA attend à son stand en début de séance (essais 4 et 5) | ✅ | la façon de faire attendre une IA |
| `physics.setAITimeToStart(i, 0)` + `physics.setAILapsToComplete(i, 3)` | l'IA sort de son stand et roule (essais 4 et 5) | ✅ | la façon de la relâcher |
| `physics.setCarNoInput(true)` | rejoué au bouton (2026-12-10, contact attribué) : la voiture freine jusqu'à l'arrêt et passe au point mort — pas toujours ; vaut aussi sous autopilote | ✅ | arrête la voiture du joueur ; `false` lui rend la main (rejoué le même jour) |
| `physics.lockUserControlsFor(10)` puis `(0)` | rejoué au bouton (2026-12-10, contact attribué) : la voiture freine, s'arrête et passe au point mort ; `(0)` rend la main aussitôt, autopilote compris | ✅ | bloquer le joueur puis le relâcher marche : l'échec de l'essai 3 venait du contact non attribué. `1e6` n'a pas été rejoué |
| `physics.lockUserControlsFor(0.5)` renouvelé à chaque image | joueur immobile une fois le renouvellement arrêté (essai 4) | ❓ | sans doute le contact, comme l'essai 3 ; pas rejoué |

| `physics.setAITopSpeed(i, 1000)` pour relâcher une IA | après une voiture de sécurité, des IA semblaient encore rouler très lentement (Imola, saison 2026) ; seules les voitures de la file étaient relâchées | ❓ | relâcher toutes les IA, à `1e9`, la valeur que donne le SDK pour « sans limite » ; à revérifier en jeu |
| `physics.setCarPenalty(…)` | le jeu affiche sa propre bannière par-dessus les fenêtres de Pit Box (même essai) | ✅ | ne pas l'appeler : Pit Box juge seul la pénalité purgée |

## Déplacer une voiture

| Appel | Vu en jeu | Confiance | Règle |
| --- | --- | --- | --- |
| `physics.teleportCarTo(i, ac.SpawnSet.Pits)` | le joueur comme une IA reviennent à leur stand, à chaque fois (essais 1 à 5) | ✅ | le moyen sûr de sortir une voiture de la piste |
| `physics.teleportCarTo(0, ac.SpawnSet.HotlapStart)` | la voiture du joueur atterrit dans la voie des stands (essai 2) ; le mode Revenant du CSP note des coordonnées absurdes sur certains circuits | ❌ | ne pas s'en servir |
| `physics.teleportCarTo(i, ac.SpawnSet.HotlapStart)` pour une IA | posée là, elle ne roule jamais, et les IA s'y empilent (essai 1) | ❌ | ne pas s'en servir |
| Le point `HOTLAP_START` d'Anglesey | il est après la ligne : un tour entier avant le tour lancé (essai 1) | ✅ | un départ de hotlap n'est pas un départ de tour lancé |

## Ce qui invalide un tour

| Appel ou fait | Vu en jeu | Confiance | Règle |
| --- | --- | --- | --- |
| `physics.disableCarCollisions(i, true)` | le SDK dit qu'il invalide le tour en cours : le journal note une coupe à l'instant même (essais 1 à 5) | ✅ | ne l'appeler que sur un tour qui ne compte pas |
| `physics.setCarAutopilot(true)` | invalide le tour où il s'active (SDK) ; démarre le moteur seul, mais coupe des virages : tours lancés invalides (essais 1 et 5) | ✅ | un essai à l'autopilote ne prouve rien d'un temps |

Les collisions coupées, les IA continuent de se voir : elles s'évitent et se
décalent pour doubler (essai 5). Le journal de l'essai 5 ne note aucun
contact entre deux voitures, seulement des touches de murs.

## Ce que fait le jeu sans qu'on lui demande

- **Quitter une séance avant la fin de son chrono, c'est la faire simuler**
  (essai 5) : le jeu remplit le temps qui reste de tours d'IA, copies du
  dernier tour à quelques millisecondes près, le même décalage sur les trois
  secteurs. Ils entrent dans `race_out.json` comme des tours roulés, et dans
  les meilleurs tours. Toute séance lue au meilleur tour en est touchée : une
  IA dont aucun tour n'était valide y reçoit un temps, et un deuxième meilleur
  tour (DISC§14.3) devient la copie du premier.
- **Le joueur peut être au menu du stand** au début d'une séance : un délai
  compté depuis le début de la séance le prend encore au garage (essai 5,
  sous réserve du contact).

## L'affichage

- **Une fenêtre de taille fixe ne coupe pas le texte** : il déborde. Un
  message long se replie sur deux lignes, et ne se coupe (« ... ») qu'au-delà
  (essais 3 et 4).
