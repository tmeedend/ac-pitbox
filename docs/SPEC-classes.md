# Classes de voitures et types de circuit

*Document de travail (2026-12-13), chantier « Correction du classement »
(`CHANTIERS.md`). Ce n'est pas encore une spec : une fois validé, son contenu
se fond dans `SPEC-taxonomies.md`, `SPEC-regles.md`, `SPEC-championnats.md` et
`SPEC-disciplines.md`, et ce document disparaît.*

## 1. Le problème

Le mode championnat propose voitures et circuits d'après la discipline
(`fits.json`, CHAMP§7.3, DISC§4.4). Il ne vaut que ce que vaut le classement
des mods. La bibliothèque de référence (432 voitures, 191 circuits, lue par le
connecteur le 2026-12-13) en montre quatre sortes de défauts :

- **Des sorties de règle qu'aucune famille ne prend.** La fusion produit
  `openwheeler` (22 mods) quand la famille Openwheel attend `open wheeler` ;
  `gt` (53), `f1` (18) et les catégories Kunos `vintage gt`,
  `vintage supercars` et `vintage touring` n'ont pas de famille non plus.
- **Des tags qui mêlent deux classes.** `#GTE-GT3` (Kunos, 32 voitures) met
  ensemble GT3 et GTE : la Corvette C7R, la 911 RSR 2017 et la 458 GT2 (des
  GTE) finissent en `#gt2`, la Huracán ST (une voiture de coupe) en
  `#gte-gt3`. Dans les données des règlements, la classe Hypercar de
  l'endurance actuelle accepte `lmgtp`, que porte une barquette fermée de 2003,
  et la classe GTE Pro accepte `gte-gt3`, donc toutes les GT3 Kunos.
- **Des preuves dans le nom, pas dans les tags.** MC12 GT1, F1 GTR et
  911 GT1-98 n'entrent dans aucune famille.
- **Des classes trop larges pour un plateau.** `#sportscars` va de 240 ch
  (Alfa 4C) à 914 ch (R34 V-Spec Performance). Côté circuits, `#circuit` vient
  du tag d'auteur `circuit` : Akina (touge), Arrabassada (freeroam) et Borgloh
  (course de côte) le portent, et rien ne distingue Spa d'un circuit de club.

Et une limite de méthode : **la bibliothèque de référence n'est qu'un
échantillon.** Un classement calibré sur elle se trompe sur tout ce qu'elle
n'a pas.

## 2. Le principe : classer contre le monde réel

Le nombre de mods est sans fin, celui des classes réelles est fini, et les
disciplines (`SPEC-disciplines.md`) les ont déjà recherchées. D'où :

1. **Un catalogue fermé de classes** (§5), livré, seule source du vocabulaire
   de classe pour la taxonomie, les règles, les règlements et `fits.json`.
2. **Les mods ne fournissent que des preuves** (tags, nom, année, type, specs
   du `ui_car.json`), que les règles mènent à une classe du catalogue (§6).
3. **Des contrôles qui ne demandent aucun mod** (§9) gardent le catalogue
   cohérent ; **un corpus de cas connus**, tiré des relevés, garde les règles
   justes. C'est le seul endroit où entrent des mods réels, et il grandit avec
   chaque relevé.
4. **Pas de preuve, pas de fait.** Sans preuve suffisante, la classe est
   déduite et marquée « à confirmer », jamais montrée comme sûre ; l'assistant
   propose, le joueur tranche, et sa décision remonte par le relevé jusqu'au
   catalogue (`rules-tool promote`).

## 3. Le vocabulaire

Deux mots servent aujourd'hui deux fois : **classe** (le race/street d'AC, et
la classe de voiture d'un plateau multiclasse, CHAMP§7.3) et **catégorie** (le
tag `#` d'une voiture, et la catégorie de pilote, de Platine à Bronze). Chacun
garde un seul sens :

| Concept | Avant | Docs (fr) | Écran (en) |
| --- | --- | --- | --- |
| Les voitures qui courent ensemble (GT3, LMP2, Groupe A…) | catégorie (tag `#`) | **classe** | **Class** |
| Le regroupement pour naviguer (GT, Prototype…), parent des classes | famille | **famille** | **Family** |
| Voiture de route ou de course (champ `class` du `ui_car.json`) | classe | **type** | **Type** : Road car / Race car |
| Platine, Or, Argent, Bronze | catégorie de pilote | **catégorie de pilote** | **Driver category** |
| Circuit, rue, ovale, touge… | catégorie de circuit | **type de circuit** | **Track type** |
| Le cadre des règlements | discipline | **discipline** | **Discipline** |

- **La classe d'une voiture est celle d'un plateau multiclasse** : une seule
  notion. Une classe de règlement ne déclare plus ses tags et ses familles,
  elle **désigne des classes du catalogue**, avec au besoin une restriction
  (§7).
- **Une voiture a au plus une classe** ; elle garde plusieurs familles
  (TAXO§7.3 : une 250 GTO est Classic et Sportscars).
- **Les libellés changent, les noms stockés non.** Les colonnes, les clés de
  fichier et les clés des filtres (`category`, `carClass`) gardent leur nom :
  aucune donnée d'utilisateur n'est renommée. Une voiture se lit par sa classe
  (`class_id`) partout : filtre, colonne, index, fiche, panneau de groupe,
  champ de tags, adversaires (« même classe »), connecteur.
