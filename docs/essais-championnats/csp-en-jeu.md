# Ce qu'on a constaté en jeu — les appels de CSP et le jeu lui-même

La référence de tout ce que Pit Box a appris du jeu : ce que fait vraiment
chaque appel de CSP, et ce qu'Assetto Corsa fait seul (essence, gommes, IA,
stands, résultats, séances, affichage, lancement). Le banc
(`npm run test:lua`) ne prouve que les décisions de l'app : ce que le jeu en
fait ne se voit qu'ici. **À lire avant d'appeler une fonction de `physics`
jamais vue marcher ou de compter sur un comportement du jeu**, et à compléter
après chaque essai.

Un sujet qui a son propre document n'est pas recopié : voir « Ce qui est
écrit ailleurs », en fin de page.

## Lire et écrire un constat

**L'origine**, une par ligne :

- **vu** : nous l'avons vu en jeu, ou lu dans un fichier que le jeu a écrit ;
- **doc CSP** : c'est la documentation du SDK qui le dit
  (`extension/internal/lua-sdk/ac_apps/lib.lua`), pas nous ;
- **rapporté** : une autre app le fait ou le dit, et elle est nommée.

**La confiance** : ✅ vu marcher, ❌ vu échouer, ❓ à vérifier. **Seul un
constat « vu » peut être ✅ ou ❌** ; les deux autres origines restent ❓
jusqu'à notre propre essai.

**Le contexte** : date, version de CSP, voiture, circuit, type de séance. La
colonne « Essai » renvoie au tableau ci-dessous, qui les donne tous. **Un
élément inconnu s'écrit « non noté », jamais deviné.**

### Les essais

| Essai | Date | CSP | Voiture du joueur | Circuit | Séance |
| --- | --- | --- | --- | --- | --- |
| **A** | 2026-12-05 | non noté | non noté | non noté | non noté |
| **B** | 2026-12-07 | 0.3.2-preview2 (4305) | RSS Formula 1990 | Phoenix (`91phoenix`) | course (24 voitures) |
| **C** | 2026-12-10 | 0.3.2-preview2 (4305) | VRC, tourisme 1997 (`vrc_erc_1997_beamer_csp`) | Anglesey National | qualification sur un tour (10 voitures) : premier essai des fenêtres |
| **D1 à D5** | 2026-12-10 | 0.3.2-preview2 (4305) | la même | Anglesey National | qualification sur un tour (10 voitures) : les cinq essais `E0ter` |
| **E** | 2026-12-10 | 0.3.2-preview2 (4305) | la même, contact attribué | Anglesey National | non noté : boutons d'essai |
| **F** | 2026-12-10 | 0.3.2-preview2 (4305) | Alfa Romeo 155 V6 (Kunos) | Anglesey, tracé non noté | essais libres (10 voitures) : boutons d'essai |
| **G** | 2026-12-14 | 0.3.2-preview2 (4305) | RSS GTM Adonis V8 Evo | Monza (`fn_monza`) | course, départ lancé (20 voitures) |
| **H** | 2026-12-30 | 0.3.2-preview2 (4305) | RSS Formula Hybrid V12-R | Imola (`fn_imola`) | course de 10 tours (22 voitures) |
| **I** | 2026-12-30 | 0.3.2-preview2 (4305) | Ferrari F2004 (Kunos) | Albert Park (`fn_albertpark`, un mod) | course (6 puis 26 voitures) : début de E9, abrégé à 53 s, la voiture de sécurité dehors |
| **J** | 2026-12-30 | 0.3.2-preview2 (4305) | la même, autopilote | Monza de Kunos (`monza`) | course de 26 tours (6 voitures) : E9 et le début de E10, quittée au tour 5 |
| **K** | 2026-12-30 | 0.3.2-preview2 (4305) | la même | Monza de Kunos (`monza`) | course (6 voitures) : E10, quittée à 275 s ; voiture de sécurité dehors dès 40 s, le joueur étant resté sur la grille |
| **L** | 2026-12-31 | 0.3.2-preview2 (4305) | la même | Monza de Kunos (`monza`), météo `sol_31_light_drizzle`, 6 °C, toutes les voitures en slicks | course (6 voitures) : suite de E10, le joueur a roulé puis est rentré à 254 s |
| **M** | 2026-12-31 | 0.3.2-preview2 (4305) | Formula Hybrid V12-R (`rss_formula_hybrid_v12-r`) | Red Bull Ring (`fn_redbullring`, `layout_gp`), temps clair | course de 35 tours, 8 voitures, essence et usure ×2 : E11, course A, quittée après deux tours |
| **N** | 2026-12-31 | 0.3.2-preview2 (4305) | la même | la même piste | la même course, l'essence des IA complétée par l'app : quittée vers le tour 12 des IA, joueur en autopilote |
| **O** | 2026-12-31 | 0.3.2-preview2 (4305) | RSS Formula Hybrid X 2026 (`rss_formula_hybrid_x_2026`) pour tous | Red Bull Ring (`fn_redbullring`, `layout_gp`), sec | course de 11 tours, 5 IA, essence ×7, usure ×5 : suite de E11 |
| **P** | 2027-01-01 | non relevée | la même, pour tous | la même piste, `3_clear`, 31 °C | course de 11 tours, 5 IA : la fin de E10, sur le sec |

