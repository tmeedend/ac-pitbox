# Météo

Spécification de l'entité météo de Pit Box — le `WeatherPlan` — référencée par
l'écran de préparation de session, par l'éditeur de championnat et par un futur
serveur MCP. Le code y renvoie par `METEO§`.

Ce document fixe **le modèle et les signatures**, pas l'interface. La prose est
en français comme le reste de `docs/` ; **les blocs de code sont en anglais,
identifiants et commentaires**, parce que c'est la langue du code qui en
sortira (le projet est open source, voir CLAUDE.md).

> **Pour le championnat** — cinq points :
> 1. Un **lancement** porte un `WeatherPlanRef` (§1, §12), et une manche contient un ou plusieurs lancements. Un plan ne connaît ni jour ni ordre : c'est le championnat qui ordonne ses manches.
> 2. À l'intérieur d'un lancement, les sessions AC se différencient **par le temps**, pas par des plans distincts (§2).
> 3. **Un plan généré exige une graine fixée par la manche, dont chaque lancement dérive la sienne** (§5.5, §12) : sans graine fixée, deux pilotes de la même manche courent sous deux météos différentes ; sans dérivation, le sprint et la course du même week-end tirent exactement la même. C'est le mécanisme qui rend la météo incertaine compatible avec la compétition.
> 4. L'auteur de Pure **recommande explicitement `pureCtrl static` pour les championnats** (§3). La règle de résolution du §11 en tient compte ; l'éditeur de championnat n'a rien de particulier à faire.
> 5. La fonction de validation du §10 est commune aux deux écrans, et s'appelle **une fois par lancement**, jamais une fois pour la saison.

---

## 1. Décision de cadrage : un plan couvre un lancement

**Question posée** : un plan couvre-t-il une session ou tout un week-end ?

**Réponse : un lancement du jeu**, c'est-à-dire ce que l'utilisateur appelle
« une session » — y compris quand ce lancement enchaîne essais, qualification et
course.

Ce n'est pas un arbitrage de confort, c'est une contrainte du moteur, vérifiée
dans le code de CSP :

- AC exécute `SESSION_0`, `SESSION_1` et `SESSION_2` d'un même `race.ini`
  **dans un seul processus** ;
- `race.ini` ne porte qu'**un seul** `__CM_WEATHER_CONTROLLER`, dans `[LIGHTING]` ;
- le contrôleur retenu tourne **en continu** du début à la fin du lancement.
  Aucun point de reprise entre les sessions n'existe où injecter une autre météo.

Content Manager ne propose pas davantage : ce n'est pas une lacune de son
interface, le canal n'existe pas.

Deux raisons de produit s'y ajoutent :

1. **La réutilisation en dépend.** « Averse en fin de course » sert à une manche
   de championnat comme à une course libre. Un plan « samedi sec puis dimanche
   pluie » ne sert qu'à ce week-end-là.
2. **La composition est triviale au-dessus.** Un lancement porte une référence de
   plan ; « samedi sec, dimanche pluie » est une manche à deux lancements,
   chacun avec le sien. Rien à ajouter au modèle du plan.

**Conséquence** : `WeatherPlan` n'a pas de notion de jour ni d'ordre.

### 1.1 Côté championnat : la manche est un événement

Une manche est un lieu et une date, pas un lancement. Elle contient une suite
ordonnée de lancements — un seul dans le cas courant, où le jeu enchaîne essais,
qualification et course sous un même plan.

Un week-end sprint est donc **une manche à deux lancements**, et non deux
manches : sinon le calendrier afficherait deux cartes pour le même Grand Prix,
le compteur de la saison serait faux, et une règle de grille du type « inverse
des six premiers du sprint » devrait désigner la manche précédente alors qu'elle
parle de la même journée.

Découper une manche en plusieurs lancements reste une **option**, jamais le
défaut : on y gagne un plan météo par session et une pause entre elles, on y
perd la construction automatique de la grille à partir des qualifications et la
continuité du grip, qu'AC assure seul en un lancement et que Pit Box doit alors
reprendre en main.

---

## 2. Différencier les sessions à l'intérieur d'un lancement

Le besoin — « essais au sec, course sous la pluie » — reste légitime. Il se
satisfait **par le temps**.

### 2.1 Le constat

Le cœur de `base-schedule` tient en trois lignes :

```lua
totalTimeS = totalTimeS + dt
if totalTimeS > timePerSlotS then
  totalTimeS = 0
  slotIndex = slotIndex % #weatherTypes + 1
end
```

Il compte les secondes écoulées depuis le lancement, sans connaître la session
courante. `pureCtrl` accède à `ac.getSim()` mais ne s'en sert que pour le
multiplicateur de temps. Aucun contrôleur installé ne réagit au changement de
session.

### 2.2 La réponse : une bande temporelle à deux étages

Les durées des sessions sont connues ou estimables, et se projettent sur le même
axe que les créneaux. L'interface superpose les deux, et l'utilisateur pose ses
bascules en voyant où chaque session commence.

```
☀ Clear 20 min   ⛅ 10 min   ☁ Overcast 12 min   ☔ Rain 18 min
├──────────────┤├─────────┤├────────────────┤├──────────────┤
│ Free practice ││ Qualif. ││ Race · 5 laps ≈ 30 min (estimé) │
```

```rust
/// Projects the sessions of one launch onto the minutes axis.
/// Pure: the race estimate comes from `lap_times`, passed in.
fn session_timeline(
    setup: &SessionSetup,
    lap_times: &LapTimeContext,
) -> Vec<SessionSpan>;

struct SessionSpan {
    kind: SessionKind,        // FreePractice | Qualifying | Race
    start_min: f32,
    duration_min: f32,
    /// true for a race expressed in laps: the value is an estimate.
    estimated: bool,
}
```

**Essais et qualification** sont exprimés en minutes dans `race.ini`
(`DURATION_MINUTES`) : durée exacte.

**La course** est exprimée en tours (`RACE_LAPS`). Son estimation vaut
`laps × meilleur tour connu`, majorée d'une marge (le rythme de course est plus
lent qu'un tour lancé ; 1,08 est un point de départ à ajuster). Source :
l'historique de Pit Box pour ce couple circuit / voiture ; à défaut, celui du
circuit toutes voitures confondues.

