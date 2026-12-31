# Pit Box — taxonomies

## Spécification d'implémentation

*Marques, pays et catégories sont des termes du produit, de forme identique, curés dans les onglets Marques, Pays et Familles de **Classement** (`SPEC.md` §7.2quater). Les tables livrées et les décisions de l'utilisateur suivent le modèle catalogue + surcouche de `SPEC-regles.md` (REGLES§2).*

---

# 1. Objet

La marque d'une voiture, le pays d'un circuit ou d'une voiture, les tags de catégorie arrivent comme des **chaînes** écrites par les auteurs : `Alfa` et `Alfa Romeo`, `Japan` et `japan` seraient des valeurs distinctes, rien n'y serait attaché (un emblème), rien ne les regrouperait (`#LMP1`, `#group-c` et `#LMH` sont parents). Elles deviennent des **termes** : un nom canonique, des orthographes rattachées (alias), un emblème.

---

# 2. Une seule forme, trois usages

**Résolution, commune aux trois** : une chaîne brute est cherchée parmi les orthographes rattachées aux termes de même nature ; trouvée, elle donne le terme canonique, sinon elle reste son propre terme. C'est un **index, pas un moteur de règles** (§8) : un mod importé demain trouve ses termes par simple recherche, et hérite de leurs emblèmes. Un terme sans mod rattaché reste en base, masqué.

## 2.1 Ce qui diffère d'un usage à l'autre

| | **Marque** | **Pays** | **Catégorie** |
|---|---|---|---|
| Source des chaînes | champ `brand` | champ `country` | tags commençant par `#` |
| Cardinalité par mod | 1 | 1 | **N** |
| **Partitionne la bibliothèque** | oui | oui | **non** |
| Emblème | logo issu des mods, **curé** (§4) | drapeau **du jeu** | icône **embarquée** |
| Variants à départager | oui | non | non |
| Deux niveaux d'emblème | oui (§3) | non | non |
| S'applique à | voitures | voitures **et** circuits | voitures |

**La ligne qui compte le plus est la cardinalité.** Une voiture porte une marque et un pays, mais plusieurs catégories : sur l'installation de référence, 535 appartenances de catégorie pour 287 voitures. Une 250 GTO est Classic, Sportscars *et* Race.

Conséquence directe, spécifiée dans la spec index : poser une seconde catégorie **croise** (`ET`), poser une seconde marque ou un second pays **remplace**.

## 2.2 Pays : une table pour deux bibliothèques

Le champ `country` existe dans les métadonnées des circuits comme dans celles des voitures. **Une seule table de pays**, partagée. Curer `Japan` / `japan` / `JP` une fois corrige les deux bibliothèques.

---

## 2.3 Une notion par question

| Question | Notion | Où vivent ses synonymes | Où le joueur la corrige |
| --- | --- | --- | --- |
| Qui l'a construite ? | marque | table des marques | Règles (correction de marque), Marques |
| Route ou course ? | type | règles de type (`class_fix`) | Règles (correction de type) |
| Avec qui elle court ? | classe | **catalogue des classes seulement** | la fiche (forcer, en masse aussi) ; l'onglet Classes est en lecture seule |
| Où la ranger pour naviguer ? | famille | la classe d'abord, la table des familles pour une voiture sans classe | Familles |
| Le reste | tags et traits | aucun : affichage normalisé | rien |
| Quel genre de circuit ? | type de circuit | fusions de tags de circuit | Règles, Familles › Circuits |