Ce que les notes ne disaient pas a été retrouvé le 2026-12-30 dans les
journaux de l'arbitre (qui portent le numéro de CSP), le journal des
lancements et les copies de résultats de Content Manager. Pour l'essai A,
aucun journal ne reste : les courses lancées ce jour-là l'ont été à Spa, à cinq
voitures, mais rien ne relie la capture à l'une d'elles.

**Piège de méthode** : certaines voitures (les VRC, entre autres) demandent
de mettre le contact et de lancer le moteur à la main, chacun par sa touche.
Sans ces touches attribuées, la voiture du joueur ne part pas — ce qui
ressemble trait pour trait à une commande bloquée par l'app. Les essais D2 à
D5 ont été passés ainsi : ce qu'ils disent du joueur est ❓. L'autopilote,
lui, démarre le moteur de lui-même.

### Rejouer un appel à la main

La fenêtre de test (version de dev de Pit Box, le mode test du README) a ses
boutons d'essai : chacun fait l'appel tel quel, rien d'autre, sur l'IA
choisie en tête, et la trace le note dans le journal de CSP (README, « La
trace »). `setCarNoInput` mis et levé, `lockUserControlsFor(10)` puis `(0)`
et `setAINoInput` mis et levé sont dans « No input ». Pour un ❓ : n'importe
quelle séance, contact et démarreur attribués, et l'on note ce que fait la
voiture après chaque bouton.

## Les appels de CSP

### L'accès à la physique

| Constat | Origine | Essai | Confiance | Règle |
| --- | --- | --- | --- | --- |
| `physics.allowed()` répond oui hors ligne | vu | A | ✅ | l'app peut agir sur les voitures ; le vérifier quand même au démarrage |
| l'état physique (essence, gomme…) se lit pour les IA comme pour le joueur | vu | A | ✅ | juger une IA sur ce qu'on lit d'elle |

### Retenir et relâcher une voiture

| Appel | Constat | Origine | Essai | Confiance | Règle |
| --- | --- | --- | --- | --- | --- |
| `physics.setAINoInput(i, true)` | l'IA reste garée à son stand | vu | D2, D3 | ✅ | garer une IA qui ne doit plus rouler |
| `physics.setAINoInput(i, false)` | l'IA garée ne repart jamais, ni de son stand (D2) ni du départ du hotlap (D1). Au bouton : elle tourne le volant et accélère moteur, mais n'avance pas, comme si elle ne passait pas de vitesse, avec une VRC (E) comme avec une Kunos (F) | vu | D1, D2, E, F | ❌ | ne jamais garer par `setAINoInput` une IA qu'on veut relâcher : la retenir et la relâcher par `setAITimeToStart` |
| `physics.setAITimeToStart(i, 1e6)` | l'IA attend à son stand en début de séance | vu | D4, D5 | ✅ | la façon de faire attendre une IA |
| `physics.setAITimeToStart(i, 0)` + `physics.setAILapsToComplete(i, 3)` | l'IA sort de son stand et roule | vu | D4, D5 | ✅ | la façon de la relâcher |
| `physics.setCarNoInput(true)` | la voiture freine jusqu'à l'arrêt et passe au point mort — pas toujours ; vaut aussi sous autopilote | vu | E | ✅ | arrête la voiture du joueur ; `false` lui rend la main (même essai) |
| `physics.lockUserControlsFor(10)` puis `(0)` | la voiture freine, s'arrête et passe au point mort ; `(0)` rend la main aussitôt, autopilote compris | vu | E | ✅ | bloquer le joueur puis le relâcher marche : l'échec de D3 venait du contact non attribué. `1e6` n'a pas été rejoué |
| `physics.lockUserControlsFor(0.5)` renouvelé à chaque image | joueur immobile une fois le renouvellement arrêté | vu | D4 | ❓ | sans doute le contact, comme D3 ; pas rejoué |
| `physics.setAITopSpeed(i, 1000)` pour relâcher une IA | après une voiture de sécurité, des IA semblaient encore rouler très lentement ; seules les voitures de la file étaient relâchées | vu | H | ❓ | relâcher toutes les IA, à `1e9`, la valeur que donne le SDK pour « sans limite » ; à revérifier en jeu |
| `physics.setCarPenalty(…)` | le jeu affiche sa propre bannière par-dessus les fenêtres de Pit Box | vu | H | ✅ | ne pas l'appeler : Pit Box juge seul la pénalité purgée |