- **Le choix forcé d'une voiture s'écrit en classe**, dans une colonne neuve de
  `category_user` (`class_forced`, vide par défaut). L'ancien choix (`forced`)
  est **copié une fois** dans `class_forced` par les alias du catalogue, à
  l'ouverture de la base (`migrate()`), et n'est plus lu ni écrit ; la colonne
  reste dans la table (aucun `DROP`). Une base fusionnée (import d'un
  `.pitbox` d'avant) est convertie de la même façon, au démarrage suivant ou
  à l'ouverture de l'export. « Revenir au calcul » efface le choix ; choisir
  la classe que le calcul donne n'enregistre rien.
- **Une voiture n'a plus de catégorie** : `category` et `category_auto` ne
  sont plus calculées, écrites ni lues pour une voiture (la lecture de la
  base les rend vides, quoi qu'une version plus ancienne y ait laissé), ni
  dans l'export `.pitbox`, ni dans le connecteur (un relevé liste la classe).
  Les colonnes de circuit (`categories`, `categories_auto`) sont inchangées.
  Un tirage « même catégorie » d'un championnat enregistré garde son nom
  (`same_category`) et se lit « même classe ».
- **Un filtre épinglé, une grille ou une session enregistrée qui retient un tag
  de catégorie** (`#gt3`) le relit comme la classe que les alias du catalogue
  lui donnent ; un tag qui ne mène à aucune classe devient un filtre de tag.
  Rien n'est réécrit sur le disque : le prochain enregistrement écrit la
  classe. Le tag d'un ancien choix du joueur sans classe du catalogue
  (`#hot_rods`) n'est pas retrouvé comme classe du joueur.

## 4. Les noms protégés

Même politique que les règlements (DISC§2, « Les noms sont neutres ») :

- **Ce que Pit Box affiche est neutre** : aucun nom de série, de championnat,
  d'organisateur ni de constructeur dans un libellé livré de classe, de
  famille ou de type de circuit.
- **Les noms réels restent comme preuves.** Un alias qui reconnaît `nascar`,
  `f1` ou `dtm` dans les tags d'un auteur sert à lire une donnée, il ne
  s'affiche jamais comme nom de classe.
- **Les tags bruts du mod s'affichent tels quels** : c'est la donnée de
  l'auteur (puces bleues).
- **Les désignations techniques d'homologation restent** (GT3, GT4, Groupe A,
  Groupe C, LMP2…) : des noms de classe employés par toutes les séries qui
  les courent, et par les auteurs de mods. *À faire confirmer par quelqu'un
  dont c'est le métier.*
- **Les libellés livrés aujourd'hui qui changent** : `#formula 1`,
  `#formula 2`, `#formula 3`, `#formula ford`, `#dtm`, `#btcc`, `#tcr`,
  `#wtcr`, `#trans am`, `#imsa gto`, `#gt500`, `#can-am`. Leurs libellés
  neutres sont au §5 ; les chaînes restent dans les alias.
- **Un test l'empêche de revenir** (§9) : une liste de noms protégés
  qu'aucun libellé livré ne doit contenir.

Les marques ne sont pas concernées : nommer le constructeur d'une voiture
l'identifie, et Pit Box ne livre aucun logo (TAXO§3).

## 5. Le catalogue des classes

Chaque classe a un **id** stable (jamais renommé, comme une règle livrée), un
**libellé** neutre (i18n), **une famille**, une **période** (les années où
elle existe dans le monde réel) et ses **preuves** (§6). La période ne filtre
pas une voiture — une GT3 de 2010 reste une GT3 — : elle départage un nom qui
a changé de sens et sert à proposer les voitures d'une saison.

Les périodes sont sourcées comme les faits des règlements : dans le fichier
de données (`src-tauri/rules/class-catalog.json`), avec ses sources.

### 5.1 Monoplaces (Openwheel)

| id | Libellé | Période | Preuves | Discipline |
| --- | --- | --- | --- | --- |
| `grand_prix` | Grand Prix | 1950→ | `f1`, `formula 1`, `gp` (sauf « Formula RSS Supreme » dans le nom), `grand prix` ; « Formula Alpha » dans le nom (VRC) | Grand Prix |
| `formula_tier2` | Formula tier 2 | 1967→ | `formula 2`, `f2`, `f3000`, `gp2` ; « Formula RSS 2 » dans le nom | Formules de promotion |
| `formula_tier3` | Formula tier 3 | 1950→ | `formula 3`, `f3` ; « Formula RSS 3 » dans le nom | Formules de promotion |
| `formula_regional` | Regional formula | 2018→ | `formula regional` | Formules de promotion |
| `formula_tier4` | Formula tier 4 | 2014→ | `formula 4`, `f4` ; la Formula Abarth de Kunos ; « Formula RSS 4 » dans le nom | Formules de promotion |
| `formula_entry` | Entry-level formula | 1967→ | `formula ford`, `skipbarber`, `f2000` | — |
| `american_openwheel` | American open-wheel | 1979→ | `indycar`, `champcar`, `cart`, `indy` ; « Formula Americas » dans le nom (RSS) | Monoplaces américaines |

Les auteurs numérotent eux-mêmes les échelons sans nom de série (« Formula
RSS 2/3/4 ») : c'est le modèle des libellés. L'infobulle d'une classe dit à
quoi elle correspond dans la réalité, comme la fiche d'un règlement.

### 5.2 GT

| id | Libellé | Période | Preuves | Discipline |
| --- | --- | --- | --- | --- |
| `gt_historic` | Historic GT (Group 3/4) | 1966–1981 | `group 3`, `group 4` ; la 911 Carrera RSR 3.0 et la Shelby Cobra 427 S/C de Kunos | Sport-prototypes historiques |
| `gt1` | GT1 | 1994–2012 | `gt1`, `lmgt1` ; « GT1 » dans le nom d'une voiture de course | — |
| `gt2` | GT2 | 1994–2010 | `n-gt`, `ngt` ; `gt2` avant 2011 | — |
| `gte` | GTE | 2011–2023 | `lm-gte`, `gte` ; `gt2` de 2011 à 2018, et jusqu'en 2023 sous 600 ch | Prototypes d'endurance |
| `gt2_modern` | GT2 (2019→) | 2019→ | `gt2` dès 2019 à 600 ch ou plus, toujours dès 2024 | — |
| `gt3` | GT3 | 2006→ | `gt3` ; `#GTE-GT3` sans preuve de GTE ; « GT3 » dans le nom d'une voiture de course | GT, Prototypes d'endurance |
| `gt4` | GT4 | 2007→ | `gt4` ; « GT4 » dans le nom d'une voiture de course | GT |
| `gt_japan_500` | Japanese GT (top class) | 1994→ | `gt500`, `sgt500`, `jgtc` | — |
| `gt_japan_300` | Japanese GT (second class) | 1994→ | `gt300` | — |
| `gto_north_america` | North American GT (1971–1994) | 1971–1994 | `imsa gto` | — |

Les tags `gt1` à `gt4` ne prouvent leur classe que sur une voiture de course,
comme les mots du nom : une voiture de route taguée `GT1` (une S2000 « GT1
Amuse ») n'est pas une GT1.

### 5.3 Prototypes

| id | Libellé | Période | Preuves | Discipline |
| --- | --- | --- | --- | --- |
| `sports_car_historic` | Historic sports car | 1953–1961 | la 718 RS 60 de Kunos ; « DBR1 » dans le nom (un mod n'a pas d'id stable) | Sport-prototypes historiques |
| `sports_prototype_historic` | Historic sports-prototype | 1966–1981 | `group 6` ; les GT40, 330 P4, 908 LH et 917 K de Kunos | Sport-prototypes historiques |
| `group7_north_america` | Group 7 (North America) | 1966–1974 | `can-am`, `group 7` ; la 917/30 de Kunos | Sport-prototypes historiques |
| `group_c` | Group C | 1982–1993 | `group c`, `proto c`, `prototypes group c`, `c1`, `c2` | Prototypes d'endurance |
| `gtp_historic` | GTP (1981–1993) | 1981–1993 | `imsa gtp` ; `gtp` avant 2000 | — |
| `lmp900` | LMP900 | 1999–2003 | `lmp900`, `lmp675` | — |
| `lmgtp` | LMGTP | 1999–2003 | `lmgtp` | — |
| `lmp1` | LMP1 | 2004–2020 | `lmp1` jusqu'en 2020 | Prototypes d'endurance |
| `lmp2` | LMP2 | 2004→ | `lmp2` | Prototypes d'endurance |
| `lmp3` | LMP3 | 2015→ | `lmp3` | Prototypes d'endurance |
| `dpi` | DPi | 2017–2022 | `dpi` | — |
| `hypercar` | Hypercar | 2021→ | `lmh`, `lmdh`, `hypercar` (voiture de course) ; `gtp` dès 2023 | Prototypes d'endurance |

C1 et C2 ne sont pas des classes du catalogue : ce sont des classes de
règlement qui désignent toutes deux `group_c` (§7).

### 5.4 Tourisme (Touring)

| id | Libellé | Période | Preuves | Discipline |
| --- | --- | --- | --- | --- |
| `touring_group2` | Group 2 touring | 1959–1981 | `group 2` ; l'Alfa Romeo GTA et l'Escort RS1600 de Kunos | — |
| `touring_group5` | Group 5 silhouette | 1976–1982 | `group 5`, `group5`, `drm` ; la 935/78 de Kunos | Sport-prototypes historiques |
| `touring_group_a` | Group A touring | 1982–1993 | `group a`, `gra` (sans preuve de rallye) ; `touring` sur une voiture de course de 1982 à 1992, sans preuve de rallye ni de Super Touring ; « Group A » ou « Gr.A » dans le nom d'une voiture de course | Tourisme |
| `touring_class1` | Class 1 touring | 1993–1996 | `class 1` ; `dtm`, `itc` jusqu'en 1996 ; l'Alfa Romeo 155 V6 TI de Kunos, que ses tags `90s touring` diraient Super Touring | Tourisme |
| `super_touring` | Super Touring | 1993–2000 | `super touring`, `stw` ; `90s touring` dès 1993 ; `btcc` de 1991 à 2000 ; `touring` sur une voiture de course de 1993 à 2000, sans preuve de DTM moderne | Tourisme |
| `touring_silhouette_modern` | Modern silhouette touring | 2000–2020 | `dtm`, `itc` dès 2000 | — |
| `touring_modern` | Modern touring (2.0 turbo) | 2015→ | `tcr`, `wtcr` | — |

`group a` mène aussi au rallye (§5.6) : c'est la même homologation. Un tag de
rallye sur la voiture départage.

### 5.5 Muscle, stock-car, coupe, karting

| id | Libellé | Famille | Période | Preuves | Discipline |
| --- | --- | --- | --- | --- | --- |
| `pony_car_historic` | Pony car (1966–1972) | Muscle | 1966–1972 | `trans am` jusqu'en 1972 | — |
| `muscle_spec_modern` | Spec muscle car | Muscle | 2011→ | `ta2` ; `trans am` dès 2011 | Tourisme (TA2) |
| `stock_car` | Stock car | Stockcar | 1949→ | `nascar`, `stock car`, `stockcar`, `arca` | Stock-car |
| `stock_car_short_oval` | Short-oval stock car | Stockcar | — | « Legends Car » dans le nom (la voiture de l'ovale court, DISC§16.1) | Stock-car |
| `one_make_cup` | One-make cup | Cup | — | `cup`, `porsche cup`, `458challenge` (voiture de course), `tt cup`, `global cup`, `super trofeo` ; `caterham motorsport`, `srf`, `specracerford` et « Caterham » dans le nom (voiture de course) ; l'Abarth 500 Assetto Corse de Kunos | Coupe de marque |
| `kart_shifter` | Shifter kart | Kart | — | `kz`, `shifter` (famille kart) | Karting |
| `kart_direct` | Direct-drive kart | Kart | — | `ok`, `kf` (famille kart) | Karting |
| `kart_spec` | Spec kart | Kart | — | à définir | Karting |
| `track_day` | Track-day cars | Sportscars | — | la 3-Eleven de Kunos (voiture de course admise) | — |

Les générations de stock-car sont des règlements, pas des classes. La 2-Eleven de
route de Kunos (`lotus_2_eleven`) reste une supercar : seule la 3-Eleven est
rangée en track day. La coupe de marque ajoute « même modèle » dans son règlement (§7).

### 5.6 Rallye et drift

Hors du cadre des championnats (`SPEC-disciplines.md`, en tête) : ces classes
servent au filtre, aucune discipline ne les court.

| id | Libellé | Famille | Période | Preuves |
| --- | --- | --- | --- | --- |
| `rally_group_b` | Group B rally | Rally | 1982–1986 | la quattro S1 E2 de rallye de Kunos |
| `rally_group_a` | Group A rally | Rally | 1982–1996 | la Celica ST185 de Kunos |

Le tag `group b` ne prouve rien (il range la famille Rally, sans plus). Les
autres classes s'écrivent quand le chantier rallye s'ouvre : Group 4 rally,
World Rally Car (1997–2021), Rally1, Rally2, kit car, rallycross. Le drift est
une classe de route (§5.7).

### 5.7 Voitures de route

Les catégories de contenu de Kunos, que la plupart des mods recopient. Ce ne
sont pas des noms protégés. **Une voiture de course n'entre dans aucune**
(une 911 Carrera RSR étiquetée `Vintage Touring` va où ses preuves la mènent,
ou nulle part), sauf dans les hypercars de piste, qui sont des voitures de
course ; une voiture dont le fichier ne dit pas le type y entre.

| id | Libellé | Famille | Preuves |
| --- | --- | --- | --- |
| `road_small_sports` | Small sports | Sportscars | `small sports` |
| `road_sports` | Sports cars | Sportscars | `sportscars`, `sportscar` |
| `road_super` | Supercars | Supercar | `supercars`, `supercar` |
| `road_hyper` | Road hypercars | Supercar | `hypercars`, `hypercar` |
| `road_hyper_track` | Track hypercars | Supercar | `hypercars r` |
| `road_hot_hatch` | Hot hatch | Hatchback | `hot hatch`, `hothatch`, `hot hatchback` |
| `road_tuned` | Tuned | Tuner | `tuned`, `street-spec`, `wangan` |
| `road_vintage_gt` | Vintage GT | Classic | `vintage gt` |
| `road_vintage_super` | Vintage supercars | Classic | `vintage supercars` |
| `road_vintage_touring` | Vintage touring | Classic | `vintage touring` |
| `traffic` | Traffic | Traffic | `traffic`, `traffic-jp` |
| `road_offroad` | SUV and off-road | Offroad | `suv`, `offroad`, `pickup` |
| `drift` | Drift | Drift | `drift` |
| `everyday` | Everyday cars | Everyday | `van`, `utility` ; la déduction (point 4 du §6) y range les voitures de route peu puissantes |
| `misc` | Misc | Misc | les tags de la famille Misc |

`road_hyper` et `hypercar` (§5.3) ont le même mot pour deux choses : les ids
et les libellés les séparent. Une classe de route ne suffit pas à un plateau
équitable : le §8 complète.

### 5.8 Voitures laissées sans classe

- **L'Audi TT RS VLN de Kunos** : une traction turbo de la course d'endurance
  du Nürburgring, rangée là par sa cylindrée. Ni GT, ni tourisme d'une classe
  du catalogue, ni coupe de marque : ses tags (`gt`, `race`) ne disent rien de
  plus.
- **Les deux MR-S de DDM** (C-One et Haru Spec) : des préparations de touge que
  leur fichier dit voitures de course. Leur seul indice, `class a`, est
  l'échelle de l'auteur, pas une classe réelle.

## 6. Ce qui donne sa classe à une voiture

Le premier qui répond gagne :

1. **La décision du joueur** (REGLES§3, niveau 4), qui survit à tout recalcul.
   La catégorie qu'il a forcée se lit à travers les preuves du catalogue
   (`#formula 1` → `grand_prix`), gardes ignorées, la classe calculée gardée
   si elle accepte ce tag (`#gt2` forcé sur une GTE reste GTE) ; une catégorie
   qu'aucune classe ne reconnaît est une classe du joueur, du même nom.
2. **Un tag reconnu**, avec la garde d'année de sa classe quand elle en a une ;
   avant lui, **l'id d'une voiture Kunos**, le même chez tous les joueurs,
   quand ses tags ne prouvent rien (la GT40, la 917 K).
3. **Un mot du nom**, entier, avec la garde de type : « GT3 » dans le nom
   d'une voiture de route (911 GT3 RS) ne fait pas une GT3.
4. **Une déduction « à confirmer »**, pour une **voiture de route** seulement :
   sa puissance par tonne (et sa puissance) et son année donnent une classe de
   route probable, ou rien. Voir « La déduction » ci-dessous.
5. **Sinon aucune classe** : la voiture va dans l'entrée calculée de son type
   (TAXO§6.1).

- **La déduction.** Une voiture de route (type `street`, tag `race`
  ou non) qu'aucune preuve ne range, dont la puissance et le poids sont
  connus, reçoit la classe de la première marche qu'elle atteint, en chevaux par tonne
  (le catalogue, `deduction`) :

  | Marche | Puissance par tonne | Puissance |
  | --- | --- | --- |
  | Hypercars de route | 450 ch/t et plus | 700 ch et plus |
  | Supercars | 330 et plus | — |
  | Sportives | 170 et plus | — |
  | Petites sportives | 120 et plus | — |
  | Voitures courantes | moins de 120 | — |

  Une voiture d'**avant 1970** passe sur l'échelle des classes d'époque : 250
  ch/t et plus, supercars d'époque ; 150 ch/t et plus, GT d'époque ; sinon,
  tourisme d'époque. Les seuils ont été mesurés le
  2026-12-15 sur les 141 voitures de route de l'installation de référence que
  des preuves rangeaient déjà en petites sportives, sportives, supercars ou
  hypercars : ils redonnent la classe de 102 d'entre elles (72 %), le meilleur
  réglage trouvé ; le reste est le désaccord de contenus rangés à la main par
  leurs auteurs. Les classes d'époque n'ont pu être mesurées (aucune voiture
  de cette époque n'est rangée là) : leurs seuils sont posés, pas mesurés.

  **Une puissance au-dessus de son époque est une voiture préparée.** Une
  voiture que l'échelle ferait supercar (jamais hypercar), mais dont la
  puissance par tonne dépasse ce que permettait son année, est rangée en
  voiture préparée (`road_tuned`) : 340 ch/t de 1990 à 1999, 400 de 2000 à
  2009, 420 dès 2010 (le catalogue, `deduction.tuned`) ; rien avant 1990, rien
  sans année. Les plafonds sont posés entre les voitures d'usine et les voitures
  préparées de l'installation de référence : une Civic Turbo de 1998 à 345
  ch/t, une S2000 Amuse de 2004 à 454 et une 996 GT3 préparée de 2001 à 433 sont
  préparées, une Challenger Hellcat de 2020 à 358 et une Demon à 396 sont
  d'usine. Six des sept voitures préparées de la bibliothèque, depuis 1990, sont
  au-dessus de leur plafond (la septième, une GTO de 1991 de 1 650 kg, est à 299).
  **Limite connue** : une voiture d'exception des années 1990 (F40, F50, McLaren
  F1) dépasse aussi le plafond et passe pour préparée tant que le joueur ne l'a
  pas confirmée ; il n'y en a aucune dans la bibliothèque de référence.
  Une classe déduite est **« à confirmer »** partout où la classe s'affiche
  (pastille, fiche, colonne). **Tant qu'elle n'est pas confirmée, c'est une
  hypothèse et elle ne sert à rien** : elle n'ajoute pas sa famille, elle
  n'entre ni dans les adversaires « même classe » ni dans un championnat (le sélecteur d'adversaires du lancement la signale « à confirmer » après son nom, et sa pastille de classe ne la compte pas), et la
  voiture n'est pas comptée sous la classe où on l'a devinée : le filtre Classe
  et l'onglet Classes ont une entrée à part, « À confirmer ». Le joueur la
  confirme d'un geste, qui la range comme un choix forcé : elle est alors une
  classe ordinaire, avec sa famille, et revenir au calcul la redonne « à
  confirmer ». Le panneau de sélection multiple confirme d'un geste les classes à
  confirmer des voitures choisies et ne touche à aucune autre.
- **Deux classes prouvées au même niveau** : la première dans l'ordre du
  catalogue l'emporte. La coupe de marque vient en tête (une Huracán Super
  Trofeo étiquetée `#GTE-GT3` est d'abord une voiture de coupe), les formules de promotion passent avant le Grand Prix (leurs
  auteurs les taguent aussi `gp`), les classes de route en dernier.
