# Pit Box — consignes de travail

Gestionnaire de mods **Assetto Corsa** : remplace Mod Organizer 2 et pilote
Content Manager (CM) comme moteur de lancement. Application desktop Windows.

## Où sont les consignes

Ce fichier est relu à chaque session : il ne garde que ce qui vaut partout. Le
reste est chargé **à la demande**, par Claude Code, dès qu'un fichier des
chemins concernés est lu ou modifié (`paths:` en tête de chaque règle) :

| Fichier | Chargé avec | Contenu |
| --- | --- | --- |
| `.claude/rules/frontend.md` | `src/**` | réactivité `$effect`, zoom et `--vh`, défilement, `t()`, CSS scopé, `StorageKey`, `Map` sur `$state`, navigation, design system, Vitest, où va un fichier neuf |
| `.claude/rules/screens.md` | composants, coquille, routes | la carte des écrans |
| `.claude/rules/backend.md` | `src-tauri/**`, `.github/**` | arbre des modules, façades, `migrate()`, `off_window`, `AppHandle`, tables livrées, `Prefs`, junctions, tests Rust, banc Lua, CI |
| `.claude/rules/long-chantier.md` | Story Mode et ses coutures, `features.ts` | chantiers longs derrière un drapeau |
| `.claude/rules/docs.md` | `docs/**` | écrire une spec, les documents de `docs/` |
| `.claude/rules/tooling.md` | `scripts/**`, hook, `package.json` | `check-conventions` et ses règles, rapports, scripts de dépannage |

Après une compaction, une règle à chemins n'est rechargée qu'à la prochaine
lecture d'un fichier concerné. Le code cite encore « (CLAUDE.md, … ) » des
conventions qui vivent désormais dans ces règles : le tableau ci-dessus dit où.
**Les bugs réels qui ont fait naître chaque convention sont dans
`docs/PIEGES.md`** — à lire quand une règle paraît arbitraire, avant de la
contourner.

## Personne ne relit le code — c'est toi le relecteur

L'utilisateur lit les comptes rendus et teste l'app, mais n'ouvre presque
jamais un diff. La duplication, le fichier qui enfle, le nom devenu faux ne
sont attrapés par personne si ce n'est pas fait pendant l'écriture. **La
qualité du code passe avant la vitesse de livraison.**

### Refactoriser en écrivant, pas après

Quand le code à modifier est mal découpé pour accueillir le changement, on le
remet d'aplomb **d'abord**. Le critère est le risque, pas le goût :

- **Refactoring simple → le faire, sans demander.** Limité aux fichiers déjà
  touchés, sans changement de comportement, couvert par les tests ou le
  typage : extraire une fonction, factoriser une logique qui apparaît pour la
  troisième fois, renommer ce qui ment, descendre dans son module métier la
  logique qui grossit dans `commands/`, sortir d'un composant un bloc qui a sa
  propre raison de changer. **Dans un commit à part, avant le changement
  fonctionnel** : l'historique distingue « même comportement, autre forme » de
  « nouveau comportement ».
- **Refactoring complexe ou long → s'arrêter et demander**, dès qu'il traverse
  plusieurs domaines ; change la signature d'une commande Tauri ou le format
  d'un fichier persisté (`overlay.sqlite`, `ui_prefs.json`, `config.json`…) ;
  touche une zone des règles d'or (`activation.rs`, `deploy.rs`,
  `gamebackup.rs`, `maintenance.rs`) ; ou pèse plus lourd que le changement
  demandé. Présenter en quelques lignes : ce qui gêne, ce que ça toucherait, la
  taille (quelques minutes / une session / plusieurs), le risque, et trois
  issues — **maintenant**, **plus tard** (entrée dans `docs/CHANTIERS.md`),
  **jamais**. Sans réponse, faire la tâche par le chemin le plus propre sans lui.

Dans une zone des règles d'or, **les tests d'abord** : un test qui fige le
comportement actuel, vert avant de toucher quoi que ce soit. Sans filet, pas de
refactoring là — même petit.

### Signaler ce qu'on voit sans le traiter

Un refactoring repéré hors périmètre ne se fait pas en douce : il se
**signale**. Mérite au moins une mention :

- un fichier au-delà de ~1 500 lignes qu'on vient encore de faire grossir ;
- une fonction de plus de ~80 lignes, ou à plus de trois niveaux d'imbrication ;
- la même logique à trois endroits ;
- un paramètre booléen qui fait bifurquer toute une fonction ;
- un composant Svelte qui mêle plusieurs domaines ou plusieurs écrans ;
- un nom, un commentaire ou une doc devenus faux après le changement.

