---
paths:
  - "scripts/**"
  - ".claude/settings.json"
  - "package.json"
---

# L'outillage du dépôt

Chargé à la demande avec `scripts/`, le hook et `package.json`. Les règles que
ces outils tiennent sont dans `CLAUDE.md` ; ici, ce qu'il faut savoir avant de
toucher aux outils eux-mêmes. **Ne jamais affaiblir un contrôle pour le faire
passer** (`CLAUDE.md`) vaut d'abord ici.

## `scripts/check-conventions.mjs`

Lancé par `npm run check`. **Treize conventions vérifiées** : `scrollIntoView`,
écriture dans `localStorage`, mesure de fenêtre écrite dans un style sans
`zoomFactor()`, composant `.svelte` importé nulle part, `#[tauri::command]`
absente d'`invoke_handler`, clé i18n devenue inatteignable, **clé i18n
utilisée mais absente d'`en.json`** (`library.filterModel` s'est affichée des
semaines en libellé de filtre), **renvoi de spec dans une chaîne visible**
(« non activable (§12bis.1) » s'affichait tel quel, vers une section
disparue), **secret sur le point d'être versionné**, **fichier de `docs/`
absent de l'index**, **import du chantier Story hors de ses coutures**
(`story-isolation`), **fenêtre du système** (`no-native-dialog`) et **bouton
qui valide placé avant « Annuler »** (`button-order`, le seul cas où les deux
se suivent dans le fichier). Une exception légitime se déclare sur la ligne ou juste
au-dessus : `// conventions: allow <règle>` — rare, visible en revue, et dite
dans le compte rendu.

- **Une règle ajoutée se prouve** : `node scripts/check-conventions-selftest.mjs`
  injecte une violation par règle et vérifie qu'elle sort. Une porte verte dont
  les règles sont cassées est pire qu'aucune porte — le banc en a démasqué une
  en naissant.
- **Une règle qui crie sur du code correct n'entre pas** : « un `let _ =`
  s'accompagne d'un `log::warn!` » donne 145 occurrences dont beaucoup de
  légitimes, « aucune chaîne visible en dur » en donne 1 880 sans un vrai
  parseur Svelte. Les deux sont documentées comme écartées en tête du script.

## Rapports et portes

- `report-code.mjs` (`[code]`) : **un rapport, pas une porte**. Ses seuils sont
  ceux de `CLAUDE.md`, « Signaler ce qu'on voit sans le traiter » : l'un ne
  bouge pas sans l'autre.
- `report-docs.mjs` (`[docs]`) : le poids de la documentation, rapport.
- `check-refs.mjs` : les renvois `§`, porte ; la liste des étiquettes y fait
  foi (`DOCS`), reprise dans `docs/README.md`.
- `check-locales.mjs` : clés inconnues, manquantes en `fr`, variables
  d'interpolation perdues ou inventées, porte.
- `hook-precommit-check.mjs` : le hook de commit (`.claude/settings.json`).
  Seulement `check`, pas `verify` — un hook de plusieurs minutes finirait
  désactivé.

## Revue de refactoring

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

## Les scripts PowerShell de dépannage

Des **outils de dépannage**, pas des fonctionnalités : sortie sèche par
défaut, action seulement sur option explicite.

- `audit-resources.ps1` liste — et répare sur `-Restore` — les fichiers que
  l'extracteur d'annexes a sortis d'un dossier de mod (règle d'or n°3).
- `clean-ac-footprint.ps1` liste — et retire sur `-Apply` — tout ce que l'app a
  déployé dans une install AC : **indispensable avant de supprimer une
  bibliothèque**, sans quoi les déploiements par hardlink deviennent de vrais
  dossiers pleins de contenu que rien ne nettoie et sur lesquels le garde-fou
  refusera ensuite de reposer quoi que ce soit.