- **L'id d'une classe la prouve** quand une voiture le porte en tag (`lmgtp`),
  sauf si la classe le liste elle-même avec ses gardes.
- **Le tag `race` ouvre une classe de course, il ne ferme jamais une classe de
  route** : une voiture que son `ui_car.json` dit street mais que ses tags
  disent race, et pas street (Evora GTC), est une voiture de course pour les
  preuves de course (GT4) ; elle reste une voiture de route pour les classes de
  route et pour la déduction (la Corvette C4 ZR-1, l'Impreza 22B). Le type
  affiché est celui du fichier.
- **Une garde sur une donnée inconnue** (année, type, puissance) ne prouve
  rien. Une telle voiture n'est pas non plus déduite : la déduction
  (point 4) veut un type de route, une puissance et un poids connus.
- **La classe s'ajoute à la catégorie, elle ne la remplace pas**, jusqu'au
  nettoyage (§12, étape 8) : les écrans ne lisent plus que la classe, la
  catégorie calculée et celle que le joueur a forcée avant les classes restent
  stockées à côté.
- **La famille d'une classe s'ajoute aux familles que donnent les tags**, sauf
  Classic, qui se lit sur l'année seule (TAXO§7.3) : une classe de route
  ancienne ne rend pas une voiture Classic.
- **Un tag qui mène à deux classes selon l'année**, sur une voiture sans année
  connue, ne donne qu'une classe « à confirmer », jamais un choix arbitraire.
  De même pour `gt2` de 2019 à 2023 sans puissance connue.
- **Le joueur peut créer une classe**, comme une catégorie aujourd'hui ; elle
  remonte par le relevé comme ses autres décisions.
- **Les traits ne sont pas des classes** : `endurance`, `lightweight`,
  `trackday`, `hybrid`… restent des tags, déclarés comme traits dans le
  catalogue.
- Les champs techniques (transmission, aspiration, moteur, boîte) ne changent
  pas.

### 6.1 Ce que l'écran en dit

- **Une preuve de plus : le champ `class` du fichier**, quand il ne vaut ni `race` ni `street` (`f1`, `formula 3`, `tcr`, `wtcr`, `gt500`, `lmp3`). Elle se lit au niveau des tags, dans l'ordre du catalogue.
- **Un mot du nom peut rivaliser avec les tags** (`as_tag`) : « Huracan ST » est une coupe de marque même taguée GT3 ; les GT de RSS, la F1 GTR sont des GT1 par leur nom, voiture de course ; les Formula RSS 2, 3 et 4 sont des formules de promotion même taguées `gp` (par mots entiers : la « Formula RSS 2000 V10 » reste un Grand Prix).
- **Un mot du nom peut refuser un tag** (`unless_name`) : `gp` ne prouve rien sur une « Formula RSS Supreme », que rien d'autre ne classe : elle reste sans classe.
- **L'onglet Classes de Classement**, en lecture seule comme le catalogue : une ligne par classe, rangée par famille, avec son libellé, sa période et son nombre de voitures ; dépliée, ses preuves en clair (voitures Kunos, tags avec leurs gardes, champ `class`, mots du nom) et ce qu'elle est dans la réalité ; un lien mène à ses voitures (le filtre Classe posé). En tête, le nombre de voitures sans classe, avec un lien vers elles (l'entrée « Non classée » du filtre Classe), puis l'entrée « À confirmer » : les voitures à classe déduite, comptées ici et non sous leur classe. Le joueur n'y modifie rien : ses deux leviers sont le choix forcé d'une voiture et une règle qui ajoute le bon tag.
- **« Pourquoi cette classe ? »** : sous la classe de la fiche, une ligne dit la preuve qui a décidé : « Choisie à la main » ; « Une voiture Kunos » ; « Tag gt2 (voiture de course, dès 2011) », avec la garde qui a joué ; « La classe de son fichier : f1 » ; « « GT1 » dans son nom (voiture de course) » ; « À confirmer : déduite de sa puissance et de son poids » ; « Aucune preuve ». Un lien « Voir la règle » ouvre l'onglet Classes sur la classe, dépliée, avec ses preuves. Le connecteur (`explain_classification`) dit la même chose.

## 7. Les championnats désignent des classes

- **Une classe de règlement désigne une ou plusieurs classes du catalogue**,
  avec au besoin une restriction : années, cylindrée (GT +2.0, 2.0 et 1.3 des
  Sport-prototypes historiques), même modèle (coupe de marque). GTD Pro et
  GTD désignent toutes deux `gt3` ; LMP2 et LMP2 Pro/Am, `lmp2` ; C1 et C2,
  `group_c`.
- **`fits.json` passe des tags et familles aux classes** : une voiture va avec
  une discipline si sa classe y est. Une classe de règlement désigne les
  classes du catalogue par leur id ; ses `tags` n'y servent plus qu'à
  préciser (C2 parmi les voitures du Groupe C) et une classe faite par le
  joueur, ou d'une saison enregistrée avant le catalogue, garde ses tags et
  ses familles. Une classe de règlement peut borner les années de la voiture.
  **Pas encore** : la cylindrée (aucune donnée de mod ne la porte) et « même
  modèle » (aucun règlement livré n'en a besoin) ; les classes par cylindrée
  des Sport-prototypes historiques restent sans désignation.
- **Corrigés** : la classe Hypercar de l'endurance et le GTP d'IMSA ne
  prennent plus la barquette `lmgtp` de 2003, GTE Pro ne prend plus les GT3
  rangées sous `#GTE-GT3`.
- **La saison filtre par année** : `grand_prix` et une année de voiture proche
  de la saison, sur le modèle des années suggérées du tourisme.

## 8. Le niveau de performance

Pour les classes larges, une seconde mesure : le **rapport poids/puissance**
(kg/ch), lu dans les specs du mod (`ui_car.json`, fiche technique). C'est
l'échelle des grades de circuit et de licence de la FIA (1, 2, 3 kg/ch). Une
donnée du mod, pas une invention : absente ou aberrante, rien n'est déduit.

La composition d'un plateau (adversaires, grille proposée) préfère, dans une
même classe, des voitures à ± 15 % du kg/ch de la voiture du joueur. **Pas
d'échelle affichée ni de réglage** : la mesure sert à choisir, pas à montrer.
Les 15 % sont un point de départ, ajusté sur la bibliothèque de référence.

## 9. Garder le catalogue juste sans avoir tous les mods

### 9.1 Les contrôles sans bibliothèque

Des tests du catalogue, qui ne lisent aucun mod :

- toute sortie de règle est une classe, un trait, un tag de famille ou un
  champ technique déclarés ;
- toute classe a un id unique, une famille et un libellé dans les locales de
  référence ;
- toute classe désignée par un règlement ou par `fits.json` existe ;
- deux classes ne partagent une preuve que si une garde d'année ou de type les
  départage ;
- aucun libellé livré ne contient un nom de la liste des noms protégés (§4).

### 9.2 Le corpus de cas connus

- Un fichier de cas (métadonnées brutes d'une voiture ou d'un circuit → classe
  ou type attendu), joué comme tests du catalogue. Un cas par piège : la
  GT3 RS de route, la 458 GT2 de 2011, la LMGTP de 2003, la Huracán ST…
- Il se remplit depuis les relevés anonymes (`SPEC.md`, écran Maintenance),
  qui ne gardent que ce que disent les fichiers des mods : d'abord la
  bibliothèque de référence, puis celles des contributeurs. Les mods que
  personne n'a relevés ne sont couverts que par le catalogue (§2) : aucun cas
  n'est écrit de mémoire pour un mod qu'on n'a pas lu.
- Un relevé dit aussi ce qui reste : voitures sans classe, tags sans
  destination. Ce chiffre se suit d'une version à l'autre.

### 9.3 L'assistant

Le connecteur (lot 5 du MCP) propose une classe pour les voitures « à
confirmer » ou sans classe, toujours comme proposition ; le joueur accepte ou
non.

## 10. Les circuits

### 10.1 Les types de circuit

- La liste ne change pas (circuit, street, oval, karting, rallycross,
  hillclimb, rally, touge, drift, drag, a2b, freeroam, test) ; son libellé
  devient « Track type ».
- **Les tags « freeroam », « free roam » et « free to roam » donnent le type
  `freeroam`** : une ville où rouler librement (RealMonaco) n'est pas un
  circuit de championnat.
- **`circuit` ne vient plus du seul tag d'auteur.** Un circuit qui porte un
  type d'exclusion (touge, freeroam, hillclimb, rally, a2b) ne reçoit
  `circuit` que si **le nom d'un layout** dit un circuit (« circuit »,
  « raceway », « speedway », « autodrome », « grand prix ») sans dire
  l'inverse (touge, freeroam, hillclimb, rally, stage, traffic, pursuit,
  tourist, downhill) : « Ebisu Circuit (Touge course) » n'en est pas un.
  Mesuré sur la bibliothèque de référence (149 circuits, 392 layouts) : 28
  circuits portent à la fois `circuit` et un type d'exclusion (cols,
  spéciales, routes en liberté) et **aucun** n'est prouvé par un nom. **Les
  places au stand ne prouvent rien** : ces 28 en déclarent de 16 à 107 (une
  carte en liberté 75, une autoroute 107), les vrais circuits de 18 à 60 ;
  aucun seuil ne les sépare. Le type d'exclusion reste, et devient la
  catégorie principale du circuit.