Les lignes `[code]` de `npm run check` en repèrent une partie ; le reste
demande de lire.

### Ne jamais affaiblir un contrôle pour le faire passer

Quand un test, clippy, `npm run check` ou la CI échoue, **on corrige le code,
pas le contrôle** : une porte verte qu'on a pliée ressemble exactement à une
porte verte qu'on a satisfaite. Aucun de ces gestes sans le dire explicitement
dans le compte rendu — quoi, où, et pourquoi c'est légitime :

- changer l'attendu d'un test existant, le supprimer, le marquer `#[ignore]`
  ou `.skip` ;
- `#[allow(clippy::…)]`, `#[allow(dead_code)]`, `// conventions: allow …`,
  `@ts-ignore`, `@ts-expect-error`, `any`, `as unknown as` ;
- ajouter une entrée au socle `scripts/refs-baseline.json` ;
- retirer une étape de `npm run verify`, de la CI ou du hook de commit.

Un attendu qui change parce que le comportement a **volontairement** changé est
légitime — et c'est justement ce qu'il faut dire : pour qui ne lit pas le diff,
c'est le seul signe qu'un comportement protégé a bougé.

### Chercher avant d'écrire

Avant d'écrire une fonction utilitaire, un composant, un type ou une commande,
**chercher s'il existe déjà**, par son nom probable et par ce qu'il fait : les
modules racine de `src/lib/`, `components/ui/`, `crate::testutil`, les
fabriques de test d'un module. Réutiliser ou étendre ; un deuxième exemplaire
presque identique est un refactoring à signaler.

### Rester dans le périmètre

Faire ce qui est demandé, pas davantage. Un bug ou une amélioration repérés en
passant **se signalent** (compte rendu, ou tâche à part) — jamais corrigés en
douce : un changement que personne ne voit est un changement que personne n'a
validé. Seule exception, le refactoring simple, dans son propre commit.

### Les données des utilisateurs survivent aux mises à jour

`overlay.sqlite`, `config.json`, `ui_prefs.json` et les autres fichiers
d'`app_config_dir` ont été écrits par une version antérieure, chez de vrais
utilisateurs :

- **un ajout** (colonne, champ JSON) prend une valeur par défaut, passe par un
  `ALTER` idempotent dans `migrate()` ou par `#[serde(default)]`, et l'ancien
  fichier se relit sans erreur ;
- **une suppression, un renommage ou un changement de sens** se demande avant
  d'être fait — jamais de `DROP`, jamais de colonne renommée en place ;
- dans les deux cas, un test charge l'ancien format et vérifie ce qu'on en lit.

### Relire son diff avant de commiter

Avant chaque commit, relire `git diff --staged` **en entier**, comme un
relecteur qui ne connaît pas la conversation : code mort, `dbg!`/`console.log`
oubliés, commentaire ou doc devenus faux, chaîne visible en dur, fichier
touché par erreur. Vaut pour tout commit, même d'une ligne.

### Branches, vérification et revues : chaque contrôle à son moment

`npm run verify` dure plusieurs minutes et une revue coûte cher ; c'est `main`
qui doit rester vert.

- **Branches** : une par session (le worktree `claude/…`), que plusieurs
  petits fixes liés peuvent partager. Elle vit quelques jours ; un chantier
  long vit sur `main` derrière un drapeau. Un commit par geste, le refactoring
  dans le sien.
- **À chaque commit** : les tests du module touché (`cargo test <module>`, ou
  le `*.test.ts` concerné) et `npm run check`, que le hook lance de lui-même.
  Pas de `verify`.
- **Dans une zone des règles d'or** : le test d'abord, et `/code-review`
  **avant le commit** — une erreur là détruit des fichiers de jeu.