Le `#` d'un tag de voiture ne veut plus rien dire ; il garde son sens sur un circuit, où il porte le type. **Deux tags de voiture qui ne diffèrent que par la casse ou le `#` n'en font qu'un**, à l'affichage de la fiche, de la colonne Tags, de la recherche et dans le filtre Tag (`GTE-GT3`, `#gte-gt3` et `gte-gt3` : un seul, sous l'écriture du premier). Rien n'est réécrit, ni dans le mod ni dans la base.

**Une voiture n'est jamais rangée sous un studio ou un pack** (SPEC.md, § sur la marque) : sans vraie marque dans son nom, elle est en « marque inconnue », qui est aussi une valeur du filtre Marque. La famille **Everyday** (voitures courantes, utilitaires ; silhouette de `Street`) n'a pas de tag d'auteur : on y entre par la classe Everyday cars, qu'elle soit prouvée ou déduite.

# 3. Emblème — deux niveaux, pour les marques seulement

**Un logo de marque évolue avec le temps.** Le blason Porsche a changé, le rond BMW s'est aplati en 2020, Nissan a refait le sien la même année. Une Fairlady de 1969 portant le logo d'époque et une GT-R de 2013 portant le moderne, **ce n'est pas une incohérence — c'est juste**.

Mais toutes les différences entre variants ne viennent pas de là. Trois causes coexistent, indiscernables depuis le fichier seul : la justesse historique, la qualité variable des sources, et les défauts francs comme un fond blanc cuit.

La bonne question n'est donc pas *quel logo*, c'est **à quel niveau**.

| Niveau | Où | Emblème utilisé | Curation |
|---|---|---|---|
| **Voiture** | carte de grille, colonne de session, fiche de détail | le `badge.png` **de cette voiture**, tel quel | **aucune** |
| **Marque** | index par marque, éditeur du filtre `Marque`, onglet Marques | un logo **canonique** | §4 et §6 |

Au niveau voiture, la variation d'époque est signifiante et l'application n'a rien à corriger — c'est déjà le comportement actuel, il est conservé.

**Une seule exception : le badge d'emprunt** (§4). Le badge d'une équipe ou d'un moddeur n'est pas un logo d'époque de la marque : une voiture VRC rangée sous Alfa Romeo ne montre donc pas le badge VRC mais le **logo de sa marque** (le canonique, §4), et rien si la marque n'en a pas. Le même critère sert aux deux niveaux : un badge qui ne vote pas pour la marque ne la représente pas non plus sur la voiture.

Au niveau marque, il n'y a pas d'année à représenter : la marque est une catégorie, pas un millésime.

**Pays et catégories n'ont qu'un niveau** : leur emblème est fixe, identique partout, sans curation d'image possible.

## 3.1 Pays — drapeaux du jeu

Le drapeau d'un pays est celui qu'Assetto Corsa livre (`content/gui/NationFlags/`), trouvé par le nom du pays dans la table du jeu — la même que la colonne Nationalité du plateau (`nationalities.rs`). La curation d'un pays ne porte donc que sur **le nom et les orthographes**, jamais sur l'image. Un pays inconnu de la table du jeu n'a pas de drapeau (jamais un drapeau approché) et apparaît dans les propositions de rattachement (§7.2). Seul « Fictif » (§7.5) a un drapeau dessiné par l'app.

## 3.2 Catégories — icônes embarquées

Jeu de silhouettes SVG livrées avec l'application (`src/lib/library/familyIcons.ts`), de profil, sur une grille de 120 × 52. Le corps prend la couleur de l'interface ; un accent de couleur (aileron, liseré, boue…) garde la sienne ; vitres et pneus sont de vrais trous.

**Avec une famille livrée** : berline compacte (`Hatchback`, l'ancienne silhouette `street`), coupé sportif (`Sports`), classique (`Classic`), voiture de course à aileron (`GT`, l'ancienne silhouette `race`), prototype fermé (`Proto`), monoplace (`Openwheel`), drift, rallye, camion léger (`Traffic`), muscle car (`Muscle`), supercar (`Supercar`), berline de course à aileron (`Touring`), pick-up haut sur roues (`Offroad`, buggy compris), kart (`Kart`), un cône de chantier (`Misc`), la voiture courante et l'utilitaire (`Everyday`, silhouette de `Street` ; on y entre par la classe Everyday cars, jamais par un tag d'auteur : `van` reste sans famille), une voiture de série à rond de numéro (`Cup`, « Monotype » en français), un stock car (`Stock car`) et un coupé surbaissé à aileron et jantes larges (`Tuner`). Les deux entrées calculées qui ferment la liste (§6.1) ont chacune la leur : un point d'interrogation sur une voiture de route (« Autres · route »), sur une voiture de course (« Autres · course »). Elles ne se choisissent pas pour une famille.

**`Street` et `Race` ne sont plus des familles livrées** : elles venaient du champ `class` de `ui_car.json` et couvraient presque toute la bibliothèque (193 et 184 voitures sur 430) ; une tuile qui couvre la moitié des voitures ne filtre rien. Leurs silhouettes servent à `Hatchback` et à `GT`. Leurs identifiants sont retirés du catalogue et ne sont pas réutilisés. Une attribution de musique qui les nommait reste dans `music.json`, sans effet, et le rapport de mise à jour le dit.

**`GT`** est celle de course : `gt1`, `gt2`, `gt3`, `gt4`, `gte-gt3` et leurs voisins sans ambiguïté (`gt500`, `n-gt`, `ngt`, `lm-gte`, `lmgt`). Les groupes `group 3` et `group 4` en font partie. Le tag `gt` nu n'y est pas : il est posé aussi sur des prototypes LMP1 et sur une voiture de route. **`Hatchback`** (« Compacte » en français) : `hatchback`, `hot hatchback`, `hot hatch`, `hothatch`.

**Icônes seules**, sans famille livrée : bus et van, dragster, camion de course, monoplace d'avant-guerre. Elles se choisissent pour une famille de l'utilisateur, ou comme autre icône de `Traffic`. Une icône coûte peu et ne dit rien du classement ; une famille livrée engage tout le catalogue de règles.