### Déplacer une voiture

| Appel | Constat | Origine | Essai | Confiance | Règle |
| --- | --- | --- | --- | --- | --- |
| `physics.teleportCarTo(i, ac.SpawnSet.Pits)` | le joueur comme une IA reviennent à leur stand, à chaque fois | vu | D1 à D5 | ✅ | le moyen sûr de sortir une voiture de la piste |
| `physics.teleportCarTo(0, ac.SpawnSet.HotlapStart)` | la voiture du joueur atterrit dans la voie des stands | vu | D2 | ❌ | ne pas s'en servir |
| le même appel | des coordonnées absurdes sur certains circuits | rapporté (mode Revenant de CSP) | — | ❓ | une raison de plus |
| `physics.teleportCarTo(i, ac.SpawnSet.HotlapStart)` pour une IA | posée là, elle ne roule jamais, et les IA s'y empilent | vu | D1 | ❌ | ne pas s'en servir |
| le point `HOTLAP_START` d'Anglesey | il est après la ligne : un tour entier avant le tour lancé | vu | D1 | ✅ | un départ de hotlap n'est pas un départ de tour lancé |

### Ce qui invalide un tour

| Appel | Constat | Origine | Essai | Confiance | Règle |
| --- | --- | --- | --- | --- | --- |
| `physics.disableCarCollisions(i, true)` | le journal note une coupe à l'instant même, comme le SDK l'annonce | vu | D1 à D5 | ✅ | ne l'appeler que sur un tour qui ne compte pas |
| `physics.setCarAutopilot(true)` | invalide le tour où il s'active, comme le SDK l'annonce | vu | C | ✅ | un essai à l'autopilote ne prouve rien d'un temps |
| le même appel | démarre le moteur seul, mais coupe des virages : tours lancés invalides | vu | D1, D5 | ✅ | la même |

### Jamais vus en jeu : à essayer (E9, E10, E11)

Ce que dit le SDK, et rien d'autre : l'origine de toute cette table est
**doc CSP**, sauf ce qui est marqué « vu ». La règle s'écrira après.

