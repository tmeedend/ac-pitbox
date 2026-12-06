# Pit Box — le fichier `.pitbox` d'éléments

*Un fichier qui dit exactement ce qu'il contient : un championnat, un règlement,
un plan météo, et plus tard des mods, un profil, une grille… Il sert à partager
un élément avec quelqu'un d'autre, ou à le mettre de côté.*

> **Étiquette de renvoi : `PITBOX§`.** Code : `src-tauri/src/share/` (le
> conteneur), `src-tauri/src/championship/share.rs` (les trois types
> d'aujourd'hui), `src/lib/share/`, `ShareImport.svelte`.
>
> **Premier lot livré (2026-12-06)** : championnat et règlement, en export et en
> import. Les championnats restant cachés dans les builds livrés, il ne se voit
> que sous `tauri dev`.

---

## 1. Objet

Un `.pitbox` porte **un ou plusieurs éléments**, chacun d'un **type**, et un
**manifeste** qui les liste. Le même fichier porte un championnat et ce dont il
a besoin pour fonctionner ailleurs (son règlement, ses plans météo), et chaque
élément reste importable pour lui-même : un règlement exporté seul est un
fichier d'un élément.

L'**archive de bibliothèque** (`EXPORT§`) est aussi un `.pitbox`, mais avec son
propre manifeste (`pitbox-export.json`) et son propre parcours. Les deux se
distinguent au manifeste (§7) ; les archives de bibliothèque déjà produites
restent lisibles telles quelles. Le jour venu, la bibliothèque pourra devenir
un type d'élément de plus.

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
      "path": "items/ruleset-rs-…/" }
  ]
}
```

- **`kind`** : `championship`, `ruleset`, `weather_plan` aujourd'hui.
- **`requires`** dit ce qu'il faut à l'élément pour fonctionner : les voitures
  (et leurs skins) et les circuits (et leurs layouts), **déclarés et jamais
  embarqués** dans ce lot ; les règlements livrés, par leur id, que tout Pit
  Box possède ; les autres éléments du même fichier.
- **`app_version`** dit quel Pit Box l'a écrit, sans rien décider : ce sont
  les numéros de version de §3 qui décident.

---

## 3. Un élément, un dossier

Chaque élément a son dossier, `items/<type>-<id>/`, qui contient
**`item.json`** — l'objet tel que Pit Box le connaît — et ses fichiers à lui
(l'image d'une saison, les logos de ses écuries). Le nom du dossier vient de
l'id, réduit à `[A-Za-z0-9_-]`.

**Deux numéros de version** : `format` est celui du conteneur, et ne bouge que
si un Pit Box plus ancien ne pouvait plus lire le zip lui-même ; `version`,
par élément, est celui de son `item.json`, et évolue au rythme de son type.

---

## 4. Refus

Un fichier est **refusé entier, avant toute écriture**, quand :

- ce n'est pas un zip, ou il n'a ni `pitbox.json` ni `pitbox-export.json` ;
- son `format`, un type d'élément ou une `version` d'élément sont inconnus ou
  plus récents que ce que l'app sait lire — le message dit de mettre Pit Box à
  jour ;
- le dossier d'un élément n'a pas la forme de §3 : Pit Box ne l'a pas écrit.

Jamais d'import à moitié. Un fichier qui contient des championnats est refusé,
avec la raison, par un build où ils sont cachés.

---

## 5. Les types d'aujourd'hui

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

Seulement comme dépendance d'un championnat dans ce lot.

---

## 6. À l'import : rien n'est jamais remplacé

Pour chaque élément, selon son id :

| Ici | Ce qui se passe |
| --- | --- |
| absent | il est **ajouté**, avec son id |
| présent et **identique** | **rien** : il est « déjà là » — réimporter le même fichier ne double rien |
| présent et **différent** | il arrive **en copie** : nouvel id, nom suivi d'un numéro (« Saison (2) ») |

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
- L'import est **tout ou rien** : la base dans une transaction, et les plans
  météo écrits avant elle sont retirés si elle échoue.

---

## 7. Où

- **Exporter** : « Exporter… » sur l'écran d'une saison, et sur la fiche d'un
  règlement de l'utilisateur (écran Règlements). Nom proposé : celui de
  l'élément.
- **Importer** : un `.pitbox` **déposé n'importe où** dans la fenêtre, le
  bouton « Importer… » de la liste des championnats (qui prend aussi les
  `.champ` de Content Manager) et celui de l'écran Règlements. Le manifeste
  aiguille : l'archive de bibliothèque ouvre son dialogue (`EXPORT§7.3`), un
  fichier d'éléments le sien, qui montre les éléments et les mods qu'ils
  demandent, puis, après « Importer », ce qu'est devenu chacun (ajouté, déjà
  là, ajouté en copie).

---

## 8. Hors périmètre de ce lot

- **Les mods embarqués** : un championnat déclare ses voitures et circuits,
  sans les porter. Le format le permet (un type `car`, `track`), sur le
  modèle des paquets de Story Mode.
- **Les autres types** : profil, grille enregistrée, preset de vignettes, plan
  météo seul, et la bibliothèque elle-même.
- **Remplacer** un élément d'ici par la version du fichier (une correction
  renvoyée par son auteur) : aujourd'hui elle arrive en copie.