Le glyphe neutre est celui de `Non classé`.

**Ce qui fait une famille livrée** — trois critères, tous vrais :

1. **Elle se reconnaît de profil à 34 px de haut.** Sinon l'index ne se lit pas : la largeur d'une voiture ne se voit pas de profil, seuls la ligne, l'assiette et les accessoires distinguent.
2. **Ce n'est pas déjà le croisement de deux familles.** Une voiture peut avoir plusieurs familles, qui se croisent par ET : une monoplace d'avant-guerre est `Openwheel` ET `Classic`, elle n'a pas de famille à elle.
3. **C'est une forme ou un usage, pas une caractéristique.** L'électrique est une motorisation : elle relève de la fiche technique, pas d'une famille.

Écartés, chacun pour sa raison : `Electric` (motorisation, critère 3), `Hillclimb` (une discipline, déjà une catégorie de circuit, §3.3), `Vintage F1` (croisement `Openwheel` ET `Classic`, critère 2), la moto en famille à part (des mods trop rares : elle va dans `Misc`, qui reste aux mods insolites : motos, tondeuses, avions, le simracer sur sa chaise de bureau).

**`Cup`** : `cup`, `tt cup`, `porsche cup`, `global cup`, `458challenge` — et toute voiture dont le **nom** contient « Cup » en mot entier (une règle de nom `whole_word` : « Cupra » n'est pas une Cup). **`Stock car`** : `nascar`, `stock car`, `stockcar`, `arca` ; le `stock` nu reste sans famille (c'est un tag de route). **`Tuner`** : `wangan`, `shutoko`, `touge`, `tuned`, `tuning`, `super street`, `street-spec` — et « Tuned » en mot entier dans le nom ; `jdm` n'en est pas (il couvre des voitures d'origine). **`Touring`** prend aussi `drm`, `group 5` et `group a`, **`Muscle`** `trans am`. `trackday`, `stock`, `van` et `tesla` n'ont pas de famille : ils décrivent un usage ou une motorisation, pas une forme.

**Un tag ne doit pas entrer dans une famille par effet de bord d'une autre règle.** Les fusions du catalogue qui ajoutent un tag de famille (`gra`, `rally gr4`, `lmgt`) n'ajoutent que ce qui est vrai de la voiture : un Groupe A n'est ni `group 3` ni du rallye par défaut, un Groupe 4 de rallye n'est pas une GT, une LM GT (1999-2010) n'est pas une classique.

**`Misc` n'est pas `Non classé`.** `Non classé` veut dire *on ne sait pas* : glyphe neutre. `Misc` veut dire *on sait, et ce n'est pas une voiture* — moto, tondeuse, avion, simracer…

L'utilisateur **choisit** l'icône d'une famille dans ce jeu ; il n'en fournit pas. Une famille inventée par l'utilisateur reçoit le glyphe neutre tant qu'il n'en a pas assigné une.

## 3.3 Catégories de circuit — pictogrammes embarqués

Même grille (120 × 52) et même poids que les silhouettes de voitures, pour que les deux index se lisent comme un seul jeu : circuit, ville, ovale, drift, touge, spéciale de rallye, rallycross, course de côte, drag, autoroute / freeroam, karting, A2B, test, et le circuit en demi-teinte pour `Non classé` (`src/lib/library/trackCategoryIcons.ts`). Une icône par catégorie livrée — un test le vérifie sur la liste blanche des règles ; une catégorie créée par l'utilisateur prend le circuit tant qu'il n'en a pas choisi une autre.

Le nom livré d'une catégorie est **anglais dans toutes les langues** (`Street`, `Hillclimb`, `Rally`) : c'est le tag que les `ui_track.json` écrivent et que les pilotes emploient, du jargon Assetto Corsa au même titre que *skin* ou *layout*. Seul un nom donné par l'utilisateur dans Familles › Circuits le remplace.

Le pictogramme dessine aussi la vignette d'un circuit non installé sur la page Online.

---

# 4. Sélection automatique du logo canonique

*Marques uniquement. Le logo affiché sur une voiture reste le sien (§3).*

**Le gros du travail doit se faire sans l'utilisateur.** Cent marques à curer à la main, personne ne le fera. La curation manuelle est un rattrapage, pas une corvée d'installation.

Quand plusieurs mods fournissent un `badge.png` pour la même marque, le variant retenu est choisi dans cet ordre :

| # | Critère | Pourquoi |
|---|---|---|
| 1 | **Fond transparent** | le plus discriminant — c'est le cas Porsche, dont le logo Kunos porte un fond blanc cuit |
| 2 | Résolution la plus élevée | |
| 3 | Vote majoritaire | le variant utilisé par le plus de voitures est probablement le canonique |
| 4 | Identifiant de mod, ordre alphabétique | départage déterministe : deux lancements donnent le même résultat |