| Appel | Ce que dit le SDK | Confiance | Question |
| --- | --- | --- | --- |
| `physics.setAIPitStopRequest(i, true)` | « Controls if AI goes to pits or not » | ✅ | vu, J (trois IA) : `isAIGoingToPits` passe à vrai aussitôt, l'IA rentre à la fin du tour en cours, et la demande retombe à l'arrêt. Le jeu refait alors **le plein du départ** (125,83 L, 83,88 L, 148,70 L : la valeur exacte de la grille) et met des pneus neufs **de la même gomme**, en 4 s environ. L'IA repart seule et ne revient pas dans les quatre tours suivants. Revu, P, sur une IA tenue à 80 km/h puis relâchée 30 s avant : dans la voie 18 s après l'appel, à son stand 14 s plus tard. Pas essayé pendant qu'elle est encore tenue à 80 km/h |
| `physics.setAIPitStopRequest(i, false)` | depuis CSP 0.3.0-preview147, interdit aussi le stand un court moment | ❓ | à la sortie (vu, J) : l'IA ne revient pas, mais celle qu'on n'a pas annulée non plus. Rien ne montre qu'il soit nécessaire |
| `physics.setAITyres(i, gomme)` | « Sets currently selected tyres, resetting damage as well » ; ne dit pas quand l'appeler | ✅ | la gomme change aussitôt et les quatre `tyreVirtualKM` repartent de zéro, **en piste** (vu, I et J ; l'IA ne s'arrête pas, J) comme **à l'arrêt au stand** (vu, J ; elle garde cette gomme en repartant, arrêt de 8 s au lieu de 4) |
| `physics.overrideAIRequestedFuel(i, litres, tours)` | l'essence que l'IA demandera la prochaine fois ; elle rentre après ce nombre de tours, **10 000 par défaut** ; `math.huge` lève la consigne | ❌ | avec 1 tour (vu, J) : l'IA n'est jamais rentrée, en cinq tours. Ne fait donc pas rentrer à lui seul. Reste à voir : la quantité prise quand on l'appelle aussi au stand |
| `physics.setCarFuel(i, litres)` pour une IA, au départ d'une course | fixe l'essence et invalide le tour en cours | ✅ | vu, N : sept IA passées de 28 à 36 L à 141,37 L, relevés 3,9 s après le départ ; aucune n'est rentrée pour de l'essence en douze tours, là où leur plein d'origine en couvrait 7 à 9. Reste à voir : jusqu'à l'arrivée |
| `physics.setAITimeToStart(i, 600)` puis `(i, 0)`, **en course** | le délai avant de rouler, « usually, in pit stop » | ✅ | **redemandé à chaque image** après `teleportCarTo(i, Pits)`, retient l'IA à son stand (vu, K : 125 s sans bouger ; L : 205 s, deux tours du joueur, sans abandon, `preventAIFromRetiring` redemandé avec) ; demandé une seule fois, non (vu, J). Relâchée par `(i, 0)`, `setAIStopCounter(i, 0)`, `setAIPitStopRequest(i, false)`, `setAILapsToComplete(i, 50)` et `awakeCar(i)`, elle part en moins d'une seconde et sort de la voie 8 s après, sans `engageGear`. Deux des trois relâchées se sont presque arrêtées une demi-seconde, 13 à 15 s après la sortie de la voie, la voiture de sécurité étant sortie : cause inconnue |
| `physics.setAIStopCounter(i, 2)` puis `(i, 0)` | l'IA freine le temps donné ; 0 la fait repartir | ✅ | redemandé à chaque image avec `setAITimeToStart`, retient aussi l'IA (vu, K : 98 s), sans rien apporter de plus que l'attente seule |
| `physics.setAILapsToComplete(i, 50)`, **en course** | les tours qui restent avant de rentrer au stand | ❓ | demandé au départ avec plus de tours que la course (N) : aucune IA rentrée pour l'essence, mais elles en avaient assez ; rien ne dit que l'appel y soit pour quelque chose |
| `physics.awakeCar(i)` | « Stops car from sleeping » | ❓ | nécessaire après une longue attente ? |
| `physics.setAICarPosition(i, pos)` puis `physics.setCarVelocity(i, v)` | déplace une IA, alignée sur la trajectoire sans direction donnée ; lui donne une vitesse | ✅ | posée 500 m devant le joueur et poussée dix images de suite, elle roule aussitôt dans le bon sens, à allure constante (vu, K). Un contact à 77 km/h est noté sur elle dans la seconde où elle est posée, cause inconnue. Refait le plein et les pneus. On la voit apparaître |
| `physics.setAIThrottleLimit(i, 0)` avec `setAITopSpeed(i, 0)` | coupe l'accélérateur ; plafonne la vitesse | ✅ | redemandés à chaque image, retiennent aussi l'IA à son stand (vu, K : 77 s) ; remis à `1` et `1e9`, elle repart |
| `physics.engageGear(i, 1)` | force un rapport, invalide le tour | ❓ | sur une IA déjà lancée (J), rien vu ; fait-il partir une IA qui accélère sans avancer ? |
| `physics.setAITopSpeed(i, 80)` sur une seule IA | plafonne la vitesse de l'IA ; `1e9` lève la limite | ✅ | **les autres la doublent** (vu, P : 20 s, puis 75 s à 80 km/h) : l'appel ne parle qu'à la voiture visée. Aucun appel du SDK n'interdit à une IA de doubler ; `setAICaution` (0 à 16, « experimental ») ne change que la distance gardée, jamais essayé. Une file derrière une voiture lente se tient donc en plafonnant chaque IA sur l'écart à celle qu'elle suit, comme `holdPace` (`pacing.lua`) |
| `physics.setCarDRS(i, true)` pour une IA | ouvre ou ferme le DRS s'il est présent et disponible ; remplace `physics.allowCarDRS`, marqué obsolète | ❓ | commande-t-il l'aileron d'une voiture de 2026 ? |
| `physics.setMGUKDelivery(i, programme)` | change le programme du MGU-K ; pour le joueur, le SDK conseille `ac.setMGUKDelivery` | ❓ | quel programme est le mode dépassement ? l'IA y reste-t-elle ? |
| `physics.setAIDriverName(i, nom, nation)` | renomme une IA, « hot driver swapping » ; rend `false` si rien n'a changé | ✅ | rend `true`, et le nouveau nom s'affiche (vu, K) |

**À ne pas essayer** : `physics.setTyresCompound`, que le SDK réserve au
dernier recours (« might cause physics to explode »).

### Ce que font les autres apps

Rien de ceci n'a été vu par nous. La version de CSP, la voiture, le circuit
et la séance sont « non noté », sauf mention.

