# Nettoyage des règles et explication des classes

*Document de travail (2026-12-14), suite du chantier « Correction du
classement » (`SPEC-classes.md`). Il dit ce que deviennent les règles livrées
depuis que les voitures ont une classe et plus de catégorie, et ce que le
joueur voit du classement. Ce document disparaît quand le lot est fait, son
contenu passé dans `SPEC-classes.md`, `SPEC-regles.md` et `SPEC-taxonomies.md`.*

## 1. Le constat

Depuis l'étape 8 du chantier, une voiture n'a plus de catégorie : sa classe
vient du catalogue (`class-catalog.json`), qui lit les tags bruts sans
tenir compte du `#` ni de la casse. Les règles livrées, elles, datent de la
catégorie. Inventaire fait sur `default-tag-rules.json` le 2026-12-14 :

- **Bonnes et cohérentes** : les 51 corrections de marque, les 5 extractions
  de fiche technique, les règles de circuit (fusions et liste des types).
- **Redondantes** : une trentaine de fusions de tags de voiture fabriquent un
  `#tag` que le catalogue reconnaît déjà sous sa forme brute (`gt3` →
  `#gt3`). La voiture affiche alors deux fois le même tag.
- **Contraires aux noms neutres** (`SPEC-classes.md`, section 4) : elles
  affichent comme tags produits par Pit Box `#formula 1`, `#btcc`, `#dtm`,
  `#tcr`, `#wtcr`, `#can-am`, `#gt500`, `#trans am`, `#formula ford`.
- **Des preuves de classe déguisées** : quatre règles « nom → tag » donnent
  directement un id de classe comme tag (`huracan st` → `one_make_cup`,
  `f1 gtr` → `gt1`, `auriel 90` → `gto_north_america`), cinq autres un
  `#gt1` (les GT de RSS).
- **Un défaut** : `pitbox.class.gt500` range une voiture dont la classe
  d'AC vaut `gt2` en `#gt500`. Aucun mod de la bibliothèque de référence
  n'est touché, ceux des autres joueurs le seraient.
- **Des synonymes à trois endroits** pour les voitures : les fusions de
  l'écran Rules, la table des familles et les alias du catalogue.
- **Des pseudo-marques** : 24 voitures sont rangées sous « Race Sim Studio »,
  11 sous « ASR OWC 1991 », 3 sous « VRC », alors que ces trois noms sont
  dans la liste « pas une marque ».

## 2. Une notion par question

| Question | Notion | Où vivent ses synonymes | Où le joueur la corrige |
| --- | --- | --- | --- |
| Qui l'a construite ? | marque | table des marques | Rules (correction de marque), Marques |
| Route ou course ? | type | règles de type (`class_fix`) | Rules (correction de type) |
| Avec qui elle court ? | classe | **catalogue des classes seulement** | la fiche (forcer, en masse aussi) ; onglet Classes en lecture seule (§5) |
| Où la ranger pour naviguer ? | famille | la classe d'abord, la table des familles pour une voiture sans classe | Familles |
| Le reste | tags et traits | aucun : affichage normalisé (§4) | rien |
| Quel genre de circuit ? | type de circuit | fusions de tags de circuit | Rules, Familles › Circuits |

Le `#` d'un tag de voiture ne veut plus rien dire ; il garde son sens sur un
circuit, où il porte le type.

## 3. L'inventaire des règles de voiture

### 3.1 Gardées telles quelles

- Les 51 corrections de marque (`pitbox.brand.*`), dont Vortex → Dodge et
  Shadow → Saleen ; `pitbox.brand.bar` (→ « Bar », aucun mod) est à
  vérifier : BAR est une écurie, pas une marque.
- Les 5 extractions de fiche technique.
- `pitbox.category.classic-*` : l'année avant 1990 et les tags vintage font
  Classic (TAXO§7.3).
- `pitbox.name.police`, `pitbox.name.taxi`, `pitbox.name.truck` : ils
  produisent des traits.

### 3.2 Retirées : doublons d'une preuve que le catalogue lit déjà

`gt1`, `gt3`, `gt4`, `gt2`, `gte`, `gte-gt3`, `n-gt`, `lmh`, `lmp3`, `dpi`,
`dpi-2`, `cup`, `touring`, `btcc`, `tcr`, `dtm`, `drm`, `group-3`, `group-4`,
`group-5`, `formula-ford`, `sgt500`, `supercar`, `hypercar`, `small-sports`,
`sportscars`, `vintage`, `prototype`, `gt`, `traffic` (déjà éteinte) — tous
`pitbox.car-merge.*`.

