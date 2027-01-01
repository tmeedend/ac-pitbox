---
paths:
  - "src/**"
---

# Front — conventions qui ne se devinent pas

Chargé à la demande dès qu'un fichier de `src/` est lu ou modifié. Complète
`CLAUDE.md` (règles d'or, i18n, compte rendu), ne le remplace pas. Les récits
des bugs qui ont fait naître ces règles sont dans `docs/PIEGES.md`.

Svelte 5 runes uniquement : `$state` / `$derived` / `$props` / `$effect`. Pas
de `export let`, pas de stores `writable` pour l'état local, pas de `$:`.

## Réactivité

- **Lire une préférence dans le corps d'un `$effect` abonne cet effet à
  *toutes* les préférences.** `peekUiPref` (donc `getPreferredSkin`,
  `getPreferredLayout`, `preferred.ts`) lit un cache `$state` global : toute
  écriture ailleurs le remplace et relance l'effet. Une restauration à
  l'ouverture n'est pas une dépendance : l'entourer d'`untrack`. Symétrique
  côté écriture : `setUiPref` est `untrack`é (`uiPrefs.svelte.ts`).
- **Un `$effect` ne s'abonne qu'à ce qu'il a lu avant de sortir.** Une garde
  en tête (`if (!x) return;`) tronque la liste des dépendances au premier
  passage, celui du montage. **Lire toutes les dépendances en tête, avant la
  moindre sortie** (et avant le premier `await`). Une variable dont
  l'affectation doit relancer un effet est un `$state`, jamais un `let`.
- **Une `Map` ou un `Set` clés par objet ne retrouvent rien si l'objet vient
  d'un `$state`** : le proxy profond relu n'est pas l'objet rangé, et
  `map.get(f)` rend `undefined` — toujours. L'information voyage avec
  l'élément (`{ ...file, owner }`), ou la clé est une valeur
  (`id:origin:chemin`).
- **Une prop ne peut pas s'appeler `state`** (ambiguïté avec la rune ;
  Svelte refuse de compiler). `FicheHeader` la nomme `deployment`.

## Zoom, mesures, défilement

- **Une mesure de pixels ne s'écrit jamais telle quelle dans un `style`.** Le
  zoom d'interface est un `zoom` CSS sur `<html>` : `getBoundingClientRect`,
  `clientX/Y`, `innerWidth/Height` rendent des pixels réels déjà multipliés,
  qu'un `left`/`top`/`width` multipliera encore. Diviser par `zoomFactor()`
  (`shell/zoom.svelte.ts`) avant d'écrire, toujours. Invisible à 100 %.
- **Un seuil de mise en page est une `@container`, pas une `@media`** : la
  fenêtre ignore le zoom et ce que rail et colonne de session ont pris.
  `DetailPage` déclare `container: detail / inline-size` sur `.page`.
- **Jamais `vh`/`vw`** : une fraction de fenêtre s'écrit
  `calc(85 * var(--vh))` (jetons `--vh`/`--vw` de `global.css`).
- **Un défilement programmatique n'atteint jamais `<html>` ni `<body>`**
  (`overflow: hidden` exprès ; un décalage posé là est définitif, la molette
  ne le ramène pas). Faire défiler le conteneur d'écran et s'arrêter avant
  `document.body` : **`scrollIntoContainer` de `$lib/shell/shellScroll`**,
  jamais `scrollIntoView` (refusé par `check-conventions`).

## i18n, CSS, persistance

- **Les locales** : `en.json` définit les clés, `fr.json` le suit exactement.
  `it`, `de`, `es`, `pt` sont des traductions : une clé qui y manque retombe
  sur l'anglais (`i18n/index.svelte.ts`), les traduire est un bonus.
  `scripts/check-locales.mjs` **échoue** sur une clé inconnue, une clé
  manquante en `fr`, ou une **variable d'interpolation perdue ou inventée**
  (`{count}`, `{name}`…).