| Constat | Origine | Confiance |
| --- | --- | --- |
| `setAITyres` s'appelle **avant** l'entrée au stand : une fois arrêtée, l'appel ne fait rien | rapporté (Tyre AI Pitstop) | ❓ |
| `setAITyres` s'appelle **au** stand, ce qui contredit la ligne précédente | rapporté (AdvancedIA, Race Regulations) | ❓ |
| la voiture de sécurité est retenue à son stand, en course, par `setAITimeToStart(i, 600)` et `setAIStopCounter(i, 2)`, **redemandés toutes les 0,5 s** ; jamais par `setAINoInput`, qui peut laisser la boîte de vitesses dans un état dont l'IA ne repart pas | rapporté (Race Regulations, dérivé d'AdvancedIA) | ❓ |
| une IA est retenue à son stand par `setAITimeToStart(1, 100000)` redemandé à chaque image | rapporté (Smart Grid) | ❓ |
| la voiture de sécurité sort par la voie des stands, jamais posée sur la piste ; retirée de la grille avant le départ, les autres avancées d'une place | rapporté (Race Regulations) | ❓ |
| `setCarPosition` peut prendre la direction à l'envers de `car.look` | rapporté (Race Regulations) | ❓ |
| le jeu appelle de lui-même une IA au stand pour l'essence ; `setAIPitStopRequest(i, false)`, redemandé tant qu'elle est en piste, l'en empêche. Redemandé une fois dans la voie des stands, il la bloque à l'arrêt | rapporté (Tyre AI Pitstop) | ❓ |
| `setCarFuel` sur les IA, une fois la course ouverte : tours prévus × consommation mesurée aux essais, plus une marge, au plus le réservoir. Rien n'est fait quand le ravitaillement est interdit et que le réservoir ne suffit pas | rapporté (Tyre AI Pitstop) | ❓ |
| `engageGear(i, 1)` est tenté pour faire repartir une IA | rapporté (Race Regulations) | ❓ |
| le DRS à la seconde se commande pour le joueur et les IA (CSP 0.1.79, course seule hors ligne) | rapporté (RARE) | ❓ |
| l'app surveille le DRS sans empêcher le joueur de l'ouvrir | rapporté (ACRL DRS) | ❓ |
| `ac.getAppWindows` liste les fenêtres par leur titre, `ac.accessAppWindow` les prend par leur `.name` | rapporté (CMRT Complete HUD) | ❓ |
| l'app redemande la taille de ses fenêtres `FIXED_SIZE` à chaque image, multipliée par `ac.getUI().uiScale` | rapporté (CMRT Complete HUD) | ❓ |
| l'app multiplie par 4/3 les tailles en pixels qu'elle passe à `ui.dwriteDrawText` | rapporté (CMRT Complete HUD) | ❓ |
| le changement de gomme : `setAIPitStopRequest`, puis `setAITyres` avant l'entrée et de nouveau au stand ; 0,3 comme seuil de pluie, 0,1 comme seuil de sec ; en deux essais sans effet, elle abandonne pour cette voiture | rapporté (Tyre AI Pitstop) | ❓ |
| sous la pluie, elle prend le choix à CSP (`setAIRainTyres`) parce que des IA partaient en pneus pluie sur une piste presque sèche | rapporté (Tyre AI Pitstop) | ❓ |

## Ce que fait le jeu sans qu'on lui demande

### Essence et gommes

