---
paths:
  - "docs/**"
---

# Écrire dans `docs/`

Chargé à la demande dès qu'un document de `docs/` est lu ou modifié. La règle
de base (une spec dit ce que fait l'app, pas comment ; où va chaque niveau de
détail ; les étiquettes `§`) est dans `CLAUDE.md`, « Documentation ».

## Garder une spec lisible

Trois signes qu'une spec descend trop bas : une liste qui reprend un à un les
champs du code ; un paragraphe qui décrit un cas que seul un test peut
vérifier ; une phrase qui changerait si l'on renommait une variable. Une spec
que personne ne relit en entier ne protège plus rien : c'est la lisibilité qui
la garde vraie.

**`npm run check` affiche le poids de la documentation** — nombre de
documents, de lignes, et les trois sections les plus lourdes. **Un rapport, pas
une porte** : aucun seuil, aucun échec. Un document grossit d'une ligne à la
fois (`SPEC.md` a atteint 2 448 lignes, dont 924 pour son seul §9, sans que
personne le voie venir) ; le nombre passe sous les yeux à chaque vérification,
et c'est l'œil humain qui décide quand découper.

Dans un document, un `§` nu vaut d'abord **le document lui-même**, puis
l'étiquette, puis `SPEC.md`. Un renvoi mort fait échouer `npm run check`.
L'histoire de ce contrôle et ses angles morts (une section en **gras** au lieu
d'un titre est invisible ; un `§` nu peut être avalé comme auto-renvoi) sont
dans `docs/README.md`, « Comment le code renvoie ici ». Tout fichier de
`docs/` figure dans cet index (`check-conventions`, `docs-index-incomplete`).

## Les documents

- **`docs/README.md`** — index de tout `docs/`. Point d'entrée.
- **`docs/SPEC.md`** — spécification de référence, organisée par domaine.
  Décrit l'app telle qu'elle fonctionne. **La source de vérité.**
- **`docs/CHANTIERS.md`** — **le travail non terminé**, chantier par chantier :
  son index en tête, puis ce qui est fait, **ce qui reste**, les écarts
  assumés et les pièges déjà payés.
- **`docs/PIEGES.md`** — les bugs réels qui ont fait naître les conventions de
  `CLAUDE.md` et de `.claude/rules/`, racontés en entier.
- **`docs/SPEC-import.md`** — l'import sur une page : une seule question
  (« où va ce fichier ? »), un arbre de décision, la table des mécanismes de
  pose, et les six archives réelles qui servent de tests. À lire **avant** de
  toucher à une règle d'import — le §4 du SPEC les décrit une par une, celui-ci
  les montre *ensemble*, seule façon de voir qu'une règle en contredit une
  autre. **Les deux ne se fusionnent pas** ; en cas d'écart, `SPEC.md` fait foi,
  et la relecture se fait en même temps que la modification de la règle.
- **`docs/maquettes/`** — les maquettes visuelles, **datées**, avec leur index
  (`maquettes/README.md`) : ce que chacune a servi à décider, et si elle fait
  encore autorité. Les périmées sont dans `maquettes/archive/`, gardées pour le
  *pourquoi*. **Référence d'UX, pas d'UI** (`.claude/rules/frontend.md`, « Le
  design system fait foi »).
- **`docs/*-research.md`** — comptes rendus de recherche sur les points durs
  (lancement CM, aperçu 3D) : le *pourquoi* de choix non évidents et la trace
  des pistes abandonnées. À lire avant de retenter quelque chose.
- **`docs/SPEC-preview-3d-kn5.md`** — l'aperçu 3D natif (KN5 → glTF →
  three.js). Mesures et pistes écartées dans `docs/preview3d-research.md`.
  **`docs/kn5-format.md`** consigne ce que le format fait *réellement* quand il
  s'écarte de la spec, avec la méthode de vérification : toute découverte sur
  le format s'écrit là, pas seulement dans un commentaire.
- **`docs/essais-championnats/csp-en-jeu.md`** — la référence de ce qu'on a
  constaté en jeu : ce que fait *réellement* chaque appel de CSP, et ce que le
  jeu fait seul. Toute découverte en jeu s'écrit là, pas seulement dans
  `CHANTIERS.md` ou un commentaire, avec sa date, la version de CSP, la
  voiture, le circuit et la séance (« non noté » si on ne sait pas), et son
  origine : seul ce qu'on a vu nous-mêmes peut être ✅. À lire avant
  d'appeler une fonction de `physics` jamais vue marcher.
- **`docs/windows-code-signing.md`** — signature Authenticode de
  l'installateur (SmartScreen). À lire **avant** d'acheter un certificat.
- **`docs/story/`** — Story Mode et Create Your Own, chantier long : la spec
  générique, en anglais, sans rien d'une histoire
  (`.claude/rules/long-chantier.md`).
- `docs/README-livrables.md` — doc d'amorçage historique, partiellement
  périmée : `SPEC.md` fait foi en cas d'écart.