**Avant de retirer une fusion, chacun de ses synonymes d'entrée doit être
connu du catalogue (alias d'une classe) ou de la table des familles.**
L'inventaire en trouve qui ne le sont pas, à transférer :

| Fusion | Synonymes à transférer | Vers |
| --- | --- | --- |
| `can-am` | `can am` | alias de `group7_north_america` |
| `trans-am` | `trans-am`, `transam` | alias de `pony_car_historic` et `muscle_spec_modern` (avec leurs gardes d'année) |
| `rally` | `rallye`, `rally wrc` | famille Rally |
| `sport` | `sport`, `roadsport`, `sportcar` | alias de `road_sports` (garde street) et famille Sportscars |
| `single-seater` | `single seater` | famille Openwheel |
| `proto-c` | `prototypes grc`, `group-c/3.5` | alias de `group_c` |
| `lemans` | `le mans` | trait `endurance` |
| `historic` | `historic` | trait `vintage` |

### 3.3 À repenser : fusions qui ajoutent une famille ou un trait

`lmdh`, `lmp1`, `lmp2`, `lmp900`, `lmgtp`, `proto-c`, `lmgt` ajoutent
`prototype` et `endurance` ; `f1`, `f2`, `f3` ajoutent `open wheeler` et
`singleseater` ; `hothatch` ajoute `hatchback` ; `wangan` ajoute `jdm` ;
`grand-prix` ajoute `gp` ; `open-wheeler`, `muscle` ajoutent leur propre
forme.

- La famille vient désormais de la classe : pour une voiture classée, ces
  ajouts sont des doublons. Ils ne servent qu'à une voiture sans classe ; la
  table des familles connaît déjà ces mots.
- Le trait `endurance` : chercher qui le lit (filtre Tag seulement ?). Si
  personne, le dériver de la classe (une propriété du catalogue) ou le
  retirer.
- **Décidé (2026-12-15)** : retirer ces fusions, après transfert des
  synonymes comme au §3.2, sauf si un lecteur du trait `endurance` est
  trouvé ; dans ce cas, le dire avant de retirer.

### 3.4 Transformées en preuves du catalogue

| Règle | Devient |
| --- | --- |
| `pitbox.name.gt-ferruccio`, `-lanzo`, `-shadow`, `-tornado`, `-vortex` (→ `#gt1`) | mots du nom de `gt1` (« GT Ferruccio »…, voiture de course) |
| `pitbox.name.f1-gtr` (→ `gt1`) | mots du nom de `gt1` |
| `pitbox.name.huracan-st` (→ `one_make_cup`) | mots du nom de `one_make_cup` |
| `pitbox.name.auriel-90` (→ `gto_north_america`) | mots du nom de `gto_north_america` |
| `pitbox.name.cup` (→ `#cup`) | mot du nom de `one_make_cup` (voiture de course) |
| `pitbox.name.tuned` (→ `#tuned`) | mot du nom de `road_tuned` (voiture de route) |
| `pitbox.name.traffic` (→ `#traffic`) | mot du nom de `traffic` |

Ensuite, la règle « un id de classe porté en tag prouve la classe » ne sert
plus qu'aux tags écrits à la main : à garder pour eux.

### 3.5 Les corrections de type (`class_fix`)

Elles lisent le champ `class` du `ui_car.json` quand il ne vaut ni `race` ni
`street` (`rally`, `tcr`, `f1`, `drift`…). Leur premier rôle, fixer le type,
reste. Les tags qu'elles ajoutent deviennent des preuves du catalogue d'une
sorte nouvelle : « le champ class du mod vaut… ». `pitbox.class.gt500` perd
`gt2` (§1). `pitbox.class.gt2` lit `#gt2` dans le champ class : à vérifier
sur un mod réel, sinon à retirer.

### 3.6 Les règles retirées chez les joueurs

Une règle retirée passe par le rapport de mise à jour de `SPEC-regles.md`.
Un joueur qui l'avait désactivée ou dérivée garde sa décision ; une règle de
joueur qui reproduit une règle livrée (la `own-1` de la bibliothèque de
référence, copie de la fusion `traffic`) n'est pas touchée.

## 4. Les tags affichés

- Sur une voiture, deux tags qui ne diffèrent que par la casse ou le `#`
  n'en font qu'un à l'affichage et dans le filtre Tag (`GTE-GT3`,
  `#gte-gt3` et `gte-gt3` : un seul). Rien n'est réécrit, ni dans le mod ni
  dans la base.
- Les tags produits par Pit Box n'emploient plus de nom de série : c'est le
  §3.2.

## 5. L'onglet Classes de Classement

En lecture seule, comme le catalogue lui-même :

- une ligne par classe, rangée par famille : son libellé, sa période, son
  nombre de voitures ;
- dépliée : ses preuves en clair (« voitures Kunos : … », « tags : gt3
  (voiture de course) », « mots du nom : … », « gt2 de 2011 à 2018 ») et
  l'explication de la classe (l'infobulle de `SPEC-classes.md`) ;