| Constat | Origine | Essai | Confiance | Règle |
| --- | --- | --- | --- | --- |
| au départ, sans rien régler, 50 L pour le joueur (la valeur par défaut) et environ 38,8 L pour les IA : le jeu choisit l'essence des IA | vu | A | ✅ | ne pas supposer la même essence pour tous |
| le jeu ne donne pas aux IA de quoi finir une longue course : pour 35 tours, 28,3, 32,3 ou 36,4 L, soit 7, 8 ou 9 fois 4,04 L. C'est la consommation par tour écrite dans `log.txt` (« Using fuel per lap 1.836715 »), fois le taux ×2, fois 1,1 (déduit) | vu | 2026-12-31, essai M | ✅ | brûlé : environ 3,5 L au tour par IA, 4,6 L par le joueur ; panne sèche vers le tour 8 à 10 pour elles, 11 pour lui et ses 50 L. Il leur faudrait environ 120 L, à lui 160 L pour un réservoir de 145 |
| la consommation par tour que le jeu retient est la longueur de la piste divisée par `KM_PER_LITER` (`fuel_cons.ini` de la voiture) : 4,2979 km / 2,34 = 1,8367 L, la valeur de `log.txt` | vu | 2026-12-31, essai M | ✅ | connue dès la grille, par `ac.INIConfig.carData(i, 'fuel_cons.ini')` (vu, N : le besoin calculé, 141,4 L, est le bon). À multiplier par le taux d'essence. Même calcul pour la F2004 à Monza : deux des trois pleins relevés (J, K) font 16 et 24 tours. Sur 447 voitures de l'installation, 381 ont la valeur, 61 n'ont pas le fichier, 5 pas de données |
| `car.fuelPerLap` peut rester à 0 après deux tours de course, pour toutes les voitures | vu | 2026-12-31, essai M | ✅ | ne pas compter dessus : mesurer l'essence brûlée d'un passage de la ligne à l'autre. `Fill for the race` ne touche alors personne |
| une voiture de 2026 peut n'avoir aucun programme de MGU-K (`mgukDeliveryCount` à 0) | vu | 2026-12-31, essai M | ✅ | `Delivery +1` n'y est pas proposé |
| CSP crée un pneu pluie (« Rain ») aux voitures qui n'en ont pas, à partir d'une de leurs gommes ; une voiture qui a déjà le sien garde le sien seul | déduit (documentation d'acstuff, page « Tyre types », qui se dit peut-être périmée ; textes présents dans la version installée : « Creating rain tyres from », « Existing rain-enabled tire found ») | CSP 0.3.2-preview2 (4305) | ❓ | jamais vu en jeu (E12). Sur 447 voitures installées, 404 n'ont pas de pneu pluie à elles : l'alerte « pas de pneu pluie » serait fausse presque partout |
| CSP reconnaît le pneu pluie d'une voiture à son nom, ou à `TYPE_HINT=RAIN` dans `tyres.ini` ; un nom inconnu vaut un slick. Pour la V12-R : « Existing rain-enabled tire found (Wet, W) », cinq slicks | vu (journal de CSP) | 2026-12-31, essai N | ✅ | rien à créer pour cette voiture |
| CSP monte lui-même les pneus pluie avant de prendre le volant (`AUTOSELECT_RAIN_TYRES=1`, `rain_fx.ini`, le réglage par défaut) ; en course, il décide pour chaque IA de rentrer ou non (« got caught in the rain with no rain tyres », « decides not to go and change tyres ») | déduit (textes de la version installée) | CSP 0.3.2-preview2 (4305) | ❓ | à voir en jeu (E12) avant d'écrire quoi que ce soit : `physics.setAIRainTyres` remplacerait ce choix |
| une course peut demander plus que le réservoir : 11 tours à ×7 brûlent 13,4 L au tour, soit 147 L, pour un réservoir de 133 L | vu | 2026-12-31, essai O | ✅ | l'avertissement de la grille disait vrai. Le multiplicateur de temps est arrondi à l'entier (15 % de la distance = ×6,67, donc ×7), et l'essence le suit |
| une voiture renvoyée d'un coup à son stand a déjà le plein à la première image où elle y est (11,72 puis 48,58 L) | vu | 2026-12-31, essai O | ✅ | l'essence d'avant l'arrêt se lit à l'image d'avant, sinon le plein interdit reste à bord |
| au départ, trois IA sur quatre n'ont pas la même gomme que le joueur | vu | A | ✅ | lire la gomme de chaque voiture, jamais celle du joueur pour toutes |

### Les IA

| Constat | Origine | Essai | Confiance | Règle |
| --- | --- | --- | --- | --- |
| collisions coupées, les IA continuent de se voir : elles s'évitent et se décalent pour doubler ; le journal ne note aucun contact entre voitures, seulement des murs | vu | D5 | ✅ | couper les collisions ne rend pas les voitures invisibles |
| sur Albert Park (`fn_albertpark`), des IA d'une même colonne de la grille ne partent pas au feu, ou s'arrêtent après quelques mètres : jusqu'à 3 sur 5, et une dizaine sur 25, à chacun des cinq départs | vu | I | ✅ | une voiture à sa place de grille n'est pas un incident avant 30 s. L'app n'avait rien commandé aux IA : à Monza, mêmes voitures (J), toutes partent : le circuit, sans doute |

### Stands et pénalités

| Constat | Origine | Essai | Confiance | Règle |
| --- | --- | --- | --- | --- |
| en autopilote, la voiture du joueur n'est commandée par personne : elle dépasse l'allure de la voiture de sécurité et remet la même gomme | vu | 2026-12-31, essai O | ✅ | la commander comme une IA (`isAIControlled`) ; si CSP l'accepte pour la voiture 0 reste ❓ |
| les IA passent à 84–89 km/h dans une voie limitée à 80, le joueur aussi (87–90), à l'arrêt comme en passant | vu | 2026-12-31, essai O | ✅ | elles sont pénalisées sans y être pour rien |
| `setAIPitStopRequest(i, true)` demandé à l'image où l'IA sort de la voie des stands la renvoie d'un coup à son stand | vu | 2026-12-31, essai O (trois fois sur trois) | ✅ | attendre qu'elle ait quitté les stands |
| `setMGUKDelivery(1, 3)` demandé trois fois, chaque fois depuis le programme 2 | vu | 2026-12-31, essai O | ❓ | l'IA revient au programme 2, ou n'en change pas ; les programmes : No deploy, Low, Balanced, High, Qualy, Override |
| à l'arrêt pour la deuxième gomme, l'IA garde celle qu'on lui met et repart en 5 s | vu | 2026-12-31, essai O (trois IA) | ✅ | |
| le joueur peut être au menu du stand au début d'une séance : un délai compté depuis ce début le prend encore au garage | vu | D5 | ❓ | sous réserve du contact (piège de méthode) |
| un faux départ est renvoyé au stand (~17 s) ou puni d'un drive-through ; une coupe ralentit la voiture | rapporté (témoignages, source non notée) | — | ❓ | à voir avant de s'y fier |
| la vitesse dans la voie des stands n'est sanctionnée qu'en ligne | rapporté (source non notée) | — | ❓ | Pit Box la juge lui-même |

### Séances et compteurs

| Constat | Origine | Essai | Confiance | Règle |
| --- | --- | --- | --- | --- |
| **quitter une séance avant la fin de son chrono, c'est la faire simuler** : le jeu remplit le temps qui reste de tours d'IA, copies du dernier à quelques millisecondes près, le même décalage sur les trois secteurs. Ils entrent dans `race_out.json` et dans les meilleurs tours | vu | D5 | ✅ | une séance lue au meilleur tour en est touchée : une IA sans tour valide y reçoit un temps, et un deuxième meilleur tour (DISC§14.3) devient la copie du premier |
| « Restart » garde la même séance et le même script : seule l'horloge recule (sous zéro, avant le feu) | vu | I | ✅ | la course recommencée se reconnaît au recul de l'horloge ; tout l'état de la précédente est à oublier |
| entre deux séances, l'horloge du jeu (`currentSessionTime`) lit −1,8 × 10³⁰⁸ | vu | B, et le 2026-12-10 au passage de la qualification à la course (voiture, circuit et CSP de C) | ✅ | écarter cette valeur avant tout calcul de durée |
| au départ, le compteur de tours et la position sur la spline ne partent pas du même endroit : leur somme a donné un faux départ de 6 377 m, plus que la piste | vu | G | ✅ | compter les distances depuis la place de la pole sur la grille |
| au départ lancé, le jeu compte le tour de formation : le joueur est au tour 1 quand le feu passe au vert | vu | G | ✅ | l'ôter de tout compte de tours de course (DISC§6.3) |
| le meilleur tour que donne le jeu en cours de séance compte un tour invalide | vu | D1 | ✅ | vérifier la validité du tour, ne pas lire `bestLapTimeMs` seul |

### Résultats et replays

Lus dans les fichiers que le jeu a écrits et dans leurs copies chez Content
Manager. Sauf mention, l'essai est « non noté » en entier (date, CSP,
voiture, circuit, séance) : seuls les fichiers restent
(`src-tauri/src/raceresult/samples/`).

