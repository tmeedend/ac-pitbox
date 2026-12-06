# Pit Box — le fichier `.pitbox`

*Un fichier qui dit exactement ce qu'il contient : un championnat, un règlement,
un plan météo, une grille, une session, un profil, un preset de vignettes, les
règles de classement, des mods, ou la bibliothèque entière. Il sert à partager
quelque chose avec quelqu'un d'autre, ou à le mettre de côté.*

> **Étiquette de renvoi : `PITBOX§`.** Code : `src-tauri/src/share/` (le
> conteneur, l'aiguillage `land.rs` et les mods `mods.rs`), chaque type chez
> son domaine (`championship/share.rs`, `rules_share.rs`, `saved_grids.rs`,
> `sessionpreset.rs`, `profiles.rs`, `thumb_presets.rs`, `transfer/` pour la
> bibliothèque), `src/lib/share/`, `ExportDialog.svelte`, `ShareImport.svelte`.
>
> **Livré (2026-12-06)** : tous les types de §5, en export et en import. Les
> championnats et règlements restant cachés dans les builds livrés, ils ne se
> voient que sous `tauri dev`.

---

## 1. Objet

Un `.pitbox` porte **un ou plusieurs éléments**, chacun d'un **type**, et un
**manifeste** qui les liste. Le même fichier porte un championnat et ce dont il
a besoin pour fonctionner ailleurs (son règlement, ses plans météo, et les mods
que l'utilisateur accepte d'y joindre), et chaque élément reste importable pour
lui-même : un règlement exporté seul est un fichier d'un élément.

**La bibliothèque est un élément comme les autres**, mais toujours **seule dans
son fichier** : son parcours, ses parties et ses arbitrages sont ceux
d'`EXPORT§`. L'import la reconnaît au manifeste et lui ouvre son dialogue.

---

## 2. Le manifeste

`pitbox.json`, à la racine du zip :

```json
{
  "format": 1,
  "app_version": "0.14.0",
  "exported_at": "2026-12-06T10:00:00Z",
  "items": [
    { "kind": "championship", "id": "ch-…", "name": "F1 1991", "version": 1,
      "path": "items/championship-ch-…/",
      "requires": {
        "cars":     [{ "id": "rss_formula_90", "skins": ["senna"] }],
        "tracks":   [{ "id": "spa", "layout": "gp" }],
        "rulesets": ["builtin-…"],
        "items":    [{ "kind": "ruleset", "id": "rs-…" }] } },
    { "kind": "ruleset", "id": "rs-…", "name": "Mon barème", "version": 1,
      "path": "items/ruleset-rs-…/" },
    { "kind": "car", "id": "rss_formula_90", "name": "Formula 90", "version": 1,
      "path": "items/car-rss_formula_90/" }
  ]
}
```

- **`kind`** : `library`, `championship`, `ruleset`, `weather_plan`, `rules`,
  `grid`, `session`, `profile`, `thumb_preset`, `car`, `track`.
- **`requires`** dit ce qu'il faut à l'élément pour fonctionner : les voitures
  (et leurs skins) et les circuits (et leurs layouts), **déclarés, qu'ils
  voyagent ou non** ; les règlements livrés, par leur id, que tout Pit Box
  possède ; les autres éléments du même fichier.
- **`app_version`** dit quel Pit Box l'a écrit, sans rien décider : ce sont
  les numéros de version de §3 qui décident.

---

## 3. Un élément, un dossier

Chaque élément a son dossier, `items/<type>-<id>/`, qui contient
**`item.json`** — l'objet tel que Pit Box le connaît — et ses fichiers à lui
(l'image d'une saison, les logos de ses écuries, le dossier d'un mod). Le nom
du dossier vient de l'id, réduit à `[A-Za-z0-9_-]`.

**Deux numéros de version** : `format` est celui du conteneur, et ne bouge que
si un Pit Box plus ancien ne pouvait plus lire le zip lui-même ; `version`,
par élément, est celui de son `item.json`, et évolue au rythme de son type.

Un fichier s'écrit à côté de son nom puis se renomme : un export interrompu ne
laisse jamais un demi-fichier sous le nom choisi.

---

## 4. Refus

Un fichier est **refusé entier, avant toute écriture**, quand :

- ce n'est pas un zip, ou il n'a pas de `pitbox.json` ;
- son `format`, un type d'élément ou une `version` d'élément sont inconnus ou
  plus récents que ce que l'app sait lire — le message dit de mettre Pit Box à
  jour ;
- le dossier d'un élément n'a pas la forme de §3, ou l'id d'un mod n'est pas un
  nom de dossier : Pit Box ne l'a pas écrit.

Jamais d'import à moitié. Un fichier qui contient des championnats ou des
règlements est refusé, avec la raison, par un build où ils sont cachés.

---

## 5. Les types

### 5.1 Championnat

Exporté depuis l'écran d'une saison (« Exporter… »). Il part avec :

- sa définition entière (manches, séances, engagés, réglages), son image, ses
  sources proposées (`MCP§8`), les écuries qu'il engage et leurs logos ;
- sa musique en indices, jamais en chemins (`CHAMP§12`) ;
- **ses résultats et pénalités seulement si on le demande** : une saison en
  cours demande « Avec les résultats », décoché par défaut. Sans eux, elle
  part **en brouillon**, une saison à jouer ; un brouillon ne pose pas la
  question. Les résultats perdent toujours leur lien avec l'historique de la
  machine d'origine ;
- comme **éléments à part entière** du même fichier : le règlement de
  l'utilisateur qu'il utilise et les plans météo Pit Box qu'il nomme. Un
  règlement livré n'est que cité ; un plan Pure reste un fichier de Pure.

### 5.2 Règlement

Exporté seul depuis l'écran Règlements, pour un règlement de l'utilisateur ;
un règlement livré ne s'exporte pas, tout Pit Box l'a déjà. À l'arrivée il est
toujours un règlement de l'utilisateur, jamais un règlement livré.

### 5.3 Plan météo

Exporté depuis l'éditeur de plans, **tel qu'il est enregistré** ; un plan Pure
ne s'exporte pas. Il part aussi avec un championnat qui le nomme (§5.1).

### 5.4 Règles de classement

Les décisions de l'utilisateur sur les règles (`REGLES§9`), un élément par
fichier, exporté et importé depuis Classement › Règles. À l'arrivée elles ne
remplacent rien : elles **se fusionnent** à celles d'ici, qui gardent leurs
propres décisions, puis la bibliothèque est réappliquée.

### 5.5 Grille enregistrée

Exportée depuis la liste des grilles de l'écran de session. Ses voitures sont
ses exigences ; qui l'a proposée (`MCP§9`) reste sur la machine d'origine. Une
grille est connue **par son nom**.

### 5.6 Session enregistrée

Exportée depuis la liste des sessions, pour une session de Pit Box ; un preset
écrit par Content Manager reste à Content Manager. Le preset part entier, sans
les chemins de la machine ; la voiture, les adversaires et le circuit sont ses
exigences. Elle arrive dans le dossier `Pit Box\` des presets de Content
Manager et y est connue **par son nom**.

### 5.7 Profil

Exporté depuis Fichiers › Profils. Il part comme une liste d'identifiants
(mods, autres mods, apps) : une version appartient à une machine, donc un
profil prend à l'arrivée **la version active** de chaque mod. Un mod que la
bibliothèque d'arrivée n'a pas est laissé de côté, et le profil se compare sur
ce qu'il contiendrait ici.

### 5.8 Preset de vignettes

Exporté depuis Réglages › Vignettes, pour un preset de l'utilisateur **tel qu'il
est enregistré** : des modifications non enregistrées attendent de l'être. Un
preset embarqué ne s'exporte pas.

### 5.9 Voiture et circuit

Un mod peut **voyager avec** ce qui l'utilise. Le dialogue d'export liste les
mods qu'exige l'élément ; chacun se coche à part, **décoché par défaut**, et
cocher demande que l'utilisateur affirme avoir le droit de les partager. Ne se
proposent que les mods qui peuvent partir :

- **jamais un mod protégé** : un modèle chiffré (son en-tête n'est pas celui du
  format) dit que son auteur ne l'a pas voulu transmissible ;
- jamais un mod sans ses fichiers (en vitrine, ou absent).

Le mod part comme le dossier de sa version active, entier. À l'arrivée, **un
mod que la bibliothèque a déjà n'est jamais remplacé**, quelle que soit sa
version : il est « déjà là ». Un mod qu'elle n'a pas est extrait dans un dossier
d'attente de Pit Box puis passe par **l'import ordinaire**, celui d'un dossier déposé, qui le déplace
dans la bibliothèque avec ses règles, son rapport et ses arbitrages. Ce qui
reste en attente (un import refusé) est effacé au démarrage suivant. Si un
autre import tournait, le dialogue le dit, et réimporter le fichier suffit.

Un mod seul ne s'exporte pas en `.pitbox` : sa fiche a déjà son export en
archive autonome (§10), qui embarque ses dépendances et s'importe partout.

### 5.10 Bibliothèque

Voir `EXPORT§` : seule dans son fichier, sous `items/library-main/`.

---

## 6. À l'import : rien n'est jamais remplacé

Pour chaque élément, selon son id (son nom pour une grille ou une session) :

| Ici | Ce qui se passe |
| --- | --- |
| absent | il est **ajouté**, avec son id |
| présent et **identique** | **rien** : il est « déjà là » — réimporter le même fichier ne double rien |
| présent et **différent** | il arrive **en copie** : nouvel id, nom suivi d'un numéro (« Saison (2) ») |

Les règles de classement font exception, puisqu'il n'y en a qu'un jeu par
machine : elles se fusionnent (§5.4).

- Les **références internes au fichier suivent la copie** : un championnat dont
  le règlement est arrivé en copie utilise la copie. Une copie de règlement ou
  de plan rend donc aussi le championnat différent, qui arrive en copie à son
  tour : l'élément d'ici n'est jamais touché.
- Une **saison copiée reste la même saison** : son état, ses tirages météo, et
  ses résultats et pénalités, reportés sur ses nouvelles manches et ses
  nouveaux engagés.
- Pour comparer, la saison d'ici est lue comme elle partirait, avec ou sans
  ses résultats selon ce que porte le fichier.
- Une **écurie** se compare de même (nom, couleur, logo) ; différente, elle
  arrive en copie.
- **Tout est lu et vérifié avant la première écriture.** Les championnats,
  règlements et plans arrivent ensemble ou pas du tout : la base dans une
  transaction, et les plans météo écrits avant elle sont retirés si elle
  échoue. Les mods s'extraient **en dernier** : un import qui échoue avant
  n'en laisse aucun en attente.

---

## 7. Où

- **Exporter** : « Exporter… » sur l'écran d'une saison, sur la fiche d'un
  règlement de l'utilisateur, dans l'éditeur de plans météo, sur chaque profil,
  sur le preset de vignettes choisi, et sur chaque ligne des listes de grilles
  et de sessions. Classement › Règles exporte les règles. Le dialogue
  d'export ne s'ouvre que s'il a quelque chose à demander (les résultats d'une
  saison, des mods à joindre) ; sinon on passe directement au choix du
  fichier. Nom proposé : celui de l'élément.
- **Importer** : un `.pitbox` **déposé n'importe où** dans la fenêtre, et les
  boutons « Importer… » de la liste des championnats (qui prend aussi les
  `.champ` de Content Manager), de l'écran Règlements et de Fichiers ›
  Profils. Le manifeste aiguille : la bibliothèque ouvre son dialogue
  (`EXPORT§7.3`), un fichier d'éléments le sien, qui montre les éléments, les
  mods qu'ils demandent et ceux qu'il porte, puis, après « Importer », ce
  qu'est devenu chacun (ajouté, déjà là, ajouté en copie, fusionné).

---

## 8. Hors périmètre

- **Remplacer** un élément d'ici par la version du fichier (une correction
  renvoyée par son auteur) : aujourd'hui elle arrive en copie.
- **Les autres mods** (apps, autres mods, couches) comme éléments : un profil
  les nomme sans les porter.