- **Un réglage qui survit au redémarrage (règle d'or n°6)** passe par
  `ui_prefs.json` (`getUiPref`/`setUiPref` de `uiPrefs.svelte.ts`) ou par un
  fichier Rust dédié. Une lecture qui doit rester synchrone (une expression de
  template appelée pour chaque carte) passe par `peekUiPref`, le cache réactif
  (exemple : `preferred.ts`). **Une écriture ne se rate jamais en silence** :
  `invokeSafe` (délai de 5 s puis valeur par défaut) est pour les *lectures* —
  sur une écriture il rend « enregistré » ce qui n'a rien écrit. Une écriture
  part sans délai, son échec est réessayé puis journalisé, et la file
  d'écritures a un `catch` (sinon une promesse rejetée gèle toutes les
  suivantes jusqu'au prochain démarrage).
- **Le singulier est la clé voisine `…One`** (`results` / `resultsOne`), que
  `t()` choisit seul d'après `{count}` et la langue (zéro est singulier en
  français) : jamais de `n === 1 ?` à l'appel, ni de nombre en dur dans la clé.
  Le français de l'app **vouvoie** le joueur (Story Mode à part).
- **`t("clé")` renvoie la clé elle-même si elle manque**, en anglais aussi :
  elle s'affiche telle quelle. Une clé littérale est vérifiée par
  `check-conventions` (`i18n-missing-key`) ; une clé construite
  (`` t(`history.${k}`) ``) ne l'est pas — seule une relecture l'attrape.
- **Le CSS des composants est scopé** (en-tête de `global.css`) : seules
  `.btn`, `.input`, `.mono`, `.pill`, `.gp-focus`, `.warnbox`/`.errbox` et
  `.lbl-screen`/`.lbl-sub`/`.lbl`/`.lbl-key` sont globales. Déplacer du markup
  n'emporte pas son style.
- **Un texte à lire est en `var(--muted)`** (explication, consigne, résultat,
  identifiant) ; `--faint`, sous le contraste lisible, reste à ce qui est vide,
  inactif ou décoratif.