| Constat | Origine | Contexte | Confiance | Règle |
| --- | --- | --- | --- | --- |
| dans `race_out.json`, la voiture 0 est le joueur, et l'ordre de `players` est celui de tous les tableaux par voiture | vu | non noté | ✅ | SESSION§2.6 |
| le jeu retire de lui-même une IA restée hors de la piste, et la renvoie à son stand : `CAR n RETIRED` dans `log.txt`, rien dans `race_out.json` | vu | 2026-12-31, essai L | ✅ | deux IA, après 16 s dehors, avant les 20 s de notre propre règle (`watchStuck`) : notre journal n'en dit rien. Une voiture de sécurité sortie de la piste y passerait aussi |
| une voiture immobile, ou hors de la piste une quinzaine de secondes, finit à son stand et n'en repart pas, celle du joueur en autopilote comprise | déduit | 2026-12-31, essai N | ❓ | trois voitures : la 6 et le joueur, 15,3 s dehors après s'être touchés à 100 km/h, plus aucun tour ensuite ; la 2, arrêtée sur la piste, qui n'y était plus 15 s après la sortie de la voiture de sécurité virtuelle. Dans `race_out.json`, la 2 et la 6 s'arrêtent à 7 et 5 tours, quand le jeu prolonge les autres IA jusqu'à 35 : il les compte hors course. Sans aucun événement de notre app. `log.txt`, tronqué par CSP à 10 210 lignes, ne montre pas les `RETIRED` : leur absence n'y prouve rien |
| aucune app n'est affichée dans le menu du jeu, avant de prendre le volant | vu | 2026-12-31, essai N | ✅ | un avertissement au joueur ne peut se lire que sur la grille |
| `raceResult` est l'ordre d'arrivée, et n'existe que pour une course ; rien n'y dit « abandon » | vu | non noté | ✅ | l'abandon se déduit (SESSION§2.6) |
| quand le joueur quitte une course, le jeu la finit pour les autres : les IA atteignent toujours la distance, tours extrapolés | vu | course, le reste non noté | ✅ | un total d'IA n'est pas la preuve qu'elle a roulé |
| `bestLaps`, dans le fichier, écarte les tours coupés et les tours extrapolés après une course quittée | vu | course, le reste non noté | ✅ | s'en servir tel quel pour une course. Une séance quittée fait l'inverse (« Séances et compteurs ») |
| `time: -1` sans secteurs : un tour commencé, pas roulé (une IA au stand) | vu | essais, le reste non noté | ✅ | ne pas le montrer |
| `time: -1` avec une coupe et ses secteurs : un tour roulé et coupé. Le jeu efface son temps en essais et en hotlap, il le garde en course | vu | quatre fichiers, dont un hotlap à Monza ; le reste non noté | ✅ | son temps est la somme des secteurs (RESULTAT§4.2) |
| `race_out.json` est aussi écrit après une session online | vu | trois sessions online, le reste non noté | ✅ | même lecture (RESULTAT§4.5) |
| les autosaves de replay vont dans `replay\temp\`, pas dans `replay\`, l'heure du nom étant la fin de la séance | vu | non noté | ✅ | RESULTAT§6.1 |

### Affichage

| Constat | Origine | Essai | Confiance | Règle |
| --- | --- | --- | --- | --- |
| une fenêtre de taille fixe ne coupe pas le texte : il déborde | vu | D3, D4 | ✅ | replier un message long sur deux lignes, et ne le couper (« ... ») qu'au-delà |
| une fenêtre `FIXED_SIZE` reste bornée à la taille de son manifeste : au-delà de 100 %, elle ne grandissait pas et son texte était coupé | vu | 2026-12-30, le reste non noté | ✅ | déplacer d'abord ses limites par `ac.setWindowSizeConstraints`, puis la redimensionner |
| une taille demandée une seule fois à une fenêtre `FIXED_SIZE` ne tient qu'une image, puis le jeu la ramène à celle du manifeste : elle scintille pendant qu'on règle l'échelle, et reste coupée une fois le curseur relâché | vu | 2026-12-30, le reste non noté | ✅ | redemander limites et taille **à chaque image** : vu en jeu le même jour, la fenêtre reste entière |
| les noms des curseurs étaient coupés dans la fenêtre de réglages | vu | C | ✅ | élargir la fenêtre : le texte d'un curseur ne se replie pas |
| le jeu peut montrer un pilote sous un autre nom que celui du championnat | vu | C | ✅ | afficher le nom que rend le jeu |

### Lancement par Content Manager

Le contexte complet manque à presque tous : ces constats viennent des
journaux de Content Manager et du jeu.

| Constat | Origine | Contexte | Confiance | Règle |
| --- | --- | --- | --- | --- |
| le départ `HOTLAP_START` d'une séance d'essais pose la voiture à la place dédiée au chrono | vu | essais, le reste non noté | ✅ | mais voir le point d'Anglesey, plus haut. `TRACK` n'a jamais été vérifié |
| après une journée piste, CM garde sa boîte d'attente et ignore toute demande, même « Skip results » coché ; pas après des essais | vu | 2026-11-11, journée piste à Magione, le reste non noté | ✅ | SESSION§2.7 |
| même blocage après une course de championnat, CM restant sans aucune fenêtre | vu | 2026-12-07, essai B | ✅ | SESSION§2.7 |
| le jeu s'ouvre parfois sur son menu d'origine au lieu de la séance | vu | 2026-11-11, le reste non noté | ❓ | cause non trouvée (`CHANTIERS.md`, « Lancements qui échouent ») |
| « Steam API has failed to initialize » quand le registre désigne un Steam disparu | vu | 2026-11-11, le reste non noté | ✅ | Pit Box refuse de lancer (SESSION§2.3) |
| un jeu planté reste ouvert derrière la fenêtre de rapport de CSP, et CM attend sa fermeture | vu | 2026-11-11, le reste non noté | ✅ | borner toute attente du jeu |

## Ce qui est écrit ailleurs

Ces sujets ont leur document, qui fait foi ; un nouveau constat s'y écrit.

| Sujet | Où |
| --- | --- |
| rendre une voiture dans le jeu : éclairage, pause, LOD, portière ouverte au stand, plusieurs voitures par séance, quitter le jeu depuis Lua | `docs/csp-shot-research.md` |
| le pilote et ses animations | `docs/csp-driver-research.md` |
| le lancement par CM, le `race.ini` qu'il écrit, l'instant où le jeu le lit, les aides, la durée d'essais `null` lue comme 15 minutes | `docs/L4-cm-launch-research.md` |
| rejoindre un serveur, les voitures nécessaires, les refus `ACP_…` | `docs/online-join-research.md` |
| la météo, Pure, l'heure et le multiplicateur imposés par un plan, la date du soleil | `docs/SPEC-meteo.md` (METEO§4, METEO§4.2) |
| les copies de résultats de Content Manager | `docs/SPEC-resultats.md` (RESULTAT§3.2) |
| les sons du jeu | `docs/fmod-research.md` |
| ce que le format KN5 fait réellement | `docs/kn5-format.md` |