### 10.2 Le niveau d'un circuit

Inspiré des grades de la FIA, pas copié : le grade réel est un critère de
sécurité, sans objet dans le jeu, et un fait daté qui expire ; un circuit
fictif n'en a pas.

- Pit Box déduit un **niveau** de ce que dit le mod : la longueur de son plus
  grand layout (le plus long) et le nombre de places au stand. Trois niveaux,
  International, National et Club, aux seuils mesurés sur la bibliothèque de
  référence :

  | Niveau | Longueur du plus grand layout | Places au stand |
  | --- | --- | --- |
  | **International** | 4 km et plus | 16 et plus |
  | **National** | entre les deux | |
  | **Club** | moins de 2,5 km | **ou** moins de 12 |

  Sur les 112 circuits gradués de la bibliothèque de référence : 83
  International, 19 National, 10 Club. Les places sont **le maximum que
  déclare un layout** du mod : le stand appartient au circuit, et un layout
  court du même mod en déclare souvent moins (Heartland : 8 sur l'autocross,
  30 sur le grand prix).
- **Pas de niveau** pour une spéciale, une route ou une ligne droite (touge,
  freeroam, hillclimb, rally, a2b, drag) ni quand aucun layout ne donne de
  longueur. Un auteur qui écrit la même longueur pour tout (`1000`) fait un
  Club : la donnée du mod fait foi, Pit Box ne la corrige pas.
