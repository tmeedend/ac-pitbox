---
paths:
  - "src/lib/story/**"
  - "src/lib/components/story/**"
  - "src-tauri/src/story/**"
  - "src-tauri/src/commands/story.rs"
  - "src-tauri/crates/story-engine/**"
  - "src-tauri/crates/story-tool/**"
  - "docs/story/**"
  - "src/lib/features.ts"
  - "src/lib/components/shell/AppShell.svelte"
  - "src/lib/components/shell/NavRail.svelte"
  - "src/lib/shell/shellServices.ts"
  - "src-tauri/src/startup.rs"
---

# Chantiers longs derrière un drapeau

Chargé à la demande avec les fichiers de Story Mode. **À lire aussi avant
d'ouvrir un nouveau chantier long** (`CLAUDE.md` le résume en deux lignes).

Un chantier de plusieurs mois ne vit **pas sur une branche** : une branche
qu'on fusionne au bout d'un an ne se fusionne plus, et chaque mois d'écart rend
la relecture du diff final plus illusoire. Il vit **sur `main`**, éteint, et
grandit par petits commits ordinaires. Le premier concerné est **Story Mode**
(`docs/story/`).

C'est une **deuxième catégorie** d'interrupteur, distincte de
`src/lib/features.ts` : là-bas, du code **fini** qui attend d'être montré ; ici,
du code **en construction** qu'on ne montre pas encore. Rien n'y est fini, donc
elle se paie par des contreparties, qui empêchent un chantier caché de
provoquer des régressions visibles :

- **Un domaine à lui, des deux côtés** : `src/lib/<chantier>/` et
  `src/lib/components/<chantier>/` ; `src-tauri/src/<chantier>/` et
  `commands/<chantier>.rs`. Ce qui peut être pur (moteur, format de fichier) va
  dans une crate de `src-tauri/crates/`, qui ne voit pas l'app et ne peut donc
  pas la casser.
- **La dépendance va dans un seul sens.** Le chantier utilise l'app ; l'app
  n'importe jamais le chantier, sauf par des **coutures** listées une fois —
  pour Story : le rail, l'aiguillage d'`AppShell` et `shellServices`, et côté
  Rust le guet du jeu dans `startup.rs` (la fin d'une session d'histoire,
  `commands::story::on_game_running`). Ajouter une couture est un changement
  visible et assumé, pas un import de passage. `check-conventions`
  (`story-isolation`) le vérifie.
- **Aucun format persisté partagé ne bouge pour lui** tant qu'il est caché :
  pas de table ni de colonne dans `overlay.sqlite`, pas de champ dans
  `config.json`. Ses données vivent dans **son** dossier
  (`app_config_dir/<chantier>/`), et un utilisateur qui ne l'a jamais vu allumé
  n'en a aucune trace sur disque.
- **Ce qui touche au code partagé sort du drapeau.** Un drapeau cache un écran,
  il ne protège pas `launch.rs`. Une évolution dont le chantier a besoin dans
  un module commun (pour Story : le lancement, la lecture du résultat d'une
  session) se fait **comme un changement normal**, testé, visible dans le
  compte rendu — c'est là qu'est le vrai risque de régression.
- **Le chargement est paresseux** : l'aiguillage importe l'écran par
  `import()`, si bien qu'un utilisateur qui ne l'ouvre jamais ne charge ni son
  code ni ses dépendances.
- **Le drapeau ne protège rien de secret.** Le dépôt est public : n'importe qui
  peut lire le code et allumer l'entrée. Ce qui doit rester secret (le texte
  d'une histoire) vit **hors du dépôt**.

**L'allumage de Story.** Toujours visible sous `npm run tauri dev`. Dans un
build livré, l'entrée du rail n'apparaît que si `ui_prefs.json` porte
`pitbox.story.studio` à `1`, ce que pose un lancement unique avec
`--enable-story-studio` (`--disable-story-studio` le retire). Pas de build
séparé pour qui écrit une histoire : la version publiée suffit, et l'histoire
n'est ni dans le build ni dans le dépôt.

**Rien de ce qui appartient à une histoire n'entre dans `docs/story/`**
(personnages, intrigue, dialogues, réglages choisis par un auteur) : la spec
générique du moteur et de l'éditeur y est, en anglais ; le document de
conception et les maquettes restent en local dans `docs/story/private/`, exclu
par `.gitignore`. Un exemple dans le code ou la doc est toujours neutre
(« a character », « Race 01 »).

**À la sortie**, le drapeau ne reste pas : l'entrée devient visible pour tous,
et seul ce qui doit rester réservé (Create Your Own, tant qu'il n'est pas
ouvert à tous) garde un interrupteur à lui.