**Sans historique sur ce circuit, le tour est simulé** sur la spline de l'IA du
circuit (`ai/fast_lane.ai`, celle du layout d'abord) avec le rapport poids /
puissance de la voiture, lu sur sa fiche technique. Le modèle est celui du
point matériel : dans un virage, la vitesse est bornée par l'adhérence
(`v² = μ·g·r`, le rayon tiré de la spline) ; entre deux virages, la voiture
accélère selon sa puissance, moins la traînée, et freine à temps pour le
suivant. Le temps simulé est ensuite **ramené au rythme du joueur** : un
facteur unique, la médiane de *temps réel / temps simulé* sur ses douze
derniers couples voiture-circuit roulés, borné entre 0,7 et 1,5 — à défaut,
le modèle seul. Calculé à la volée, rien n'est stocké.

Un temps réellement roulé passe toujours avant la simulation : celui de la
voiture, puis celui de n'importe quelle voiture sur ce circuit. Le champ « temps
au tour » de l'en-tête de la spline n'est pas lu : il vaut 0 dans les 58
splines d'une installation relevées (2026-11-30), celles de Kunos comprises.

Sans spline ni rapport poids / puissance, pas d'estimation inventée :
`duration_min` vaut 0, `estimated` reste `true`, l'interface affiche la course
comme indéterminée et la validation émet `RaceDurationUnknown`.

**Quand la fin d'un lancement est inconnue, le pilote peut donner la durée de
la météo** (`weather_minutes`) : une course sans estimation, ou une session
ouverte (essais libres, hotlap, journée piste, sans durée dans Quick Drive).
Le champ « Durée de la météo » n'apparaît que dans ce cas, et seulement pour
une météo qui évolue dans le temps — une date passée (§14), un plan tiré au
lancement (§5) ; un plan à créneaux fixes porte sa propre durée. Il montre
60 min, ce que le lancement compte sans réponse. La durée donnée devient
celle de la course inconnue, ou une session de cette durée pour une session
ouverte, toujours marquée estimée. **La session ne s'arrête pas là** : la
météo cesse d'évoluer, ce que l'infobulle du champ dit.

**Un `SessionSpan` estimé doit être visuellement distinct** — pointillés, gris
atténué — et accompagné d'une ligne disant que la bascule peut se décaler de
quelques minutes. Ne jamais présenter une estimation comme une durée.

**L'absence d'historique est le cas normal à l'import d'un championnat.** Un
championnat téléchargé amène des circuits et des voitures sur lesquels on n'a
jamais roulé : toutes ses manches s'afficheront d'abord en course indéterminée.
Cet état n'est pas un cas dégradé, c'est le premier qu'on voit — la bande doit y
rester lisible et soignée.

### 2.3 Le piège du rebouclage

`base-schedule` reboucle **toujours** : `slotIndex % #weatherTypes + 1`. Si le
lancement dépasse la durée totale du plan, le temps repart au premier créneau —
une course prévue sous la pluie peut finir au soleil.

Un plan destiné à une course doit soit finir par un créneau généreux, soit passer
par `pureCtrl`, seul à savoir ne pas boucler (`control.loop`). La validation
remonte `PlanShorterThanLaunch` quand la durée totale du plan est inférieure à la
fin du dernier `SessionSpan`.

---

## 3. Les contrôleurs connus

**Décision : liste fermée, codée explicitement. Pas de moteur générique.**

Content Manager génère ses panneaux en interprétant un mini-langage déclaratif
placé dans les commentaires du `settings.ini` de chaque contrôleur. C'est robuste
et universel, mais le résultat est un formulaire technique — exactement ce que
Pit Box veut éviter.

Le jeu de contrôleurs est stable depuis des années et tient en sept entrées. Les
coder explicitement permet une interface sur mesure ; le coût est qu'un
contrôleur tiers inconnu n'aura pas de réglages. Compromis assumé.

| Id dossier | `NAME` | Rôle | Réglages |
|---|---|---|---|
| `base` | Default | Météo fixe, prise des paramètres de la course | aucun |
| `base-schedule` | Schedule | Créneaux de durée égale | 7 clés |
| `base-live` | Live | Météo réelle via un fournisseur en ligne | 4 clés |
| `pureCtrl` | Pure | Plans dynamiques pilotés par l'app Pure Planner | 7 clés |
| `pureCtrl static` | Pure Static | Météo fixe, compatible Pure Planner | aucun |
| `sol2` | Sol 2.5 (Sol Planner) dynamic | Plans dynamiques pilotés par l'app Sol Planner | 3 clés |
| `sol2static` | Sol 2.5 (Sol Planner) static | Météo fixe, compatible Sol Planner | aucun |

Les trois `base*` sont livrés avec CSP : **toujours présents**. Les deux
`pureCtrl*` n'existent que si Pure est installé, les deux `sol2*` que si Sol
l'est. Pure et Sol sont du même auteur et se répondent exactement : `pureCtrl` ↔
`sol2`, `pureCtrl static` ↔ `sol2static`. `sol`, le contrôleur 2.0 que Sol livre
encore à côté de `sol2`, relève du contrôleur inconnu (§3.4).

**`base-schedule` et `pureCtrl` sont les seuls contrôleurs qui jouent un plan
Pit Box** (§11) : `base-schedule` directement, `pureCtrl` par un plan écrit pour
la session (§4.2). Tous les autres jouent une météo fixe, ou les plans de leur
propre app. Sans Pure ni Sol, aucune fonctionnalité de l'écran ne disparaît ;
avec Pure, Pit Box gagne la lecture de ses plans (§4.1) et les créneaux que
`base-schedule` ne sait pas jouer.

**Les plans de Sol Planner ne sont pas lus** : `.ini` indexés dans
`apps/python/sol_planner/plans/`, avec une durée par segment. Ce serait le
symétrique du §4.1, mais un second format pour un besoin que personne n'a
exprimé — extension possible.

### 3.1 Pure Static — à retenir pour les championnats

Son manifeste dit, mot pour mot :

> *static compatible weather controller for Pure Planner app. Use for static CM
> weather, real condition and Careers/Championships*

L'auteur de Pure recommande donc explicitement ce contrôleur pour une météo fixe
et pour les championnats. **Quand Pure est installé, une météo fixe doit cibler
`pureCtrl static` plutôt que `base`** (§11). L'utilisateur ne voit rien de ce
choix.

**Mais dans CM, ce choix n'appartient pas au preset.** Une météo fixe s'y
enregistre `WeatherId = "*<ac.WeatherType>"` (`"*7"` pour Rain), sans contrôleur :
CM y ajoute celui que l'utilisateur a coché dans un réglage global (menu Weather ›
Static › Controllers : Default ou Pure Static). Relevé le 2026-11-22 : le même
preset `"*7"` a produit `__CM_WEATHER_CONTROLLER=pureCtrl static` parce que ce
réglage était sur Pure Static. Pour imposer `pureCtrl static` depuis Pit Box, il
faudrait l'envoyer sous la forme d'un contrôleur (§11.1) — **non essayé** ; d'ici
là, la règle ci-dessus dépend du réglage de CM chez l'utilisateur.

**Décision : Pit Box respecte ce réglage de CM** et n'impose aucun contrôleur à
une météo fixe. Le choix entre `base`, `pureCtrl static` et `sol2static` est un
choix que l'utilisateur a fait dans CM ; le passer outre demanderait un canal
non vérifié, pour un gain qui tient à une recommandation d'auteur. `sol2static`
devrait figurer dans la même liste de CM quand Sol est installé — non vu ici,
Sol n'étant pas installé sur la machine de relevé.

### 3.2 Ce que Pit Box expose, et ce qu'il pilote seul

**`base-live` — trois réglages exposés, un piloté** :

| Clé | Interface |
|---|---|
| `PROVIDER` | **piloté** — `OPENWEATHER`, le défaut du contrôleur |
| `REAL_TEMPERATURE` | case |
| `REAL_WIND` | case |
| `REAL_RAIN` | case |

**`pureCtrl` — deux réglages exposés, cinq pilotés** :

| Clé | Traitement |
|---|---|
| `START_WETNESS` | **exposé** — menu : auto, none, low, wet, slippery, under water |
| `START_PUDDLES` | **exposé** — menu : auto, none, some, more, full |
| `PLAN` | piloté — `<Kind>/<nom>` du plan Pure choisi |
| `LAST_USED` | piloté — `0` dès qu'un plan est nommé |
| `LIVE` | piloté — `0` |
| `AUTOSTART` | piloté — `1` |
| `CM_WEATHER` | **non exposé en v1** — réglage obscur. Laisser le défaut. |

Les entrées `Random Dry`, `Random Rainy`, `Random Bad` et `Random` de
`CM_WEATHER` **ne sont pas exposées** : le générateur du §5 couvre le même
besoin, de façon reproductible et sans dépendre de Pure. Deux chemins pour la
même chose seraient une faute.