- **Pas de niveau non plus sans type** : un circuit que ni le mod ni les règles
  ni le joueur n'ont rangé sous un type (une route, un décor) n'est pas un
  circuit. La base garde le niveau que donnent les layouts ; **il se lit sur
  les catégories affichées**, la décision du joueur posée dessus : un circuit
  que le joueur range sous `freeroam` perd son niveau, et le retrouve s'il
  retire cette catégorie. Le joueur qui **ajoute** un type d'exclusion à un
  circuit garde aussi `#circuit` à côté (la décision s'ajoute au calcul, elle
  ne le corrige pas) : il retire `#circuit` s'il n'en veut plus.
- Le niveau se **calcule**, il ne se saisit pas (aucune décision du joueur) ;
  il s'affiche dans le sous-titre de la fiche du circuit, en colonne
  (masquée par défaut) et en filtre « Niveau ». Les longueurs s'écrivent de
  toutes les façons (`4300m`, `6.213km`, `4.300`, `1.350 Miles`, `5,5km`,
  `6460m / 4,014mi`) : un nombre sans unité sous 100 est en kilomètres, un
  point suivi de trois chiffres un séparateur de milliers.
- Une discipline déclare dans `fits.json` un niveau minimal à côté des types
  acceptés (le Grand Prix actuel veut International). Une saison historique
  garde d'abord son calendrier réel.