**Avant ces quatre critères : un badge d'équipe ne vote pas.** Certaines équipes n'ont pas le droit d'écrire la vraie marque : les voitures VRC déclarent `"brand": "VRC"` dans leur `ui_car.json` et portent le badge de l'équipe, et ce sont des règles qui les rangent sous Peugeot ou Volkswagen. Transparent et net, ce badge gagnait le critère 1 contre le vrai logo. Un badge ne vote donc pas pour une marque quand **sa voiture ne la déclare pas** (ni à la casse près, ni par une fusion, ni en mots entiers dans ce qu'elle déclare : « Mercedes Benz AMG » déclare Mercedes-Benz) **et** que **le même fichier sert aussi pour une autre marque**. La seconde condition protège un pack qui ne déclare aucune marque mais livre les vrais logos, un fichier par marque (un pack « traffic » et ses badges Isuzu ou Toyota). Mesuré sur la bibliothèque de référence : 19 badges sur 357 concernés, ceux de VRC (8 marques) et de RSS (Lamborghini, Lexus), et aucun autre. Un tel badge reste proposé dans l'onglet Marques, en retrait, pour un choix à la main ; une marque qui n'a que lui n'a pas de logo automatique (ses initiales s'affichent).

**Le vote majoritaire s'adapte tout seul à la collection.** Une bibliothèque à dominante moderne élit le logo moderne ; une collection des années 60 élit celui d'époque. Aucune règle de récence n'est nécessaire, et il ne faut pas en ajouter : elle imposerait l'identité actuelle d'une marque à quelqu'un qui ne possède que ses voitures anciennes.

**Détection du fond opaque.** Échantillonner l'anneau de bordure de l'image : si plus de 95 % des pixels du pourtour sont opaques et de teinte quasi uniforme, le logo est classé « fond cuit ». Seuil en dur dans le code, pas exposé.

Cette détection sert deux fois : au critère 1 ci-dessus, et au mode de rendu (§5).

---

# 5. Rendu d'un logo à fond cuit

Un logo à fond blanc opaque bave sur une interface sombre. Il est alors affiché dans une **pastille claire arrondie** — fond `#ececed`, rayon 2 px, `object-fit: contain`, marge intérieure 2 px. Ça le fait passer pour un choix graphique au lieu d'un défaut.

**Le mode de rendu est une propriété du fichier, pas du terme.** Détecté automatiquement (§4) et **appliqué partout où ce fichier s'affiche** — y compris sur la carte de grille et la fiche de détail, où le logo n'est pourtant pas curé.

C'est ce qui règle le cas Porsche sans toucher au niveau voiture : le badge Kunos à fond blanc reste celui de la voiture, mais il est rendu correctement.

Le mode reste corrigeable manuellement pour le logo canonique — un fond peut être détecté à tort. Au niveau voiture, la détection est automatique et non modifiable ; corriger 312 badges à la main n'a pas de sens.

Sans objet pour les pays et les catégories, dont les emblèmes sont embarqués et transparents par construction.

---

# 6. Les trois onglets de Classement

`Marques`, `Familles` et `Pays` sont trois des quatre onglets de **Classement**, à côté de `Règles`, à plat et sans sous-rubrique (REFONTE§3). L'Atelier qui les portait d'abord s'est partagé en Classement et Fichiers (`SPEC.md` §7.2quater).

## 6.1 Liste — structure commune

Une ligne par terme :

```
[emblème 20px]  Alfa Romeo        42 voitures    3 variants     ›
[emblème 20px]  Porsche           61 voitures    5 variants  ⚑  ›
[plaque      ]  Abarth             4 voitures    1 variant      ›
```

Colonnes : emblème, nom canonique, nombre de mods rattachés, nombre de variants (marques seulement), fanion de curation manuelle, chevron.

Tri : **les pays et les familles par nombre de mods décroissant** (les termes qui comptent sont ceux qu'on voit le plus), **les marques par nom** — on y cherche une marque comme dans un répertoire ; l'ordre par nombre reste celui de l'index.

**Trois entrées calculées ferment la liste, qui ne sont pas des familles** (aucun tag ne s'y rattache) : « Autres · route » (classe `street`, aucune famille), « Autres · course » (classe `race`, aucune famille) et « Non classé » (pas de classe, aucune famille). Toujours à la fin, dans l'ordre, quel que soit leur nombre — exception au tri par nombre. Dans l'index, tuiles pointillées à emblème neutre ; chacune se filtre comme une famille.

**Colonne supplémentaire pour les catégories :** le nombre de tags rattachés à la famille.

## 6.2 Détail d'un terme

Cliquer une ligne la déplie :

| Champ | Marque | Pays | Catégorie |
|---|---|---|---|
| Nom canonique, éditable | ✓ | ✓ | ✓ |
| Alias | chaînes de marque | chaînes de pays | **tags `#…`** |
| Code ISO | — | ✓ | — |
| Variants de logo, cliquables | ✓ | — | — |
| Dépôt d'un fichier personnel | ✓ (§9) | — | — |
| Choix d'icône dans le jeu embarqué | — | — | ✓ |
| Mode de rendu `direct` / `plaque` | ✓ | — | — |
| Rétablir le choix automatique | ✓ | ✓ | ✓ |

## 6.3 Prévisualisation aux tailles réelles

**Obligatoire pour les marques.** L'éditeur montre le logo retenu aux tailles d'usage — 13, 18, 20 et 32 px — et sur les deux fonds, sombre et pastille claire.

Un logo choisi sur une grande prévisualisation se révèle illisible à 13 px une fois sur trois. Il faut voir la vraie taille au moment de choisir, pas après.

## 6.4 Familles › Circuits — les catégories de circuit

L'onglet Familles a un interrupteur **Voitures · Circuits**, le même que l'onglet Règles. Voitures, ce sont les familles, inchangées. Circuits, c'est la liste des catégories de circuit, **sortie de l'onglet Règles** : c'est un vocabulaire fermé, pas une heuristique — la même raison qui a donné leur onglet aux marques et aux pays. Règles garde les fusions qui produisent ces catégories.

Une ligne par catégorie, dans l'ordre de la liste : pictogramme (§3.3), nom affiché, badge `PIT BOX` si elle est livrée, nombre de circuits qui la portent, fanion ⚑ si elle diffère de la version livrée (nom, icône, désactivée, ajoutée, ou déplacée), rang et flèches d'ordre — le rang 1 reste la catégorie principale d'un circuit.

Ligne dépliée :

| Champ | Où c'est rangé | Réapplique les règles |
|---|---|---|
| Nom affiché ; l'identifiant reste le tag `#drift`, écrit une fois pour toutes | surcouche des taxonomies (`track_category_looks`) | non |
| Icône, choisie dans le jeu embarqué | idem | non |
| Activation (catégorie livrée) ; suppression (catégorie de l'utilisateur) | surcouche des règles (`track_categories`) | oui |
| Règles qui la produisent : les fusions de Règles dont la sortie contient le tag, avec leur bascule, leur compteur et un lien qui ouvre Règles sur la règle | surcouche des règles | oui (la bascule) |
| Mots-clés des serveurs en ligne : la table mot-clé → catégorie de la page Online | surcouche des taxonomies (`server_keywords`) | non |

L'ordre, l'activation, l'ajout et la suppression changent la catégorie qu'un circuit enregistre : ils réappliquent les règles à la bibliothèque, comme l'onglet Règles. Renommer ou changer l'icône ne réapplique rien.

**Sur un circuit précis**, l'utilisateur ajoute et retire des catégories à la main (`SPEC.md` §5, REGLES§3 niveau 4) : ce sont des deltas sur la liste calculée, rangés selon cette même liste — le rang 1 reste la catégorie principale —, et une catégorie qu'elle ne connaît pas vient après. Ils ne modifient pas la liste : ils ne réappliquent rien, et un retrait se voit ici dans la colonne d'effet, à côté du nombre de circuits qui portent la catégorie.

« Nouvelle catégorie » crée un tag tiré du nom (`Côte d'Azur` → `#cote_d_azur`), figé à la création comme l'id d'une famille, et range le nom saisi comme nom affiché. « Tout rétablir » remet la liste, les noms et les icônes tels que livrés ; les mots-clés de la page Online, édités mot par mot, ne sont pas touchés.

---

# 7. Fusion des variantes de nom

Mécanique identique pour les trois taxonomies.

## 7.1 Ce qui fusionne tout seul

**Uniquement les différences de casse, d'espaces et d'accents.** `PORSCHE` / `Porsche` / `porsche`, `Japan` / `japan` sont la même chaîne ; les fusionner n'est pas une décision.

**Exception pays :** un code ISO valide fusionne aussi automatiquement avec le nom du pays correspondant. `JP` → `Japon` n'est pas un jugement, c'est une table normalisée.

**Les espaces comptent pour rien, pas seulement leur nombre** : le jeu écrit `Viet Nam` là où tous les auteurs écrivent `Vietnam`. Et **la forme courte que le jeu écrit lui-même** vaut son nom : la table d'AC met entre accolades la partie que personne ne dit (`Venezuela, {Bolivarian Republic of}`, `Moldova, {Republic of}`, `Tanzania, {United Republic of}`), donc `Venezuela` est `Venezuela, {Bolivarian Republic of}` — c'est lire sa table, pas deviner. Une virgule sans accolades fait partie du nom (`Virgin Islands, British` et `Virgin Islands, U.S.` restent deux pays). Mesuré sur les 220 noms du jeu : aucune collision. Le reste — `Syria` pour `Syrian Arab Republic`, `Taiwan` pour `Taiwan, China` — est une décision, donc une orthographe du catalogue (§7.2).

## 7.2 Ce qui est proposé

Tout le reste. Pit Box classe les candidats par proximité — préfixe commun, inclusion, distance d'édition faible — et affiche un bandeau en tête de l'onglet :

```
⚑  3 fusions proposées
    Alfa  →  Alfa Romeo          38 + 4 voitures      [ Fusionner ]  [ Ignorer ]
    Mercedes  →  Mercedes-Benz   12 + 47 voitures     [ Fusionner ]  [ Ignorer ]
    Nismo  →  Nissan              6 + 61 voitures     [ Fusionner ]  [ Ignorer ]
```

**Jamais de fusion silencieuse au-delà de §7.1.** Elle détruirait des distinctions que l'utilisateur veut peut-être garder — `BMW` et `BMW Motorsport`, `Nissan` et `Nismo` — et elle serait invisible : impossible de comprendre pourquoi un filtre remonte quarante voitures au lieu de douze.

`Ignorer` est **définitif et mémorisé** : la proposition ne réapparaît pas au prochain scan. Réversible depuis le détail du terme.

## 7.3 Le cas des catégories est différent

Pour les marques et les pays, fusionner signifie *ces deux valeurs sont la même*. Pour les catégories, rattacher un tag à une famille signifie *ce tag appartient à cette famille* — une relation de parenté, pas d'identité.

```
Prototype  ←  #prototype, #group-c, #lmp1, #lmp2, #lmp3, #lmh, #gtp
GT         ←  #gt3, #gt2, #gt4, #gt1, #gte-gt3
```

Conséquences :

- **Le tag reste utilisable seul** comme filtre. Rattacher `#lmp1` à `Prototype` ne le fait pas disparaître ; il reste dans le filtre `Tag`.
- **La classe (`street` / `race`) ne rattache rien.** Elle ne nourrit aucune famille : c'est un filtre à part entière, à deux valeurs qui partitionnent la bibliothèque et se croisent avec les familles. Une voiture qu'aucune famille n'atteint tombe dans l'entrée calculée de sa classe (§6.1).
- **Classic se lit sur l'année, pas sur un tag d'auteur.** La famille ne lit que `#classic`, que le catalogue donne à une voiture dont l'année connue est **antérieure à 1990** ; sans aucune année connue, à une voiture portant un tag vintage (`vintage`, `historic`, `vintage gt`…, `pre-war`). Une année connue l'emporte sur le tag : une voiture de 2003 étiquetée « vintage » n'est pas Classic. L'année prise est la meilleure source (corrigée à la main sur la fiche, puis `ui_car.json`, puis la table du jeu) ; une année forcée à « inconnue » est inconnue. **Le seuil est un nombre écrit dans le catalogue, jamais « il y a N ans »** : une voiture ne change pas de famille au 1er janvier, mais par une mise à jour qui l'annonce et la chiffre. Les tags vintage restent des tags, dans le filtre Tag, mais ne rattachent plus à Classic. Une règle de l'utilisateur sur l'année a les mêmes bornes (« avant », « dès », ou les deux) et peut donner le tag d'une autre famille ; elle écrit toujours une année fixe. **Classic ne veut pas dire « historique en course »** : une Mazda 787B ou une Porsche GT1-98 de la fin des années 90 n'y est pas, et c'est voulu — elle se retrouve par sa famille de discipline et par le filtre de décennie. Le choix du seuil est contestable, il se conteste ici.

- **Un tag n'appartient qu'à une famille.** Le rattacher ailleurs l'y déplace. Sinon les compteurs d'index deviennent incompréhensibles.
- **Les propositions se font sur le vocabulaire du domaine**, pas sur la distance d'édition seule : une table de départ livrée avec l'application couvre les tags courants d'Assetto Corsa, et l'utilisateur complète.

## 7.4 Bénéfices en cascade

Une fusion acceptée produit, d'un seul coup :

- une liste de filtre plus courte et plus propre ;
- un index plus lisible (spec index) ;
- pour les marques, la règle de retrait du préfixe dans le nom (GRILLE§3.4) qui mord sur toutes les variantes, et le logo appliqué à toutes les voitures fusionnées.

---

## 7.5 Le pays « Fictif »

Un circuit peut se situer **nulle part** : Grand Valley, Trial Mountain, les circuits d'un jeu plutôt que d'une carte. Leurs auteurs écrivent ce qu'ils peuvent dans le champ pays — `Somewhere`, `blank`, `GT Sport` —, et la table du jeu n'offre rien pour eux.

**« Fictif » est un pays de l'app, pas du jeu.** Rangé sous le nom anglais `Fictional`, comme les noms du jeu, traduit à l'écran ; un drapeau neutre (une étoile sur fond gris) dessiné par l'app, puisque le jeu n'en livre pas. Il n'entre pas dans la liste des nationalités d'IA du plateau : aucune ne peut l'avoir.

- Un auteur qui écrit déjà `Fictional` y arrive seul, casse et espaces repliés (§7.1).
- Les autres valeurs s'y **rattachent** depuis le bandeau des pays inconnus, où « Fictif » est en tête des cibles. **Jamais présélectionné** : dire qu'un lieu est imaginaire est un jugement, que la proximité d'orthographe ne porte pas.
- Il n'est jamais proposé comme « inconnu du jeu » : il est connu, de l'app.

# 8. Migration depuis `Règles`

La correction des marques quitte `Règles` pour l'onglet Marques. **Même chose pour toute correction de pays ou de catégorie qui y figurerait.**

**Raison :** ce n'est pas la même mécanique. `Règles` est un moteur *conditions → actions*, appliqué à des critères flous — « si le dossier contient *drift*, alors tag drift ». Une correction de terme est une **table de correspondance exacte** : une chaîne, un terme canonique. Ce n'est pas une règle, c'est un index.

**La migration** a converti chaque correction exacte en orthographe du terme cible, à diff nul et en transportant sa couche (catalogue ou utilisateur, REGLES§13.7). **Rien ne se perd** : une correction qui ne se convertit pas (cible ambiguë, condition composite) reste une règle.

---

# 9. Fichier personnel de logo

*Marques uniquement.*

Formats acceptés : PNG et SVG. Le PNG doit faire au moins 64 px sur son plus petit côté.

**Trois contraintes :**

**Il est copié dans le dossier de données de Pit Box, jamais écrit dans le dossier Assetto Corsa.** Un gestionnaire de mods qui modifie les dossiers qu'il gère se met en position de casser une réinstallation, et l'utilisateur ne s'attend pas à ce que consulter une marque touche à son jeu.

**Il survit à la suppression de tous les mods de cette marque.** Sinon le travail de curation est perdu en désinstallant un pack. Un terme sans mod rattaché passe en `hidden`, reste en base, et réapparaît si un mod le réutilise. Un filtre `Afficher les termes sans mod` le montre.

**Il est prévisualisé aux tailles réelles avant validation** (§6.3), avec détection automatique du mode de rendu, modifiable.

## 9.1 Logo cherché en ligne

Pour une marque dont aucun mod ne livre le bon logo — Renault, dont la seule voiture est une VRC (§4) —, le détail d'une marque propose **« Chercher en ligne… »** à côté du fichier personnel. Une fenêtre affiche des candidats, l'utilisateur en choisit un, et le fichier est téléchargé puis traité **exactement comme un fichier personnel** : copié dans `logos/`, mêmes formats, même survie à la suppression des mods.

Trois sources, dans cet ordre, sans clé d'API :

1. **car-logos-dataset**, un index ouvert de 387 constructeurs (sur GitHub), aux logos tirés de carlogos.org : des emblèmes chromés à fond transparent, ce à quoi ressemble un badge du jeu, à 256 px. Un logo par marque, retrouvé par son nom — le nom exact d'abord, puis les noms qui contiennent la recherche ou qu'elle contient. Mesuré : 39 des 47 marques de la bibliothèque de référence, les absentes étant confidentielles (Tatuus, Glickenhaus, UD Trucks). En tête, parce qu'il est fait pour exactement cela. Marqué « carlogos » dans la grille.
2. **Wikidata, propriété P154 (« logo »)** des entités que nomme la recherche, la valeur de rang préféré d'abord : pour « Renault », le logo actuel du groupe, celui de 2009, celui de l'écurie de F1. Marqués « Wikidata ».
3. **Une recherche de fichiers sur Commons** (« <recherche> logo »), par pages de 30 : les logos d'autres époques, les variantes. L'offre la plus large et la moins convaincante — beaucoup de logotypes en lettres, de logos de modèles.

Seuls le SVG et le PNG sont proposés, puisque ce sont les seuls formats d'un fichier personnel.

**Jamais une image plus grande qu'un logo ne l'exige** (demandé à l'usage : des résultats dépassaient 5 000 px). Un SVG reste vectoriel, et la grille n'en affiche pas de dimensions — elles n'y veulent rien dire. Un PNG de Commons se télécharge dans la déclinaison à 500 px que Commons fabrique, pas en original. Et tout PNG téléchargé, quelle que soit sa source, est ramené à **512 px sur son plus grand côté** avant d'être rangé — jamais sous les 64 px de son plus petit côté qu'exige un fichier personnel, ce qu'un long logotype perdrait sinon.

Le téléchargement ne part que des hébergeurs de fichiers de ces sources (`upload.wikimedia.org`, `thumb.wikimedia.org`, le dépôt du jeu de données sur GitHub) et s'arrête au-delà de 5 Mo. **Rien n'est demandé au réseau avant que l'utilisateur ouvre la fenêtre.** La recherche part du nom de la marque et se corrige à la main (« Renault Sport »).

D'autres services de logos (Brandfetch, logo.dev) exigent une clé d'API : elle devrait vivre chez l'utilisateur, jamais dans le dépôt, qui est public. Écartés tant que les trois sources suffisent.

Google Images, la source de Playnite pour les icônes de jeu, a été écarté : c'est de l'extraction de page, contraire aux conditions de Google et cassée au premier changement de la page.

---

# 10. Où les emblèmes apparaissent

| Emplacement | Taxonomie | Niveau | Taille |
|---|---|---|---|
| Surtitre d'une carte de voiture | marque | voiture | 13 px |
| Surtitre d'une carte de circuit | pays | — | 14 × 10 px |
| Colonne de session, ligne de source | marque | voiture | 13 px |
| Fiche de détail d'une voiture | marque | voiture | 32 px |
| Tuile d'index par marque | marque | **terme** | 32 px |
| Tuile d'index par pays | pays | — | 44 × 29 px |
| Tuile d'index par catégorie | catégorie | — | 34 px de haut |
| Éditeur d'un filtre — suggestions et jetons | toutes | **terme** | 18 px |
| Onglets de Classement | toutes | **terme** | 20 px |
| **Résumé d'une puce de filtre** | toutes | **terme** | 16 × 11 px, **une seule valeur** |

**L'emblème dans une puce n'apparaît que si la puce porte une valeur unique.** Dès qu'elle en porte plusieurs (`Catégorie : ET Prototype, Race`), les emblèmes sont omis : ils rendraient la puce illisible et casseraient sa hauteur de 26 px.

**Chemin vers l'éditeur :** sur la fiche d'une voiture, un crayon paraît au survol à côté de la marque et ouvre `Classement › Marques` déplié sur elle.

**Pas d'édition dans le filtre.** Le popover porte déjà l'inclusion et l'exclusion ; y ajouter de la curation mélangerait deux modes dans un espace étroit, et obligerait à dupliquer le même éditeur.

---

# 11. Repères visuels

| Rôle | Valeur |
|---|---|
| Pastille claire (`render: 'plaque'`) | fond `#ececed`, rayon 2 px, marge intérieure 2 px |
| Icône de catégorie | remplissage `#d4d5d7`, `#fff` au survol |
| Terme curé manuellement, ou catégorie décidée sur un mod (fanion) | `--rosso-border` `#5c1212` |
| Bandeau de fusions proposées | fond `#1b1811`, filet gauche 2 px `#c88a2a` |
| Emblème manquant | glyphe neutre `--txt-4`, jamais de case vide |

---

# 12. Localisation

**Se traduisent :** libellés de colonne, textes de fusion, mentions `fond transparent` / `fond cuit`, boutons, **les noms de pays** et **les noms de famille de catégorie**.

**Ne se traduisent pas :** les noms de marque — ce sont des noms propres — ni les tags bruts.

Les noms de pays se traduisent à partir du code ISO, pas de la chaîne du mod : `JP` donne `Japon`, `Japan`, `Japón` selon la locale. C'est une raison de plus de stocker le code plutôt que le libellé.

Les familles de catégorie livrées avec l'application sont traduites ; une famille créée par l'utilisateur garde le nom qu'il lui donne, dans toutes les langues.

---

# 13. Hors périmètre

**Un catalogue de logos de marque embarqué** est exclu : ce sont des marques déposées, et les redistribuer est un risque que le produit n'a pas à prendre. Tous les logos viennent des mods de l'utilisateur ou de ses propres fichiers — y compris un logo qu'il est allé chercher en ligne et a choisi lui-même (§9.1), qui devient l'un d'eux. Les icônes de catégorie, elles, sont embarquées sans difficulté (§3.2), et les drapeaux viennent du jeu (§3.1).

**La normalisation des noms de modèle** — au-delà du retrait du préfixe de marque et de pack (GRILLE§3.4) — n'est pas couverte.

**Des familles pour les circuits.** Les circuits ont leurs catégories (§6.4), sans regroupement en familles : le pays suffit comme axe de parcours.

---

*Pit Box · spécification taxonomies · à lire avec les specs index, grille, règles et navigation*