- un lien vers les voitures de la classe (le filtre Class posé) ;
- en tête, les voitures sans classe, avec leur nombre.

Le joueur n'y modifie rien. Ses deux leviers restent le choix forcé d'une
voiture et une règle qui ajoute le bon tag ; l'onglet le dit une fois, en
complément du bandeau, pas en mode d'emploi.

## 6. « Pourquoi cette classe ? » sur la fiche

Sous la classe de la fiche voiture, une ligne dit la preuve qui a décidé :

| Cas | Ligne |
| --- | --- |
| choix forcé | « Choisie à la main » et le retour au calcul |
| id Kunos | « Voiture Kunos » |
| tag | « Tag gt2, voiture de 2011 » (la garde qui a joué) ; un clic mène à la règle qui a produit le tag, s'il vient d'une règle |
| mot du nom | « « GT1 » dans le nom, voiture de course » |
| déduction (§7) | « À confirmer : déduite de sa puissance et de son année » |
| aucune | « Aucune preuve » et l'action pour forcer une classe |

Le connecteur sait déjà l'essentiel (`explain_classification`) : l'écran et
lui disent la même chose.

## 7. La déduction « à confirmer »

`SPEC-classes.md`, section 6, point 4 : pour une **voiture de route** sans
aucune preuve, une classe proposée d'après sa puissance, son poids et son
année.

- Les classes visées : vintage avant un seuil d'année, Everyday cars, Small
  sports, Sports cars, Supercars, Road hypercars.
- Les seuils se mesurent sur les voitures de route déjà classées de la
  bibliothèque de référence, et s'écrivent dans la spec.
- Une classe déduite se distingue partout où la classe s'affiche (pastille
  « à confirmer »), n'entre pas dans les adversaires « même classe » d'un
  championnat, et devient une classe ordinaire dès que le joueur la
  confirme (choix forcé).
- Une voiture de course n'est jamais déduite.

## 8. Les pseudo-marques

« Race Sim Studio », « ASR OWC 1991 » et « VRC » sont des studios ou des
packs, déjà listés comme « pas une marque », et pourtant affichés comme
marques. À comprendre avant de corriger : la liste ne s'applique-t-elle
qu'à certaines sources de marque ? **Décidé (2026-12-15)** : une voiture
fictive sans marque réelle (une Formula Hybrid de RSS) est en « marque
inconnue », jamais sous le nom d'un studio ou d'un pack.

## 8bis. La famille Everyday

La classe « Everyday cars » est rangée aujourd'hui dans la famille Misc.
**Décidé (2026-12-15)** : une famille à elle, Everyday (voitures courantes,
utilitaires), avec son pictogramme. Misc reste aux mods insolites (motos,
tondeuses, avions, le simracer sur sa chaise de bureau…). Les voitures que
la déduction du §7 range en Everyday cars y vont aussi.

## 9. Le lot, pour Claude Code

1. Les transferts de synonymes du §3.2, puis les retraits des §3.2 et §3.3
   (après la recherche des lecteurs du trait `endurance`), avec un test qui
   vérifie qu'aucune voiture de la bibliothèque de test ne change de classe
   ni de famille à cause d'un retrait.
2. Les transformations du §3.4 et du §3.5, le défaut de `gt500`.
3. L'affichage normalisé des tags (§4).
4. L'onglet Classes (§5) et la ligne « pourquoi » (§6).
5. La déduction « à confirmer » (§7).
6. Les pseudo-marques (§8) : comprendre pourquoi la liste « pas une
   marque » ne s'applique pas, puis « marque inconnue » ; la famille
   Everyday (§8bis).
7. Relevé avant/après sur la vraie bibliothèque : classes, familles, tags
   affichés par voiture ; aucune régression attendue hors des voitures
   déduites.