- **Le niveau minimal n'écarte jamais un circuit d'un calendrier réel livré.**
  Un circuit installé que reconnaît la correspondance d'un tour de calendrier
  (ses mots, ou ses autres noms de `track_aliases.json`), dans n'importe quel
  règlement réel livré, passe le niveau minimal même sans tag `street` : un
  tracé urbain ou historique dont l'auteur n'a rien marqué a la longueur d'une
  route, pas celle d'un circuit. Un circuit d'aucun calendrier livré garde son
  niveau demandé.
- **Le grade réel ne s'affiche pas**, même pour un circuit reconnu : c'est un
  fait daté qu'il faudrait tenir à jour.

## 11. Décisions (2026-12-13)

1. Échelons de monoplace : « Formula tier 2/3/4 », expliqués par l'infobulle
   (§5.1).
2. GT500, GT300 et GTO, classes d'une seule série : « Japanese GT (top
   class) », « Japanese GT (second class) », « North American GT (1971–1994) »
   (§5.2).
3. GTE ou GT2 moderne de 2019 à 2023 : la puissance du mod départage, au seuil
   de 600 ch ; sans puissance, « à confirmer » (§5.2, §6).
4. Niveau de performance : ± 15 % de kg/ch, sans échelle affichée (§8).
5. Grade réel d'un circuit : pas affiché (§10.2).
6. Classes créées par le joueur : oui (§6).
7. Rallye et drift : plus tard, avec leurs chantiers (§5.6).