- **Les clés `StorageKey.*` sont suffixées par type** (`storage.ts`) quand le
  composant est rendu plusieurs fois (`pitbox.view.cars` /
  `pitbox.view.tracks`) ; sans suffixe, voitures et circuits partagent le
  réglage. Elles nomment les entrées de `ui_prefs.json` (règle d'or n°6) ;
  `localStorage` n'est plus que lu une fois, en migration.

## Navigation

- **Changer de section ET ouvrir une fiche demande `openInSection`.**
  `requestSection` remet `openFull` à zéro, et son `await` fait voir la liste
  d'arrivée à `shell/navHistory.ts` comme un écran à part : « précédent » y
  ramènerait.
- **Le « ← » d'une fiche passe par `goBackOr`** : l'historique d'abord, la
  fermeture en repli. Même règle pour le bouton B de la manette et les
  boutons latéraux de la souris.

## Fenêtres, questions et messages

- **Jamais de boîte du système** : ni `confirm`/`ask`/`message` de
  `@tauri-apps/plugin-dialog`, ni `alert`/`confirm`/`prompt` du navigateur
  (`check-conventions`, `no-native-dialog`). Elles ignorent le thème, le zoom
  et la manette. Une question ou un message passe par **`askConfirm`,
  `askChoice` ou `notify` de `$lib/shell/dialog.svelte`** ; une fenêtre qui a
  un contenu à elle, par **`ui/Modal.svelte`**, jamais par un fond et un cadre
  refaits à la main. Seuls les sélecteurs de fichiers (`open`, `save`) restent
  ceux de Windows.
- **Ce qui renonce est à gauche, ce qui valide est à droite**, en dernier et
  en `btn-primary` : fenêtre, notification ou question posée sur place
  (`button-order` n'attrape que le cas évident).

## Le design system fait foi, pas la maquette

Sauf indication contraire, une maquette (`docs/maquettes/`, un fichier reçu,
une capture) apporte l'**UX** — ce qu'on montre, dans quel ordre, quel geste
fait quoi. L'**UI** vient de l'app : les jetons de `styles/global.css`
(`--rosso`, `--muted`, `--faint`, `--line`, `--yellow`…), les quatre niveaux de
libellé, le barème du rouge (§7.2ter), les composants partagés, les tailles et
graisses en place. Une maquette écrit souvent des jetons qui n'existent pas ici
(`--text-secondary`, `--border`, `--warn`) ou des valeurs en dur : les traduire
vers les nôtres, et le dire dans le compte rendu. Une maquette qui introduirait
un cinquième gris ou un rouge de plus s'aligne sur l'app. Même chose pour la
géométrie qui porte du sens (hauteur d'un contrôle, écart, alignement) : une
demande d'UX à traduire, pas un gabarit au pixel.

## Tests front

**Vitest sur la logique pure uniquement** (`vitest.config.ts`, `npm run test`,
dans `npm run verify`) : un `*.test.ts` à côté de son module, aucun test de
composant, pas de jsdom, pas de `@testing-library`. La config est séparée de
`vite.config.js`, sans plugin SvelteKit — monter un composant demanderait trois
dépendances de plus : décision à reprendre explicitement, pas à franchir par
inadvertance. Le typage reste le travail de `npm run check` ; le test sert aux
fonctions dont les cas limites ne se vérifient qu'en les exécutant
(`displayName.ts`).

## Où va un fichier neuf

`src/lib/` et `src/lib/components/` portent les **mêmes noms de domaine**, ceux
de la carte des écrans (`.claude/rules/screens.md`) : un module et le composant
qui le consomme sont au même endroit dans deux arbres parallèles. Le critère est
**ce qui change en même temps**, pas la nature technique : le pont typé vers les
commandes, l'état `$state` partagé et la logique pure d'un domaine vivent
ensemble. Un fichier ne reste à la racine de `src/lib/` que s'il n'appartient à
**aucun** domaine (`config`, `errors`, `features`, `format`, `invokeSafe`,
`storage`, `uiPrefs`, `preferred`) ; dans le doute, il appartient à un domaine.

Deux dossiers de `components/` ne sont pas des domaines :

- **`ui/`**, les briques partagées (`PLAN-refonte-navigation.md` §0.b) : elles
  ne savent **rien du contenu** qu'on leur passe — un composant de `ui/` qui
  importe `$lib/library/…` ou `$lib/detail/…` s'est trompé de dossier. Seule
  dépendance permise : la coquille (`$lib/shell/zoom.svelte` pour le zoom,
  `screenActions` pour l'inscription manette de `Tabs`).
- **`toasts/`**, regroupé par **l'endroit à l'écran** : la pile bas-droite
  (§4.2bis) où six bandeaux se disputent la place. Chacun connaît son domaine ;
  les ranger chacun chez soi les laisserait se dessiner indépendamment, ce que
  la pile existe pour empêcher.

**Un import qui traverse un domaine s'écrit en absolu**
(`$lib/library/filters`, `$lib/components/ui/Slider.svelte`) ; seul un voisin
de dossier garde la forme relative (`./ConditionsBlock.svelte`). Une chaîne de
`../../` ne dit pas où elle va et casse au déplacement suivant.

Domaines de `src/lib/` : `shell/` (navigation, historique, zoom, défilement,
manette, Big Picture), `library/`, `detail/`, `wiki/`, `preview3d/`, `launch/`,
`online/`, `championship/`, `gridthumbs/`, `driver/`, `inventory/`, `workshop/`
(Classement et Fichiers, l'ancien Atelier), `gamestate/`, `music/`, `story/`
(l'allumage `access.ts`, importé par trois coutures seulement — voir
`.claude/rules/long-chantier.md`). `i18n/locales/` : `fr`, `en` (référence) +
`it`, `de`, `es`, `pt`. `styles/global.css` : le design system Rosso Corsa.