- **Avant de merger dans `main`, dans cet ordre** : (1) **les revues**, une
  seule fois, sur le diff complet `main...HEAD` (les interactions entre commits
  ne se voient que dans l'ensemble) — `/ponytail-review` seul pour une branche
  de petits fixes ; `/code-review` puis `/ponytail-review` pour une
  fonctionnalité ou une zone des règles d'or ; (2) **les corrections** ;
  (3) **`npm run verify`**, en dernier, vert obligatoire.

### Le compte rendu : la seule fenêtre sur le code

Le compte rendu de fin de tâche est tout ce que l'utilisateur lira du travail.
Forme fixe, pour que « tests verts » et « vu fonctionner à l'écran » ne se
confondent jamais :

- **Fait** — ce qui change pour qui utilise l'app, en une ou deux phrases.
- **Vérifié** — comment, précisément : quels tests, `npm run verify` vert ou
  non, app lancée et écran regardé ou non. « Ça compile » n'est pas « ça
  marche ».
- **Pas vérifié** — ce qui ne l'a pas été, et pourquoi.
- **Décidé à ta place** — les choix non triviaux faits sans demander (valeur
  par défaut, cas limite, libellé). Un tel choix qui fixe un **comportement**
  est aussi écrit dans la spec du domaine, dans le même commit ; seul un détail
  d'implémentation peut ne vivre que dans `docs/CHANTIERS.md`.
- **Refactoring** — ce qui a été refactorisé en passant (et dans quel commit),
  ce qui a été repéré sans être traité, chaque point avec sa taille et le
  risque à le laisser.

Une rubrique vide s'écrit « rien » : son absence ne dirait pas si la question
a été posée.

### L'outillage qui tient ces règles

- **`[code]` dans `npm run check`** (`scripts/report-code.mjs`) : les fichiers
  les plus lourds, ceux de plus de 1 500 lignes qui grossissent encore sur la
  branche, les fonctions Rust de plus de 80 lignes dans les fichiers touchés.
  **Un rapport, pas une porte** ; ses seuils sont ceux de « Signaler »
  ci-dessus, l'un ne bouge pas sans l'autre.
- **Le hook de commit** (`.claude/settings.json` →
  `scripts/hook-precommit-check.mjs`) : tout `git commit` passé par Bash ou
  PowerShell lance d'abord `npm run check` (~15 s) ; un échec **bloque** le
  commit. En cas de succès, les lignes `[code]` reviennent en contexte : c'est
  le moment d'écrire la rubrique Refactoring.
- **`scripts/check-conventions.mjs`** vérifie onze conventions de ce fichier et
  des règles (détail dans `.claude/rules/tooling.md`). Une exception légitime :
  `// conventions: allow <règle>` sur la ligne ou juste au-dessus — rare, et
  dite dans le compte rendu.

### Revue de refactoring

Cadencée par l'activité, pas par le calendrier : au-delà de 50 commits depuis
la dernière, `npm run check` affiche `[code] refactoring review due`. Alors :
finir la tâche en cours, puis **demander** en fin de compte rendu si on fait la
revue maintenant — jamais d'office.

- **Oui** : relire les fichiers les plus lourds et ceux qui ont le plus bougé
  (`git log --stat refs/pitbox/refactoring-review..HEAD`), et rendre 3 à 5
  refactorings classés par bénéfice sur risque, chacun avec sa taille, sans
  rien modifier : l'utilisateur choisit, ce qu'il reporte va dans
  `docs/CHANTIERS.md`. **La revue mesure aussi le démarrage** :
  `npm run bench:startup`, Pit Box fermé (l'app de dev comprise) et laissé sur
  Voitures ; le banc compare à la mesure précédente. Une régression nette — les
  cartes à l'écran plus lentes d'au moins 10 % à nombre de cartes égal — entre
  dans les points rendus, avec l'étape qui l'explique ; une bibliothèque qui a
  grossi se dit à part.
- **Non** : rien de plus.

Dans les deux cas, `npm run review:done` remet le compteur à zéro (référence
git locale `refs/pitbox/refactoring-review`, partagée par les worktrees,
jamais poussée ; créée au premier appel sur un clone neuf).

## Langues — à ne pas confondre

L'application a vocation à être **publique et open source** :

| Quoi | Langue |
| --- | --- |
| **Code : identifiants, commentaires, doc-comments, noms de tests, messages d'erreur techniques** | **anglais** |
| Échanges avec l'utilisateur, `docs/`, messages de commit | français |
| Chaînes visibles par l'utilisateur | ni l'un ni l'autre en dur → **i18n** (six locales, `fr` + `en` en référence) |

**Tout code nouveau ou modifié s'écrit en anglais.** L'existant, encore
largement en français, se traduit au fil de l'eau sur ce qu'on touche
réellement — pas de traduction spontanée de fichiers qu'on n'a pas besoin de
modifier.

Aucune chaîne visible en dur dans un composant : `t("clé")`, et la clé ajoutée
**dans `fr.json` et `en.json`**, jamais une seule des deux. `en.json` définit
les clés, `fr.json` le suit exactement. `it`, `de`, `es`, `pt` sont des
traductions : une clé qui y manque retombe sur l'anglais, les traduire est un
bonus. `scripts/check-locales.mjs` **échoue** sur une clé inconnue, une clé
manquante en `fr`, ou une **variable d'interpolation perdue ou inventée**
(`{count}`, `{name}`…).

**Le jargon Assetto Corsa ne se traduit pas** : *skin*, *layout*, *pack*,
*showroom*, *hardlink*, *junction*, *hotlap* restent en anglais partout.

**Un libellé d'écran n'explique jamais son propre fonctionnement** (pas de
« 1 clic = layout de session ») : si l'interaction n'est pas claire par
elle-même (bouton, état visuel, tooltip), c'est ça qu'il faut corriger. Un
décompte (`{n}`) ou un badge d'état restent bienvenus dans le complément d'un
bandeau (`.blk-n`) ; un mode d'emploi, non.

**Les erreurs backend destinées à l'utilisateur sont des clés, pas des
phrases** : `ok_or(crate::errors::AC_NOT_CONFIGURED)?` (constante =
`"errors.acNotConfigured"`), résolue côté front par `errorText(e)` de
`$lib/errors`. Toute nouvelle erreur user-facing ajoute sa constante dans
`errors.rs` **et** sa clé dans les deux locales. Les détails techniques (E/S,
SQLite, 7-Zip) gardent leur message brut.

**Un `let _ = ...` sur une opération qui peut échouer s'accompagne d'un
`log::warn!`.** *Best-effort* ne veut pas dire « sans trace » : sur une
install packagée il n'y a pas de console, et le journal fichier
(`tauri-plugin-log`, niveau Warn, `%APPDATA%\com.pitbox.app\logs\`, configuré
dans `lib.rs`) est ce qui rend un bug rapporté diagnosticable.

## Stack

| Couche | Techno |
| --- | --- |
| Backend | Rust 2021, Tauri v2 (`src-tauri/`, workspace Cargo), SQLite via `rusqlite` (bundled) |
| Frontend | SvelteKit SPA (adapter-static) + **Svelte 5 runes** + TypeScript + Vite 6 |
| Cible | Windows uniquement (junctions, hardlinks, chemins `D:\…`) |

**Svelte 5 runes, pas Svelte 4.** Shell : PowerShell (Bash reste disponible
pour les scripts POSIX). Jamais d'élévation admin — l'app fonctionne en
utilisateur standard.

## Règles d'or (non négociables)

1. **Le `ui_*.json` d'un mod est en lecture seule.** Jamais réécrit, jamais
   « corrigé ». Toutes les métadonnées vivent dans la base d'overlay
   (`app_config_dir/overlay.sqlite`).
2. **Avant toute suppression dans `content/`, vérifier junction/hardlink vs
   vrai dossier.** Effacer un vrai dossier du jeu est irréversible. **Le
   garde-fou n'est pas au même endroit partout** : `activation.rs`, `apps.rs`
   et `maintenance::remove_orphan` appellent
   `remove_junction`/`deploy::remove_deployment`, qui refusent d'eux-mêmes ce
   qu'ils ne reconnaissent pas ; `maintenance::delete_broken` est le seul à
   supprimer directement (`std::fs::remove_dir`), protégé par le seul `if
   is_junction(…) … else if is_deployed(…)` qui l'entoure. Le simplifier en
   `remove_dir_all` est à un geste — aucun test d'`activation.rs` ne le
   verrait, d'où `delete_broken_never_touches_an_unmanaged_folder_in_content`.
3. **Jamais un fichier retiré de l'intérieur du dossier du mod** — le dossier
   que l'auteur a conçu pour être posé dans `content/` (`rss_gtm_lanzo_v8/`),
   pas l'archive qui l'entoure. Tout ce qui est **dedans**, à toute profondeur,
   se copie en bibliothèque intégralement ; l'extraction des annexes (§4.5.1)
   ne s'applique **qu'à ce qui est à côté**. Le classement se fonde sur
   l'appartenance au mod, jamais sur l'extension ou la profondeur (bug réel :
   23 mods amputés, `docs/PIEGES.md`). Une annexe détectée dedans peut être
   **signalée**, jamais déplacée. `scripts/audit-resources.ps1` audite et
   répare.
4. **CM est maître de `race.ini`.** On pilote des presets via `acmanager://`,
   on n'écrit pas les fichiers du jeu à la main.
5. **Aucun fichier du jeu altéré durablement.** Un mod peut remplacer un
   fichier d'AC, jamais sans filet : l'original est sauvegardé avant écriture,
   restauré dès que plus aucun mod ne le réclame, et un balayage au démarrage
   rattrape les fermetures anormales. Tout passe par `gamebackup.rs` (§4.5.4),
   jamais d'écriture directe dans le dossier du jeu. Un fichier qu'on n'a pas
   posé ne se supprime pas, et un exemplaire plus ancien ne déloge pas ce qui
   tourne déjà (arbitrage par date, §4.5.4). Seule exception : un fichier
   propre à Pit Box, à nom réservé et marqué comme sien, qui ne remplace rien —
   aujourd'hui le seul plan de session de Pure (`weather/pure_session.rs`,
   METEO§4.2). Ne pas confondre avec la règle n°2, qui porte sur les
   **dossiers** de `content/`.
6. **Jamais `localStorage` pour un réglage qui doit survivre à un
   redémarrage** : WebView2 ne le garantit pas sur disque. Le remède : un petit
   fichier JSON dans `app_config_dir`, écrit côté Rust en `std::fs::write`
   **synchrone** (la commande ne rend la main qu'une fois sur disque), jamais
   dans SQLite — patron : `session_state.rs`/`saved_sessions.rs`/
   `library_columns.rs` (objet entier réécrit, `serde_json::Value`, schéma au
   frontend). Pour un réglage qui ne mérite pas son fichier,
   `ui_prefs.json` via `src/lib/uiPrefs.svelte.ts` (`getUiPref`/`setUiPref`) ;
   une lecture qui doit rester synchrone passe par `peekUiPref` (exemple :
   `preferred.ts`). **Une écriture ne se rate jamais en silence** : `invokeSafe`
   (délai puis valeur par défaut) est pour les *lectures* ; une écriture part
   sans délai, son échec est réessayé puis journalisé, et la file d'écritures
   a un `catch` (sinon une promesse rejetée gèle toutes les suivantes).
   `localStorage` n'est acceptable que pour un état purement transitoire,
   jamais relu après redémarrage — dans le doute, c'est un fichier Rust.

## Le dépôt est public

**Un secret poussé est un secret brûlé** : il reste dans l'historique et il est
déjà copié ailleurs ; un jeton exposé se **révoque**. Jamais de clé, de jeton,
de mot de passe ni de certificat dans un fichier du dépôt, **même le temps d'un
essai** : variable d'environnement ou secrets GitHub (comme `SIGN_COMMAND`,
`docs/windows-code-signing.md`). `npm run check` refuse un jeton reconnaissable
(`ghp_`, `sk-ant-`, `AKIA`…), une affectation au nom secret et à valeur longue,
un fichier au nom de secret (`.pem`, `.pfx`, `.env`) — **il ne voit pas tout**.
Rien de personnel non plus (chemins de la machine, adresses, captures d'autre
chose que l'app), et rien d'une histoire de Story Mode (`docs/story/private/`,
hors dépôt). Le dépôt, historique compris, en est indemne aujourd'hui.

## Structure du projet

`src-tauri/src/` : un module par domaine, `commands/` pour les façades Tauri,
`overlay/` pour la base SQLite ; `src-tauri/crates/` : les crates pures
(aperçu 3D, catalogue, météo, championnats, Story). `src/lib/` et
`src/lib/components/` : **les mêmes noms de domaine**, ceux de la carte des
écrans. `docs/` : la documentation (`docs/README.md` en est l'index).
`scripts/` : l'outillage, hors application. Le détail : les règles de
`.claude/rules/`.

**Ajouter une fonctionnalité backend = 3 endroits** : la fonction dans son
module métier, la façade dans `commands/<domaine>.rs` **et** son inscription
dans `invoke_handler![…]` de `lib.rs`, puis le binding typé côté front. Une
façade ne fait que charger la config, prendre le verrou SQLite et déléguer.

## Chantiers longs derrière un drapeau

Un chantier de plusieurs mois (le premier : **Story Mode**, `docs/story/`) ne
vit pas sur une branche mais **sur `main`, éteint**, dans un domaine à lui, que
l'app n'importe que par des coutures listées. Ses règles complètes sont dans
`.claude/rules/long-chantier.md` : à lire avant d'y toucher **ou d'en ouvrir un
nouveau**.

## Chantiers en cours

**Tout vit dans `docs/CHANTIERS.md`** : son index en tête (une ligne par
chantier : où il en est, où lire), puis l'avancement, les écarts assumés et
les pièges déjà payés. C'est là qu'on regarde pour savoir quoi faire ensuite.
Une entrée se retire **des deux endroits** (l'index et le détail) dès qu'elle
est faite.

## Documentation

**Une spec dit ce que fait l'app, pas comment.** Elle porte le comportement et
les règles qu'il faut connaître pour modifier l'app sans la casser — une phrase
par règle, le pourquoi seulement quand il ne se devine pas. Le test d'une
phrase : **en a-t-on besoin pour savoir si un comportement est un bug ?**

| Quoi | Où |
| --- | --- |
| Comportement et règles | la spec (`docs/SPEC.md`, la source de vérité, ou celle du domaine) |
| Les cas précis, un par test, nommé en phrase | les tests |
| Le comment, les pièges déjà payés | les commentaires du code, `docs/PIEGES.md` |
| Historique, reste à faire, choix d'implémentation | `docs/CHANTIERS.md` |
| Un format de fichier complet | un exemple vivant et testé, pas une liste de clés |

**Un renvoi `§` dit de quel document il parle** : `§4.5` nu = `SPEC.md`, une
**étiquette** pour les autres (`SESSION§3.2`, `GRILLE§5.3`, `METEO§`, `CHAMP§`,
`DISC§`…). La liste fait foi dans `scripts/check-refs.mjs`, reprise dans
`docs/README.md`. `npm run check` **échoue** sur le moindre renvoi sans cible,
dans le code comme dans `docs/` (où un `§` nu vaut d'abord le document
lui-même). **On ne grossit pas le socle** (`scripts/refs-baseline.json`, vide)
**pour faire taire une erreur** : il ne sert qu'à geler une refonte qui en
casse trente d'un coup (`node scripts/check-refs.mjs --update`), puis se vide.

Le reste — garder une spec lisible, le poids de la documentation, la liste des
documents — est dans `.claude/rules/docs.md`.

## Fin de tâche — dans cet ordre

1. **Mettre à jour la spec** (`docs/SPEC.md` ou celle du domaine) dès qu'une
   évolution change le comportement de l'app ; une simple correction de bug ne
   s'y écrit pas. **Les règles choisies sans demander y vont aussi**, au niveau
   de la règle : une règle qui n'est que dans le journal ou un compte rendu ne
   peut plus être relue ni contestée. Si le travail avance un chantier,
   **`docs/CHANTIERS.md` dans la foulée**, et son entrée se retire quand il est
   fini, du détail comme de l'index. Le SPEC dit ce que l'app fait, le journal
   ce qu'on a appris en le construisant.
2. **Vérifier**, à la mesure du moment : en cours de branche, les tests du
   module touché ; **avant un merge dans `main`**, après les revues,
   `npm run verify` (types, locales, version, build front, `cargo fmt
   --check`, clippy, tests — les portes de la CI, dans l'ordre qui les
   satisfait). `npm run check` à 0 erreur **et 0 warning**, **clippy à 0
   warning**. L'empaquetage de l'installateur n'a pas d'équivalent local : le
   tag d'une release ne se pousse qu'après le vert de la CI (README,
   « Releasing »).
3. **Commiter** — message en français, court et descriptif, sans préfixe
   imposé. Le `push` n'est pas automatique : le demander.
4. **Démarrer l'application** via la configuration `tauri (app desktop)` de
   `.claude/launch.json` (`npm run tauri dev`).
5. **Rendre compte** dans la forme fixe ci-dessus, rubrique Refactoring
   comprise.

## Vérification : l'aperçu navigateur ne prouve rien

Le serveur Vite seul rend les pages, mais **`invoke` n'existe pas hors de
Tauri** : les écrans restent vides. Une capture du navigateur ne vaut pas
vérification ; lancer la vraie app Tauri, ou le dire franchement.

## Style et tests

**Commentaires** denses, qui expliquent le *pourquoi* — surtout les contraintes
découvertes empiriquement (« sans cette clé, écran noir en test réel »). Un
commentaire qui paraphrase le code est inutile ; un commentaire qui évite de
refaire une erreur vaut de l'or. Référencer la section du SPEC (`§4.5.3`).

**Dépendances** : ne pas en ajouter à la légère, retirer celles qui ne servent
plus.

**Tests** : un test = une règle, nommé en phrase ; **un bug corrigé devient un
test** ; les assertions portent un message. Côté Rust, en module, sur un vrai
système de fichiers ; côté front, Vitest sur la logique pure seulement — le
détail est dans les règles `backend.md` et `frontend.md`. Les tests actuels
passent tous : ne pas en casser un sans le dire.