**`sol2` — rien d'exposé, puisque Pit Box ne le cible jamais** : il ne joue que
les plans de Sol Planner, que Pit Box ne lit pas (§3). Ses trois clés sont
connues pour le jour où ces plans le seront : `START_WETNESS` et `START_PUDDLES`
ont exactement les listes de `pureCtrl`, et `START_WEATHER` a, valeur pour
valeur, celle de `CM_WEATHER` (comparées sur l'archive Sol 2.2.9). Une seule
table couvrira donc les deux familles.

### 3.3 Réglages qui neutralisent la session

Les manifestes déclarent ce que le contrôleur confisque, parfois sous condition :

```ini
# pureCtrl
FOLLOWS_SELECTED_WEATHER     = 0
FOLLOWS_SELECTED_TEMPERATURE = not SETTINGS/REAL_TEMPERATURE
FOLLOWS_SELECTED_WIND        = not SETTINGS/REAL_WIND
```

Codées en dur, ces règles tiennent en trois lignes et doivent griser les champs
correspondants, avec la cause visible à l'écran :

- `pureCtrl`, `sol2` et `base-live` : les tuiles de condition n'ont plus d'effet ;
- `base-live` avec `REAL_TEMPERATURE` coché : Air et Track °C grisés ;
- `base-live` avec `REAL_WIND` coché : Wind grisé.

`sol2` suit **toujours** les températures et le vent de la session (`1` en dur
dans son manifeste, là où `pureCtrl` porte une condition) : seules ses tuiles se
grisent. Les deux contrôleurs statiques, `pureCtrl static` et `sol2static`,
suivent la météo choisie (`FOLLOWS_SELECTED_WEATHER = 1`) : rien ne se grise.

Sans ce grisage, l'utilisateur règle une pluie qui ne tombera jamais. Le
grisage suffit à le dire : aucune anomalie n'est émise en plus.

### 3.4 Contrôleur inconnu

Un dossier de `extension/weather-controllers/` absent de la liste est **listé
mais sans réglages** : nom et description lus dans son `manifest.ini`, aucun
champ, il tourne avec ses défauts. Dix lignes de code, et personne n'est bloqué.
Ne pas tenter d'interpréter son `settings.ini`.

---

## 4. L'entité

```rust
/// Named library entity, on a par with a saved session.
/// Referenced by id, never copied.
struct WeatherPlan {
    /// Stable generated id, never reused after deletion.
    id: WeatherPlanId,
    /// Display name. Unique at creation; uniqueness is not guaranteed over time.
    name: String,
    /// Free, optional. Tells two similar plans apart.
    description: Option<String>,
    /// Provenance: Pit Box library, or a Pure plan read in read-only mode.
    origin: PlanOrigin,
    /// Explicit slots, or a recipe drawn at launch (§5).
    content: PlanContent,
    /// Loop back to the first slot once the last one has elapsed.
    /// Ignored by base-schedule, which always loops (§2.3).
    loop_at_end: bool,
}

enum PlanContent {
    /// Explicit slots, written by the user.
    Fixed(Vec<WeatherSlot>),
    /// Recipe: slots are drawn at launch, from a seed.
    Generated(WeatherRecipe),
}

enum PlanOrigin {
    /// Created in Pit Box, editable.
    PitBox,
    /// Read from extension/config-ext/PurePlanner/Plans/<kind>/<name>.json.
    /// Read-only: Pit Box never writes a plan of the user (METEO§4.1).
    Pure { kind: PurePlanKind, file_stem: String },
}

enum PurePlanKind { Daycycle, Timed, Stamp }
```

Un plan peut aussi porter `proposed_by`, le nom de l'assistant d'IA qui l'a
proposé par le connecteur (`MCP§9`) : tant qu'il est là, le connecteur peut
réécrire le plan ; tout enregistrement hors du connecteur le retire.

Un `PlanContent::Fixed` ne peut pas être vide : le cas « météo constante » est un
plan à un créneau. Un plan `PlanOrigin::Pure` est toujours `Fixed` du point de
vue de Pit Box — son contenu réel reste chez Pure (§4.1).

**Le multiplicateur de temps ne fait pas partie du plan.** Il appartient à ce qui
est lancé : une session libre porte le sien, un championnat le pose au niveau de
la saison, avec surcharge par manche possible mais repliée. Trois raisons :

- **le couplage serait invisible** : si « Journée sèche » tourne à ×1 et
  « Averse en fin de course » à ×6, changer la météo d'une manche changerait
  aussi la vitesse de l'horloge, sans que rien ne le dise ;
- **un plan est fait pour être réutilisé** d'un contexte à l'autre, alors qu'une
  vitesse d'horloge est un goût du joueur ;
- **Content Manager le place déjà au niveau du championnat** : `timeMultiplier`
  est à la racine du `.champ.json`, et les manches n'en portent aucun. L'import
  mappe donc directement sur la valeur de saison.

**À l'import, `0` se lit comme « non renseigné ».** Les championnats de la
communauté le portent tous à `0`, comme ils portent tous `time: 46800` et
`temperature: 18.0` : ce sont des réglages auxquels leurs auteurs n'ont jamais
touché. Appliquer le défaut de Pit Box, et ne jamais envoyer une horloge arrêtée
dans le preset de lancement.

**Nuance à garder en tête** : `pureCtrl` est le seul contrôleur qui lit le
multiplicateur, ses plans étant exprimés en temps de jeu. Un plan Pure joué à ×6
ne se déroule pas comme à ×1. Ce n'est pas une raison de remettre la valeur dans
le plan, mais c'en est une de l'afficher près du sélecteur de plan quand la cible
résolue est Pure.

**Et un plan Pure porte son propre multiplicateur.** Le fichier d'un plan
contient `control.timemulti`, éditable dans Pure Planner, dont le code se sert
pour piloter la progression du plan — direction du temps comprise
(`v * math.abs(_l_Bay.control.timemulti)`). Deux valeurs sont donc en présence :
celle de `race.ini`, que `pureCtrl` transmet à Pure Planner pour information
(`CM.initDateTime.timemulti`), et celle du plan. **Celle du plan l'emporte**,
vérifié en jeu (2026-11-30, §4.2) : avec ×10 dans CM et `timemulti: 1` dans le
plan, l'heure du jeu avance à ×1 et les bascules tombent à l'heure du plan.
Conséquence : afficher le multiplicateur près du sélecteur ne doit pas laisser
croire qu'il s'applique — un plan Pure est maître de son horloge. Ordre de
grandeur relevé sur des plans de la communauté : les deux plans « 24 h du
Mans » portent `timemulti: 17`, soit une journée en un peu moins d'une
heure et demie.

### 4.1 Plans Pure — les plans de l'utilisateur en lecture seule

Chemin : `extension/config-ext/PurePlanner/Plans/<Daycycle|Timed|Stamp>/<nom>.json`.
Le champ `PLAN` de `pureCtrl` vaut `<Kind>/<nom>`, sans extension — Pure ajoute
`.json` lui-même.

Structure identique pour les trois types, seul `control.type` change :
`1 = daycycle, 2 = timed, 3 = stamp, 4 = live, 5 = database`. Les segments sont
dans `container[].data`, avec un `timestamp` (heure de jeu, en secondes Unix), un
`duration` et un objet `weather` d'environ 35 champs.

Relevé sur trois plans `stamp` téléchargés sur Overtake (2026-11-22) :

- un plan `stamp` se lit par ses **horodatages** : ils couvrent une journée
  (23,5 h à 24 h), à intervalles irréguliers de 5 à 540 minutes ;
- la condition d'un segment, `weather.index`, est un identifiant
  **`ac.WeatherType`** (15 = Clear, 7 = Rain…), et non l'index 1-based du réglage
  `CM_WEATHER` de `pureCtrl` (§7) : le fichier de plan et le réglage du
  contrôleur n'emploient pas le même encodage ;
- la valeur `100` y apparaît une fois, hors de la table du §7 : son sens n'est
  pas établi.

Chaque segment porte sa `duration` en secondes, égale à l'écart avec
l'horodatage suivant ; **la durée d'un plan est la somme de ses segments**.
Vérifié aussi sur un plan `daycycle` (le `last_used.json` de Pure, un segment de
24 h) ; aucun plan `timed` n'a encore été vu.

Pit Box en lit le nom, le nombre de segments, la durée totale, le rebouclage
(`control.loop`) et l'horloge (`control.timemulti`), pour affichage et pour
`resolve_controller`. `last_used.json`, à la racine de `Plans/`, est la copie
de travail de Pure et n'est pas listé ; un fichier illisible non plus, avec une
trace dans le journal ; le plan de session que Pit Box écrit (§4.2) non plus.
Une session désigne un plan Pure par `pure:<Kind>/<nom>`. **Il ne convertit pas
ces segments en `WeatherSlot`**, et **ne modifie, ne renomme ni ne supprime
jamais un plan de l'utilisateur**. Un plan `PlanOrigin::Pure` est joué par
Pure, pas recompilé.

**Revirement (2026-11-30) : Pit Box écrit désormais un fichier dans ce
dossier**, un seul, le sien (§4.2). L'interdiction précédente reposait sur
l'argument « trente-cinq champs qui sont le modèle interne de Pure, susceptible
de changer à chaque version ». Le code de Pure le dément : son chargeur part de
ses propres défauts et ne recopie que les clés qu'il connaît, si bien qu'un plan
partiel survit à l'ajout comme au retrait d'un champ. Ce qui reste interdit, et
pourquoi : toucher aux plans de l'utilisateur, qui sont son travail.

Le groupe disparaît en silence si les dossiers sont vides ou absents — cas
nominal.

### 4.2 Un plan Pit Box au format Pure

Ce que Pit Box écrit pour faire jouer à `pureCtrl` les créneaux que
`base-schedule` ne sait pas jouer (§11).

**Un seul fichier, à nom réservé** : `Plans/Stamp/pitbox-session.json`. C'est un
produit de compilation, pas une entité : réécrit en entier avant chaque
lancement qui en a besoin, jamais listé parmi les plans Pure, jamais relu. Il
reste en place entre deux lancements (Pure Planner le montre dans sa liste).
Pit Box le marque d'une clé `pitbox`, que Pure ignore, et **n'écrit jamais par
dessus un fichier de ce nom qui ne porte pas la marque** : un plan que
l'utilisateur aurait enregistré sous ce nom reste le sien, et les créneaux
retombent alors sur ce que `base-schedule` sait jouer. Un échec d'écriture
refuse le lancement plutôt que de laisser Pure jouer le plan d'un autre.
Pas de sauvegarde ni de restauration (règle d'or n°5) : aucun fichier du jeu
n'est remplacé.

**Le chargeur de Pure tolère un fichier partiel.** Il construit d'abord tous les
champs d'un segment avec ses défauts, puis ne recopie que les clés qu'il
connaît : un champ absent prend le défaut de Pure, un champ en trop est ignoré.
L'argument du §4.1 (« un modèle interne susceptible de changer ») ne vaut donc
pas pour un plan qui n'écrit que des champs stables.

Vérifié en jeu (2026-11-30, un plan `stamp` de trois segments de 3, 2 et
5 minutes, désigné par `PLAN = Stamp/<nom>` et `LAST_USED = 0`) :

- **Pure joue un plan nommé à durées inégales**, chaque bascule à son heure ;
- **le plan impose l'heure de la session** : la session réglée à 10:00 dans CM
  a démarré à 14:00, l'heure du premier segment ;
- **le plan impose son multiplicateur** (§4) ;
- **`control.loop: false` est respecté** : à la fin du plan, la météo reste
  sur le dernier segment.

D'où les règles du plan construit :

- `control.type = 3` (`stamp`) : Pure étire un plan `daycycle` (type 1) pour
  qu'il dure 24 h ;
- le premier horodatage est **l'heure de départ de la session**, en heure locale
  du circuit écrite comme de l'UTC (le plan « Le Mans 2020 », parti à 14:30
  locales, porte 14:30 UTC) ; chaque suivant vaut le précédent plus sa durée ;
- `control.timemulti` est **le multiplicateur de la session**, sinon celui que
  l'utilisateur a choisi serait ignoré ;
- les durées d'un plan `stamp` sont **en secondes de jeu** : un créneau de
  N minutes réelles dure N × 60 × multiplicateur ;
- chaque segment porte l'`index` (`ac.WeatherType`) et les huit valeurs du
  preset de Pure pour cette condition (pluie, vent, humidité, brume), lues
  dans `WeatherPresets/Default_WeatherPresets.json` à chaque lancement, jamais
  recopiées. Sans elles, un segment `Rain` serait sec : les défauts du
  chargeur sont ceux d'un ciel clair. Températures et direction du vent sont
  celles de la session (sans température de piste, celle de l'air ; sans date,
  celle du jour) ; rien d'autre n'est écrit ;
- une condition sans preset chez Pure (`Cold`, `Hot`), ou une table illisible,
  ne donne pas de plan : rien n'est inventé.

---

## 5. Plans générés — les intentions

Une météo dont on connaît le script n'est pas une météo. S'adapter à ce qui
arrive fait partie de la course : un plan peut donc décrire **une intention**
plutôt qu'une suite de créneaux.

### 5.1 Le tirage appartient à Pit Box, pas au contrôleur

Pure sait tirer au sort en interne (`Random Dry`, `Random Rainy`,
`PLAN = Timed/random`). Pit Box ne s'en sert pas, pour trois raisons :

1. **Un championnat deviendrait injouable** : deux pilotes de la même manche
   n'auraient pas la même météo.
2. **L'archive mentirait** : rien n'écrirait nulle part sous quelle pluie on a
   roulé.
3. **Cela exclurait ceux qui n'ont pas Pure**, c'est-à-dire le cas par défaut.

Pit Box tire donc les créneaux **juste avant de composer le preset de
lancement** (§11.1). Le jeu reçoit
un plan parfaitement ordinaire, que n'importe quel contrôleur sait jouer. Du
point de vue du pilote l'effet est identique : il ne sait ni ce qui va tomber, ni
quand.

### 5.2 La recette

```rust
struct WeatherRecipe {
    intent: WeatherIntent,
    /// 0.0 = the weather barely moves; 1.0 = it changes often.
    volatility: f32,
    /// Target total duration, in minutes. None = derived from the timeline (§2).
    target_duration_min: Option<u16>,
}

enum WeatherIntent {
    /// Fair: clear to partly cloudy sky. Never rain.
    Dry,
    /// Overcast: cloudy to threatening, a few drops possible.
    Overcast,
    /// Wet: it will rain. Intensity and timing unknown.
    Wet,
    /// Unpredictable: the whole vocabulary is allowed.
    Unpredictable,
}
```

Deux contrôles seulement à l'écran : l'intention et un curseur de variabilité.

### 5.3 Garanties

Ce sont elles qui rendent les intentions honnêtes. Elles ne sont pas négociables
au tirage :

- `Dry` ne produit **jamais** de condition pluvieuse, crachin compris : de
  `Clear` à `Broken clouds` ;
- `Wet` produit **au moins un** créneau de vraie pluie (`Light rain` ou pire, le
  crachin ne compte pas) ; sinon la promesse n'est pas tenue ;
- `Overcast` peut produire du crachin, jamais de pluie soutenue ni d'orage : de
  `Broken clouds` à `Drizzle` ;
- `Unpredictable` couvre toute l'échelle du §5.4.

### 5.4 Le tirage

```rust
/// Deterministic: same recipe + same seed + same timeline → exactly the same
/// slots. Pure, testable.
fn generate_slots(
    recipe: &WeatherRecipe,
    seed: u64,
    timeline: &[SessionSpan],
) -> Vec<WeatherSlot>;
```

**Le tirage ne doit pas bouger d'une version à l'autre** : une graine archivée
doit rejouer la même météo après une mise à jour. Il repose donc sur un
générateur dont la suite est fixée par l'algorithme (SplitMix64), jamais sur
celui d'une bibliothèque, et un test épingle un tirage précis. Changer le tirage
change toutes les courses générées archivées : cela ne se fait que volontairement.

Les conditions sont ordonnées sur une **échelle de sévérité** qui sert à la fois
à borner les intentions et à calibrer les sauts :

```
Clear < Few clouds < Scattered clouds < Broken clouds < Overcast clouds
      < Light drizzle < Drizzle < Heavy drizzle
      < Light rain < Rain < Heavy rain
```

- La **variabilité** fixe le nombre de créneaux (faible : 1 à 2 ; forte : 4 à 5)
  **et** l'écart maximal entre deux créneaux consécutifs sur cette échelle
  (faible : un cran ; forte : jusqu'à quatre). À variabilité faible, la météo
  glisse ; à variabilité forte, elle peut sauter.
- La durée totale suit `target_duration_min`, sinon la fin du dernier
  `SessionSpan`, sinon 60 minutes. Une course de durée inconnue (aucun
  historique) compte pour une heure après les sessions qui la précèdent : viser
  la fin de la qualification laisserait toute la course au rebouclage. Un
  lancement long reçoit autant de créneaux qu'il en faut pour être couvert, dans
  la limite de cinq sans Pure.
- **Sans Pure, le résultat est toujours jouable par `base-schedule`**, livré
  avec CSP : au plus cinq créneaux de durée égale, chacun de 1 à 30 minutes.
  Au-delà de 150 minutes, le plan reboucle donc, et la validation le dit
  (`PlanShorterThanLaunch`).
- **Avec Pure, le tirage est libre** (`pureCtrl` installé et le plan de session
  capable de porter toutes les conditions de l'intention, §4.2) : des créneaux
  de durées différentes, au moins un par heure de lancement et jusqu'à 48, qui
  couvrent tout le lancement — rien ne reboucle. Les conditions suivent la même
  marche que sans Pure ; seuls le nombre et les durées changent, la variabilité
  rapprochant (faible) ou écartant (forte) les durées entre elles. Ce tirage
  est épinglé à part. **La même graine tire donc autre chose selon que Pure est
  installé ou non** : une manche rejoue telle qu'elle a couru sur la même
  installation.
- Si `Wet` n'a tiré aucune pluie, un créneau est relevé à la pluie et ses voisins
  juste assez pour que l'écart maximal reste tenu.

**Pas d'indices climatiques en v1.** Les deux règles envisagées (pas de neige en
été, neige possible en hiver au-delà de 45° de latitude) n'auraient rien à
exclure : l'échelle ci-dessus ne contient ni neige ni grésil. Elles viendront
avec la première condition qui en a besoin.

Une météo « réaliste » fondée sur une vraie table climatique par latitude et par
mois est une extension souhaitable mais **hors v1** : une météo qui se prétend
réaliste et se trompe est pire qu'un aléatoire assumé. Les quatre intentions ne
promettent rien qu'elles ne tiennent.

### 5.5 La graine

La graine n'appartient pas au plan — sinon il donnerait toujours le même tirage —
mais au contexte qui le référence (§12) :

```rust
enum WeatherSeed {
    /// Drawn at every launch: the surprise is renewed.
    Fresh,
    /// Fixed: every driver of the same launch gets the same draw.
    Fixed(u64),
}
```

Une session libre utilise `Fresh`. **Un lancement de championnat doit utiliser
`Fixed`** : c'est ce qui réconcilie l'incertitude et la compétition. La
validation émet `UnseededGeneratedPlan` quand un contexte de championnat
référence un plan généré sans graine fixée.

**Une graine s'enregistre en texte décimal, jamais en nombre JSON** : l'interface
lit les nombres JSON en flottants, qui arrondissent un `u64` au-delà de 2^53, et
une graine relue arrondie ne rejoue plus la course qu'elle archive.

**Une manche stocke une graine ; chaque lancement en dérive la sienne.**

```rust
/// Deterministic and stable over time. Do not use the standard library's
/// default hasher, whose stability across versions is not guaranteed:
/// an archive must stay replayable after a Pit Box update.
fn derive_launch_seed(round_seed: u64, launch_index: u8) -> u64;
```

Sans cette dérivation, un sprint et une course du même week-end qui référencent
le même plan généré tirent **exactement la même météo** — deux jours identiques,
c'est-à-dire précisément ce que la descente de la référence au lancement
cherchait à éviter. Avec elle, la manche ne stocke qu'une valeur, tous les
pilotes voient la même chose, et les jours diffèrent.

La graine effectivement utilisée — celle du lancement, après dérivation — est
archivée avec le `CompiledWeather` (§12) : une course est rejouable à l'identique.

### 5.6 Ce que l'écran montre — et ne montre pas

**Les créneaux tirés ne sont jamais affichés avant le lancement.** Les montrer
tuerait l'objet même de la fonctionnalité. L'écran affiche l'intention :

```
WEATHER PLAN   [ Pluie incertaine              ▾ ]
               Dynamique · la pluie arrivera, intensité et moment inconnus
```

La bande des sessions (§2.2) reste, elle ne dépend pas de la météo. La bande des
créneaux cède la place à cette ligne.

Après la course, l'archive affiche ce qui est réellement tombé.

---

## 6. Le créneau

```rust
struct WeatherSlot {
    /// Closed vocabulary, see §7.
    condition: WeatherCondition,
    /// Duration in minutes. 1..=1440.
    duration_min: u16,
}
```

**Durées inégales autorisées dans le modèle**, même si tous les contrôleurs ne
savent pas les jouer (code `UnequalSlotDurations`). Le modèle décrit ce que
l'utilisateur veut ; la validation dit ce qui est jouable avec ce qui est
installé.

**Extensions prévues, hors v1** : intensité de pluie, température et vent par
créneau, durée de transition. À ajouter en `Option<…>` pour que les plans
existants restent valides.

---

## 7. Vocabulaire des conditions

`WeatherCondition` est un enum fermé aligné sur `ac.WeatherType` de CSP.
**Stocker l'enum, jamais l'entier** : les deux contrôleurs cibles n'utilisent pas
le même encodage, et c'est un piège vérifié.

| Condition | `base-schedule` | `pureCtrl` (`CM_WEATHER`) |
|---|---|---|
| Clear | 15 | 2 |
| Few clouds | 16 | 3 |
| Scattered clouds | 17 | 4 |
| Broken clouds | 18 | 6 |
| Overcast clouds | 19 | 7 |
| Windy | 31 | 5 |
| Light rain | 6 | 17 |
| Rain | 7 | 18 |
| Heavy rain | 8 | 19 |

`base-schedule` emploie les identifiants réels de `ac.WeatherType`. `pureCtrl`
emploie un **index 1-based dans sa propre liste**, qu'il reconvertit lui-même
(table dans `extension/weather-controllers/pureCtrl/CM-Drive.lua`). Les deux
tables complètes se lisent dans le `settings.ini` de chaque contrôleur et doivent
être extraites de là, jamais recopiées à la main.

**À l'import d'un `.champ`, même règle pour une autre raison.** L'entier
`weather` d'une manche de Content Manager est un index dans la liste des météos
installées *chez l'auteur du championnat* : il ne désigne rien chez un autre
joueur. C'est la chaîne du fichier `.champ.json` qui fait foi
(`sol_02_few_clouds`, `3_clear`), rapprochée du nom de dossier de météo pour
retrouver la `WeatherCondition`. L'entier est ignoré.

---

## 8. Ce qui n'est pas dans le plan

Volontairement absents, parce qu'ils appartiennent à la session :

- **date et heure de départ** — un plan lié à 06:30 ne sert qu'à 06:30 ;
- **températures air et piste**, **vent** — `base-schedule` les prend de la session ;
- **état de piste** (grip) — entité distincte ;
- **circuit** — un plan vaut pour n'importe quel circuit ; la validation dit si
  ce circuit-là le supporte ;
- **durées des sessions** — elles viennent du `SessionSetup` (§2.2) ;
- **la graine** — elle appartient à la référence (§5.5, §12) ;
- **le multiplicateur de temps** — il appartient à ce qui est lancé : la session,
  ou la saison pour un championnat (§4).

**Promotion sans perte** : la condition est la seule valeur qui migre de la météo
simple vers le plan.

**La météo simple n'est pas une entité de bibliothèque.** C'est un `WeatherPlan`
anonyme à un créneau, stocké dans la session. La promotion consiste à lui donner
un nom et à le publier.

**Seule exception : la météo d'une date passée** (§14). Elle fixe aussi la date,
la température de l'air et le vent de la session, ceux de l'heure du départ ce
jour-là : rejouer la météo d'un 25 août 1991 avec la température d'aujourd'hui
n'aurait pas de sens. Ici, la session *est* la date.

---

## 9. Interface — trois intentions

Cadrage, non normatif sur le détail visuel. Trois onglets couvrant les cinq
contrôleurs sans jamais écrire le mot « contrôleur ».

| Onglet | Question | Contenu |
|---|---|---|
| **Simple** (défaut) | quelle météo ? | les tuiles de condition, un clic |
| **Plan** | comment évolue-t-elle ? | sélecteur de plan + bande (§2.2) ou ligne d'intention (§5.6) |
| **Réelle** | météo réelle | **Maintenant** : fournisseur + trois cases (§3.2) ; **À une date** : une date, puis l'archive (§14) |

Le sélecteur de l'onglet Plan est groupé, sur le modèle retenu pour l'état de
piste :

```
MES PLANS        les WeatherPlan de la bibliothèque, fixes et générés
DEPUIS PURE      les plans lus dans PurePlanner (lecture seule, groupe absent si vide)
```

Quand un plan `PlanOrigin::Pure` est choisi, `START_WETNESS` et `START_PUDDLES`
apparaissent sous le sélecteur.

La bascule Simple → Plan ne perd rien : la condition choisie en Simple devient le
premier créneau. L'**éditeur de plans** est un écran de bibliothèque séparé ;
l'écran de session ne fait que choisir.

### 9.1 Ce qui est construit

- **Simple et Plan**, en bascule en tête du bloc Conditions. Une session qui
  nomme un plan est en Plan, d'où qu'elle vienne (preset de type, session
  enregistrée) ; revenir à Simple retire la référence et rend la main aux
  tuiles. Un aller-retour Simple → Plan redonne le plan qui était choisi, tant
  que l'écran de session reste ouvert. Air, piste, vent, état de piste, heure et saison restent sous les
  deux, inchangés.
- **Avec CSP, Simple envoie une condition, pas un dossier.** Chaque tuile part
  en `"*<id>"`, et CM y associe le contrôleur choisi dans son réglage global
  pour les météos fixes (Default ou Pure Static, §3.1) : Pit Box ne l'impose
  pas. La pluie, l'orage et la neige ne dépendent donc plus des dossiers
  installés. **Les 33 conditions de CSP sont toutes à l'écran**, rangées par
  familles (ciel, visibilité, pluie, orages, neige et grésil, température),
  chacune un bouton compact, icône à gauche du nom ; elles remplacent les huit
  tuiles, qui en sont un sous-ensemble. Une tuile retenue par une session ou un
  preset allume la condition qu'elle désigne (`storm` → `thunderstorm`). Air et
  vent y sont proposés d'après la tuile la plus proche. **Sans CSP**, les huit
  tuiles seules, sous la même forme, choisissent un dossier installé.
- **En Plan** : la liste des plans de la bibliothèque, la bande à deux étages
  (§2.2 — créneaux en haut, sessions en bas, la course en pointillés quand elle
  est estimée, comptée pour une heure quand elle est inconnue), et les anomalies
  du §10.1, calculées par la même validation que le lancement : `Blocking` en
  rouge, `Warning` en jaune, `Info` en note. Un plan généré montre son
  intention et sa promesse à la place des créneaux (§5.6). Un plan disparu
  reste affiché sous son dernier nom, suivi de « (introuvable) ».
- **L'éditeur s'ouvre en fenêtre par-dessus l'écran de session** (« Plans… »),
  et d'office quand on passe en Plan sans aucun plan : la liste à gauche, le plan
  à droite — nom, créneaux ou intention, bande. **Une durée par créneau** (§6) :
  `base-schedule` joue des durées inégales découpées par leur PGCD, Pure les
  autres (§11). L'éditeur ne juge pas si l'installation les joue : le
  sélecteur du plan le dit, par la même validation que le lancement.
  « Utiliser pour cette session » enregistre et choisit le plan.
- **Le plan choisi fait partie du preset de chaque type de session** : il
  survit au changement de type et au redémarrage.
- **Air et vent proposés d'après le plan**, par la même règle que les tuiles :
  la météo de son premier créneau — le temps qu'il fait quand on prend la
  piste —, ou pour un plan généré une condition typique de son intention
  (beau temps → dégagé, couvert → couvert, pluie → pluie légère, imprévisible
  → couvert). Changer de plan propose à nouveau ; une correction tient jusque-là.
  Pas de température par créneau dans le plan : `base-schedule` garde l'air et
  le vent de la session fixes pendant tout le lancement, il ignorerait ces
  valeurs.
- **« Piste °C » est éteint en Plan** : `base-schedule` recalcule la
  température de piste en continu, à partir de l'air, de la météo du créneau et
  de l'heure (`weatherUtils.setRoadTemperature` de CSP), et `pureCtrl` la remet
  à l'air × 1,4 avant de suivre les valeurs du plan Pure. La valeur saisie
  serait écrasée ; une infobulle le dit.
- **Le groupe « Depuis Pure »** apparaît dans la liste quand Pure a des plans
  enregistrés. Un plan Pure se résume en une ligne (segments, durée, horloge
  quand elle n'est pas ×1) et montre ses deux options de départ, piste mouillée
  et flaques, `auto` par défaut. Il ne propose ni air ni vent : il porte les
  siens. Ses options de départ font partie du preset de chaque type.
- **L'onglet Réelle, à « Maintenant », c'est « maintenant, sur ce circuit »** : la météo réelle par
  `base-live` et **l'heure et la date réelles du circuit**, prises à son fuseau
  horaire, heure d'été comprise (à défaut, celui de sa longitude). `base-live`
  ne nourrit que le ciel : avec l'heure de la session, la météo d'aujourd'hui
  tomberait sous le soleil d'un autre jour. L'heure est reprise au lancement ;
  l'écran la montre. Un circuit sans position connue garde l'heure de la
  session. Trois interrupteurs restent — température, vent et pluie réels, tous
  allumés par défaut comme dans le contrôleur, qui embarque ses propres clés
  d'API. **La source n'est pas proposée** : dans le code de `base-live`, le
  réglage « Open-Meteo » appelle Weatherbit, si bien que le seul vrai choix était
  OpenWeather ou Weatherbit, rien qui serve un pilote.
- **L'écran montre la météo réelle du moment au circuit**, lue chez Open-Meteo
  (gratuit, sans clé) : condition, température et vent, précédés de « ≈ », et
  la source nommée (licence CC BY). Lue à l'ouverture de l'onglet et au
  changement de circuit, puis toutes les 15 minutes — le rythme auquel
  Open-Meteo renouvelle ses valeurs. Ce que les interrupteurs confient à la
  météo réelle s'écrit dans la session : l'air et la piste (que `base-live` met
  à la température de l'air) si la température réelle est demandée, le vent si
  le vent réel l'est ; les champs, éteints, montrent donc ces valeurs, qui
  servent aussi de repli si le jeu ne joint pas son service. **C'est une
  indication, pas une promesse** : en course, `base-live` interroge OpenWeather
  avec sa propre clé, que Pit Box ne peut pas utiliser, et deux services ne
  donnent jamais exactement les mêmes valeurs. L'heure du circuit, elle, suit à
  la minute. Sous la lecture, **le lieu** : la ville et le pays que nomme le
  `ui_track.json` du circuit, à défaut ses coordonnées. Un circuit sans
  position connue le dit en ces termes ; sans réponse d'Open-Meteo, une ligne
  le dit et rappelle que le jeu demande la météo de lui-même au lancement. Rien
  n'est inventé. Ce n'est pas un plan : rien
  n'est tiré ni programmé, le lancement l'envoie tel quel, et il l'emporte sur un
  plan si une session portait les deux. Il est validé comme un plan (CSP absent
  ou `base-live` absent bloquent ; la pluie réelle vérifie RainFX) et gardé dans
  le preset de chaque type.
- **Ce que la session ne décide plus est éteint**, avec une infobulle (§3.3) :
  la piste dès qu'un plan tourne, et en météo réelle quand la température ou la
  pluie réelles sont demandées — `base-live` ne garde sinon que la valeur de la
  session —, l'air quand la température réelle est demandée, le vent quand le
  vent réel l'est. En Live, l'heure, la date et la saison aussi ; la saison
  allumée est celle de la date réelle, par son mois (hémisphère nord, comme les
  dates des tuiles de saison).
- **Ce que la météo réelle recouvre est rendu quand on la quitte.** Quitter
  « Maintenant », vers Simple, Plan ou « À une date », rend l'heure choisie par
  le joueur ; quitter la météo réelle rend aussi sa date et sa saison. L'air, la
  piste et le vent suivent l'heure rendue, sauf une valeur saisie à la main, qui
  revient telle quelle. Une heure choisie sous « À une date » est celle du
  joueur : elle reste. Comme les autres choix mis de côté, tout cela dure tant
  que l'écran de session reste ouvert : quitté en « Maintenant », l'écran
  retrouve au retour l'heure du circuit.
- **Pas encore construit** : l'éditeur comme entrée de la bibliothèque — il
  n'existe que depuis l'écran de session.

---

## 10. Validation

Scindée en deux : **la collecte lit le disque, la validation est pure.**

```rust
/// Reads the disk. Never fails: what cannot be read is reported absent.
/// `track_id` is the track folder, without layout.
fn collect_weather_context(ac_root: &Path, track_id: &str) -> WeatherContext;

/// Pure: no disk access, no clock, deterministic.
/// For a generated plan, validates the recipe — without having to draw.
fn validate_weather_plan(
    plan: &WeatherPlan,
    ctx: &WeatherContext,
    timeline: &[SessionSpan],   // empty when the calling context has none
    usage: PlanUsage,           // FreeSession | Championship
    seed: WeatherSeed,          // the one the launch's reference carries (§12)
) -> Vec<WeatherPlanIssue>;
```

La collecte ne lit que le dossier d'AC : les relevés du §11.1 ont montré que
Pit Box n'a rien à lire ni à écrire dans `Documents\Assetto Corsa` pour la
météo. CSP range ses configs de circuit par dossier, sans layout
(`loaded/spa.ini`).

```rust
struct WeatherContext {
    /// CSP build (`SHADERS_PATCH_BUILD` of `extension/config/data_manifest.ini`),
    /// None = CSP missing.
    csp_version: Option<u32>,
    /// One per folder of extension/weather-controllers/, named by the
    /// `[ABOUT] NAME` of its manifest.ini, or by the folder without one.
    controllers: Vec<ControllerInfo>,
    track: TrackWeatherSupport,
}

struct ControllerInfo {
    /// Folder name: "base", "base-schedule", "pureCtrl", …
    id: String,
    /// [ABOUT] NAME of the manifest.
    display_name: String,
    /// Known from §3, or unknown (listed without settings).
    known: Option<KnownController>,
}

enum RainFxSupport {
    Supported,            // [RAIN_FX] section found
    NotSupported,         // CSP config present, no [RAIN_FX]
    ConfigNotDownloaded,  // no CSP config: track never launched
}
```

Ordre de recherche de `[RAIN_FX]`, le premier trouvé gagne :

1. `extension/config/tracks/loaded/<track_id>.ini`
2. `<track>/extension/ext_config.ini`

Aucun des deux → `ConfigNotDownloaded`, à distinguer de `NotSupported` : le
premier se répare, le second non.

Un plan généré dont l'intention **peut** produire de la pluie (`Wet`,
`Overcast`, `Unpredictable`) déclenche les contrôles de pluie au même titre qu'un
plan fixe qui en contient.

**Un appel par lancement, jamais un pour la saison.** `WeatherContext` dépend du
circuit et `timeline` du nombre de tours : un plan posé comme défaut d'un
championnat n'est pas validé une fois pour toutes, il l'est sur chaque lancement
de chaque manche. `PlanShorterThanLaunch` en particulier change de réponse d'une
manche à l'autre — trois tours au Nürburgring et vingt à Roskilde ne durent pas
la même chose. L'éditeur de championnat remonte les anomalies sur la carte de la
manche concernée.

### 10.1 Anomalies

```rust
struct WeatherPlanIssue {
    code: IssueCode,
    severity: Severity,
    /// Slot concerned, when the issue is local. None for a generated plan.
    slot_index: Option<usize>,
    remedy: Option<Remedy>,
}

enum Severity {
    Blocking,  // prevents the launch
    Warning,   // the launch goes ahead, the result won't be the one asked for
    Info,      // information, nothing broken
}

enum IssueCode {
    CspMissing,                 // Blocking
    RainNotSupportedByCsp,      // Warning — CSP version too old
    TrackHasNoRainFx,           // Warning — rain without visual effect on this track
    TrackConfigNotDownloaded,   // Warning — fixable
    NoControllerForPlan,        // Blocking — no installed controller can play it
    PurePlanButPureMissing,     // Blocking — Pure plan referenced, Pure uninstalled
    UnseededGeneratedPlan,      // Blocking in a championship — seed not fixed (§5.5)
    UnequalSlotDurations,       // Blocking — no controller plays these durations, even cut (§11)
    TooManySlots,               // Blocking — base-schedule caps at 5, and no controller takes more
    SlotDurationOutOfRange,     // Blocking — outside 1..=30 min, and no controller takes it
    PlanShorterThanLaunch,      // Warning — the plan loops before the end (§2.3)
    RaceDurationUnknown,        // Info — no history, race not estimated
}

enum Remedy {
    ForceTrackConfigDownload { track_id: String },
    EqualiseSlotDurations,
    ReduceSlotCount { max: u8 },
    ExtendLastSlot { to_min: u16 },
    FixSeed,
    InstallController { id: String },
}
```

**Pas de champ texte dans `WeatherPlanIssue`.** Le message est dérivé du `code`
côté interface : les anomalies restent comparables, testables et traduisibles, et
le MCP reçoit des données plutôt que des phrases.

**La validation ne bloque pas le lancement**, sauf sur `Blocking`. Une pluie sans
`[RAIN_FX]` tombe quand même, elle ne mouille simplement pas la piste
visuellement.

Précisions sur quelques codes :

- **Durées inégales, plus de cinq créneaux, créneau hors de 1 à 30 minutes :
  chacun bloque, quand aucun contrôleur ne joue le plan** — ni `base-schedule`,
  même après découpage par PGCD (§11), ni `pureCtrl` par un plan écrit (§4.2).
  Rien ne peut alors partir « en dégradé ». Un plan qu'un contrôleur joue ne
  lève aucune de ces anomalies, durées inégales comprises. Le modèle garde des
  durées par créneau (§6) : c'est la compilation qui refuse, pas le modèle qui
  se bride. `NoControllerForPlan` ne s'ajoute que lorsqu'aucune de ces causes
  n'explique le refus — `base-schedule` absent pour un plan qu'il jouerait,
  par exemple.
  **Sans Pure installé**, une ligne sous ces anomalies dit la limite du
  contrôleur livré avec CSP (5 créneaux de même durée, 30 minutes au plus) et
  qu'avec Pure le plan se jouerait tel quel.
- **Sans CSP, `CspMissing` est la seule anomalie rendue** : aucune autre n'a de
  sens sans lui.
- **« Pluie » au sens de RainFX inclut tout ce qui tombe** : crachin, neige,
  grésil, grêle, grains. Des nuages, même couverts, ne demandent rien.
- **`RainNotSupportedByCsp` n'est pas encore émis** : la version de CSP qui a
  apporté la pluie n'est pas établie, et un seuil deviné avertirait les mauvaises
  personnes.
- **`PlanShorterThanLaunch` ne concerne pas un plan à un créneau** : une météo
  constante ne « finit » pas. Ni un plan joué par `pureCtrl` : il ne reboucle
  pas, la météo reste sur son dernier créneau (§4.2). Son remède allonge le
  dernier créneau jusqu'à la fin du lancement — ce qui rend les durées
  inégales, que ni le découpage (§11) ni Pure ne jouent peut-être :
  l'interface doit le montrer avant de l'appliquer.
- **Un plan Pure n'est vérifié ni pour la pluie ni pour sa durée** : son contenu
  n'est pas lu (§4.1). Il n'émet rien quand Pure est installé.

---

## 11. Compilation vers un contrôleur

Le plan est l'entité durable ; le contrôleur est la cible d'exécution. La
résolution se fait **au lancement**, pas à l'enregistrement.

**Pour un plan généré, `generate_slots` (§5.4) s'exécute d'abord**, avec la
graine dérivée du lancement (§5.5) : la résolution et la compilation ne voient
jamais qu'un plan à créneaux concrets.

```rust
fn resolve_controller(plan: &WeatherPlan, ctx: &WeatherContext) -> Option<ControllerTarget>;
fn compile_weather_plan(plan: &WeatherPlan, target: &ControllerTarget) -> CompiledWeather;

struct CompiledWeather {
    /// What goes into the Quick Drive preset's `WeatherId` (§11.1).
    weather_id: PresetWeather,
    /// Slots actually sent, and the launch seed if the plan was generated.
    /// Archived with the session result (§12).
    resolved_slots: Vec<WeatherSlot>,
    resolved_seed: Option<u64>,
}

enum PresetWeather {
    /// A weather folder id (`sol_01_clear`): what Pit Box sends today.
    Folder(String),
    /// A CSP weather controller, encoded by `encode_controller_weather_id`.
    Controller {
        /// Folder name under extension/weather-controllers/: "pureCtrl", "base-schedule"…
        id: String,
        /// [ABOUT] NAME of its manifest: "Pure", "Schedule"…
        display_name: String,
        /// [SETTINGS] values that differ from the controller's defaults.
        settings: Vec<(String, String)>,
    },
}
```

Règles de résolution, dans l'ordre — la première qui s'applique gagne :

| Plan | Cible |
|---|---|
| `PlanOrigin::Pure`, `pureCtrl` installé | `pureCtrl`, `PLAN = <Kind>/<file_stem>`, `LAST_USED = 0` |
| 1 créneau | condition fixe `"*<id>"` : CM choisit `base` ou `pureCtrl static` selon son réglage global (§3.1) |
| N créneaux, découpés par le PGCD de leurs durées en au plus 5 créneaux de 1 à 30 min | `base-schedule` |
| sinon, `pureCtrl` installé et le plan de la session inscriptible | `pureCtrl`, `PLAN = Stamp/pitbox-session` (§4.2) |
| sinon | `None` → `NoControllerForPlan` |

**Le découpage par PGCD** : des durées inégales se découpent par leur plus grand
commun diviseur, la condition répétée — 20 min de Clear puis 10 de Rain se
jouent en Clear, Clear, Rain de 10 min chacun. La météo est la même ; seul son
encodage change, et l'historique garde les créneaux du plan, pas le découpage.
Des durées égales sont le cas où le PGCD vaut la durée.

**`base-schedule` passe avant `pureCtrl`** dès qu'il sait jouer les créneaux :
il est livré avec CSP et ne demande aucun fichier écrit dans le dossier du jeu.

**`pureCtrl` ne joue les créneaux de Pit Box que par le plan écrit pour eux**
(§4.2) : « inscriptible » veut dire que la table des presets de Pure se lit et
que le nom réservé est libre ou déjà celui de Pit Box. Sans Pure, un plan
qu'aucun découpage ne fait tenir dans `base-schedule` n'a pas de contrôleur.

Le générateur (§5.4) ne produit des créneaux libres que lorsque `pureCtrl` les
jouera ; sinon des créneaux de durée égale, au plus cinq. Un plan généré reste
toujours jouable.

**Le fragment envoyé porte tous les réglages du contrôleur, valeurs par défaut
comprises**, et non les seuls écarts que CM conserve quand c'est lui qui
l'écrit. Le résultat ne dépend ainsi d'aucune connaissance des défauts de chaque
contrôleur, et CM réécrit de toute façon le fichier à chaque lancement (§11.1).

L'onglet Live cible `base-live` directement : ce n'est pas un `WeatherPlan` et il
ne passe pas par `resolve_controller`.

### 11.1 Transmission — par le preset Quick Drive, pas par `race.ini`

**Pit Box n'écrit ni `race.ini` ni les réglages du contrôleur.** Il lance par un
preset Quick Drive (SESSION§2), CM écrit `race.ini` à partir de lui, et CM est
maître de ce fichier (règle d'or n°4). La météo voyage donc dans le champ
`WeatherId` du preset, comme elle le fait déjà pour un dossier météo.

**Encodage d'un contrôleur, relevé sur des presets réels enregistrés par CM** :

```
WeatherId = "*$" + <id> + "\t" + <display_name> + "\t" + <settings>
            "*$pureCtrl\tPure\t[SETTINGS]\nCM_WEATHER=19"
```

- `<id>` est le nom de dossier du contrôleur, `<display_name>` le `NAME` de son
  manifeste ;
- `<settings>` est un fragment INI, section `[SETTINGS]`, lignes séparées par
  `\n`, qui ne porte **que les valeurs qui diffèrent du défaut**.

```rust
/// Builds the `WeatherId` CM expects for a weather controller (METEO§11.1).
/// Pure: the format was read from presets saved by Content Manager.
fn encode_controller_weather_id(id: &str, display_name: &str, settings: &[(String, String)]) -> String;
```

**Ce que CM en fait au lancement** — trois lancements réels depuis CM, le
2026-11-22 (Spa, essais libres) :

| `WeatherId` du preset | `race.ini` écrit par CM | `wfx_controller/` |
|---|---|---|
| `*$base-schedule\tSchedule\t[SETTINGS]\nSLOT_2=7\nTIME_PER_SLOT=13` | `__CM_WEATHER_CONTROLLER=base-schedule`, `__CM_WEATHER_TYPE=15` | `base-schedule__settings.ini` = le fragment, à l'identique |
| `*$base-schedule\tSchedule\t` (tout par défaut) | `__CM_WEATHER_CONTROLLER=base-schedule`, `__CM_WEATHER_TYPE=15` | `base-schedule__settings.ini` **réécrit vide** (0 octet) |
| `*7` (météo fixe, Pure Static coché dans CM) | `__CM_WEATHER_CONTROLLER=pureCtrl static`, `__CM_WEATHER_TYPE=7`, `NAME=sol_35_rain` | rien |

Ce qui s'en déduit :

- **Pit Box n'écrit rien dans `cfg/extension/state/`.** CM écrit le fichier de
  réglages du contrôleur à partir du fragment, et le **réécrit vide** quand le
  fragment l'est : les écarts d'un lancement précédent ne survivent pas. Le piège
  du fichier « qui ne contient que les écarts » est donc tenu par CM, à
  condition que Pit Box envoie toujours le contrôleur retenu, même sans réglage.
- **Seul le fichier du contrôleur choisi est touché** : celui d'un autre
  contrôleur garde ses valeurs, sans effet puisqu'il ne tourne pas.
- Les numéros de créneau sont 0-based (`SLOT_2` est le troisième) et la condition
  y est un identifiant `ac.WeatherType` (7 = Rain), conformément au §7.
- `__CM_WEATHER_TYPE` vaut la condition du **premier** créneau ;
  `[WEATHER] NAME` reçoit un dossier sans rapport (`sol_52_snow`,
  `sol_54_light_sleet`) ; que le contrôleur l'ignore est probable, pas vérifié à
  l'écran.
- **Une météo fixe ne s'envoie pas comme un contrôleur** : `"*<ac.WeatherType>"`,
  et c'est le réglage global de CM qui choisit entre `base` et `pureCtrl static`
  (§3.1).

**`pureCtrl` avec un `PLAN` nommé**, preset enregistré par CM (2026-11-30) :
`*$pureCtrl\tPure\t[SETTINGS]\nLAST_USED=0\nPLAN=Stamp/pitbox-essai` — le même
encodage, les seuls écarts au défaut.

**Pas encore vu** : `base-live`, et un identifiant à espace passé en
contrôleur (`*$pureCtrl static\t…`).

---

## 12. Référence depuis une session ou un lancement

```rust
struct WeatherPlanRef {
    id: WeatherPlanId,
    /// Last known name, for display if the plan has disappeared.
    last_known_name: String,
    /// Ignored if the plan is `Fixed`. A championship launch must fix it.
    seed: WeatherSeed,
}
```

Le porteur de la référence est **le lancement** : une session libre en est un,
une manche de championnat en contient un ou plusieurs. Une manche ne porte donc
pas de `WeatherPlanRef` à elle. Un championnat peut proposer un plan par défaut
au niveau de la saison, mais c'est une valeur d'initialisation des lancements,
pas une référence supplémentaire dans le modèle.

**La graine suit le chemin inverse** : la manche en stocke une, et chaque
lancement dérive la sienne par `derive_launch_seed` (§5.5). C'est la seule valeur
du modèle qui descend de la manche vers le lancement plutôt que de monter, et
c'est voulu : elle doit être commune à tous les pilotes d'une manche et
différente d'un lancement à l'autre.

**Référence vivante dans la configuration, capture figée dans l'historique.**
« Référence, jamais copie » est la bonne règle pour la configuration : corriger un
plan doit profiter à tous les lancements qui le référencent. Mais appliquée à
l'historique, elle fait mentir les archives. Au lancement, le `CompiledWeather`
résolu — créneaux **et** graine dérivée — est donc archivé avec le résultat de
session. Une course est ainsi rejouable à l'identique, et l'on sait a posteriori
sous quelle météo elle s'est courue.

**Référence introuvable** : appliquer la météo simple par défaut, afficher
`last_known_name` suivi de `(missing)`, émettre un `Warning`. Jamais de blocage
ni de boîte de dialogue. Un plan Pure dont le fichier a disparu est introuvable
comme un autre ; un plan Pure encore présent alors que `pureCtrl` est
désinstallé relève de `PurePlanButPureMissing`, qui bloque.

### 12.1 Stockage, lancement, session enregistrée

- **Les plans de la bibliothèque vivent dans `weather_plans.json`** du dossier
  de configuration, écrit de façon synchrone (règle d'or n°6). Un fichier
  illisible n'est jamais écrasé : la liste paraît vide et l'enregistrement
  refuse, plutôt que d'effacer tous les plans en réécrivant par-dessus. Les
  plans Pure n'y sont pas copiés (§4.1).
- **Au lancement, le plan est compilé une seule fois**, avant toute écriture :
  le `WeatherId` qu'il donne remplace la météo simple de la session, si bien
  que le preset envoyé à CM et celui que garde le journal portent le même
  tirage. Une graine `Fresh` est tirée à ce moment-là. La frise vient de la
  session : essais et qualification d'un week-end en minutes, la course en
  tours estimée sur le meilleur tour de cette voiture sur ce layout, sinon de
  n'importe quelle voiture (§2.2).
- **Une anomalie `Blocking` refuse le lancement**, avec un message traduisible ;
  les autres le laissent partir.
- **Le journal garde ce qui a été envoyé** : le `WeatherId` et le
  `CompiledWeather` (créneaux, graine) sont écrits dans le réglage journalisé
  de la session (RESULTAT§2).
- **Une session enregistrée garde la référence, pas le tirage.** Le bloc
  `PitBox` du `.cmpreset` porte le plan ; la partie lue par CM porte la météo
  simple, que CM jouera s'il lance le fichier lui-même. Compiler à
  l'enregistrement figerait le tirage d'un plan généré, qui perdrait sa
  surprise.
- **L'historique dit la météo d'une session en mots**, jamais le `WeatherId`
  brut du preset : « Plan « nom » » et, sous l'en-tête de l'écran de la session,
  la bande des créneaux réellement envoyés — le tirage d'un plan généré ne se
  montre qu'ici, après la course (§5.6) —, « Pure · nom », « Météo réelle ·
  source », la condition, ou le nom du dossier. Une session lancée depuis CM est
  lue pareil, depuis le `WeatherId` qu'il a gardé : les créneaux de son Schedule
  viennent de ses réglages, complétés par les défauts de `base-schedule`. Un
  contrôleur inconnu est nommé, pas interprété.
- **« Relancer » depuis l'historique rejoue la même météo**, tirage compris :
  c'est la même session, recommencée (RESULTAT§2). Le plan n'est pas recompilé,
  donc une modification faite depuis n'y entre pas ; pour un nouveau tirage, on
  repart de l'écran de session.

---

## 13. Récapitulatif des décisions

| Sujet | Décision |
|---|---|
| Portée d'un plan | Un lancement du jeu (§1) — contrainte du moteur |
| Porteur de la référence | Le lancement ; une manche en contient un ou plusieurs (§1.1, §12) |
| Météo par session AC | Impossible ; se simule par le temps, bande à deux étages (§2) |
| Durée de course | Estimée depuis l'historique, sinon simulée sur la spline de l'IA et ramenée au rythme du joueur ; jamais inventée, toujours signalée (§2.2) |
| Contrôleurs | Liste fermée de sept, codés explicitement ; `base-schedule` seul joue un plan Pit Box (§3) |
| Contrôleur inconnu | Listé sans réglages, jamais interprété (§3.4) |
| Sans Pure ni Sol | Rien ne disparaît ; créneaux égaux (au besoin par découpage, §11) et rebouclage imposés dans tous les cas (§3) |
| Météo fixe | `"*<id>"` ; le contrôleur (`base`, `pureCtrl static`, `sol2static`) reste le choix de l'utilisateur dans CM (§3.1, §11) |
| Plans Pure | Ceux de l'utilisateur lus, jamais écrits ni recompilés ; un seul fichier écrit, `pitbox-session.json`, pour jouer les créneaux de Pit Box (§4.1, §4.2) |
| Multiplicateur de temps | Hors du plan : sur la session, ou sur la saison en championnat (§4) |
| Horloge d'un plan Pure | Le plan porte la sienne, et elle l'emporte sur celle de la session — vérifié en jeu (§4, §4.2) |
| Météo incertaine | Intention + variabilité ; tirage par Pit Box, pas par Pure (§5) |
| Garanties d'intention | `Dry` sans pluie, `Wet` avec pluie garantie — non négociables (§5.3) |
| Graine | Hors du plan ; `Fresh` en libre, `Fixed` en championnat ; une par manche, dérivée par lancement (§5.5) |
| Créneaux tirés | Jamais affichés avant le lancement (§5.6) |
| Météo « réaliste » | Hors v1 ; deux règles saisonnières seulement (§5.4) |
| Durées de créneaux | Inégales permises dans le modèle ; découpées par leur PGCD pour `base-schedule`, contraintes à la compilation (§6, §11) |
| Conditions | Enum fermé ; entier du `.champ` ignoré à l'import (§7) |
| Météo simple | Plan anonyme à un créneau, hors bibliothèque (§8) |
| Interface | Trois onglets : Simple, Plan, Réelle ; Réelle maintenant ou à une date passée (§9, §14) |
| Validation | Collecte impure / validation pure ; un appel par lancement (§10) |
| Cible d'exécution | Résolue au lancement, après tirage si généré (§11) |
| Transmission | Par le `WeatherId` du preset Quick Drive ; CM écrit `race.ini` et les réglages du contrôleur, et les remet à vide quand il n'y en a pas — relevé sur lancements réels (§11.1) |
| Référence | Vivante en configuration, figée en historique (§12) |

---

## 14. Météo d'une date passée

Donner une date passée et rejouer la météo qu'il a vraiment fait ce jour-là sur
ce circuit. C'est la même intention que l'onglet Réelle, à un autre moment :
Réelle propose **Maintenant** (`base-live`, §3.2) ou **À une date**. L'onglet
s'appelait « Live » : le mot promettait du direct, faux pour une date passée ;
ce qui réunit les deux, c'est une météo qui a vraiment eu lieu. Un championnat
s'en sert pour ses manches historiques (CHAMP§5.5) ; une session libre la
choisit dans Réelle.

**La source** est l'archive d'Open-Meteo : sans clé, heure par heure, depuis
1940. La position est celle du circuit (§6.5 de `SPEC.md`). Le dernier jour lisible est la
veille, en UTC : l'archive refuse un jour qui n'est pas fini. Une date hors de
l'archive, un circuit sans position ou un échec réseau ne produisent rien
d'inventé : la raison s'affiche, et la session part sur la météo simple.

**Ce n'est pas une entité de bibliothèque** : un plan anonyme, fait au
lancement à partir des heures lues, jamais nommé ni publié. La lecture est
gardée dans la session (`weather_archive`), relue quand le circuit change.

**La session est la date** (§8) : le jour se choisit dans le champ Date de la
session, de 1940 à la veille — passer en « À une date » le vide, la date du
jour laissée par « Maintenant » n'étant pas un jour passé. Ce champ est dans la
section Saison, une colonne plus loin : l'onglet le dit sous ses deux choix. Une fois le jour lu,
l'air et le vent sont ceux de l'heure de départ, et suivent quand on change
l'heure. L'heure et la date restent au choix — une tuile de saison choisit le
milieu de cette saison, dans l'année déjà choisie, ou l'année d'avant si ce
jour n'est pas encore passé ; l'air, la piste et le vent ne se règlent plus à
la main. Les trois interrupteurs de Maintenant (température, vent, pluie
réels) n'y sont pas : ils disent ce que `base-live` reprend du réel, alors
qu'ici tout vient de la journée lue.

**L'écran dit d'où vient la lecture et garde la surprise.** Sous la lecture
de l'heure de départ, la ville et le pays que nomme le circuit, comme pour
Maintenant. Le plan qui en sort se montre dans la même bande que l'onglet
Plan (§2.2), mais **replié par défaut** derrière « Voir le plan » : le pilote
découvre le ciel en roulant, sauf s'il veut savoir. Replié, la bannière ne
montre que le ciel du départ — celui qu'on verrait avant de s'élancer ;
déplié, tout le plan, créneau par créneau.

**Des heures aux créneaux.** Chaque heure prend la condition de son code
météo (le même tableau que Maintenant), une heure sans code celle de sa voisine.
Le plan dépend de qui le joue (§11) :

- **avec Pure** (`pureCtrl` installé et toutes les conditions portées par le
  plan de session, §4.2) : les heures consécutives de même condition fusionnent
  en un créneau — une journée réelle donne quelques créneaux de durées
  inégales, qui couvrent tout le lancement. Une heure dure `60 / multiplicateur`
  minutes réelles ; les bornes s'arrondissent à la minute ;
- **sans Pure** : le lancement est découpé en au plus cinq créneaux égaux de 30
  minutes au plus, chacun sous la météo de l'heure où tombe son milieu — ce que
  `base-schedule` joue. Une météo qui ne change pas tient en un créneau.