## 12. Déroulé

1. Valider ce document : fait (2026-12-13).
2. Le catalogue des classes en données, et les contrôles du §9.1 : fait
   (2026-12-13).
3. Les règles réécrites contre le catalogue, avec les corrections du §1 :
   fait (2026-12-13), sauf la déduction « à confirmer » (§6, point 4).
4. Le corpus de cas, depuis la bibliothèque de référence : fait
   (2026-12-14) ; les cas des circuits et des règlements viennent avec les
   étapes 6 et 7.
5. Les libellés (i18n) : classe, type, type de circuit, et l'affichage passé à
   la classe : fait (2026-12-14).
6. Les circuits : types et niveau : fait (2026-12-14).
7. Les règlements et `fits.json` sur les classes : fait (2026-12-14).
   Le niveau minimal n'est demandé qu'au Grand Prix, à un circuit (pas à
   un tracé urbain : son niveau ne se lit pas) qui a un niveau ; les
   adversaires tirés d'un vivier préfèrent, dans la classe du joueur, ±
   15 % de son kg/ch (écran de lancement et assistant de championnat ; le
   tirage du générateur côté Rust n'en tient pas compte, il ne lit pas les
   fiches techniques).
8. Le nettoyage : plus de catégorie de voiture ; l'ancien choix forcé
   converti en classe : fait (2026-12-14).
9. La grille proposée (`CHANTIERS.md`), qui attendait ce chantier.
