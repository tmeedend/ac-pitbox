---
paths:
  - "src-tauri/**"
  - "scripts/referee-*"
  - ".github/**"
---

# Backend — structure, conventions, tests, CI

Chargé à la demande dès qu'un fichier de `src-tauri/` est lu ou modifié.
Complète `CLAUDE.md` (règles d'or, compte rendu), ne le remplace pas. Les récits des bugs qui ont fait naître ces
règles sont dans `docs/PIEGES.md`.

## Où vit quoi

```
src-tauri/src/          Un module par domaine
  lib.rs                Point d'entrée : mod, plugins, invoke_handler
  startup.rs            Le démarrage, dans l'ordre : base, filets de sécurité,
                        rattrapages, services et état partagé
  commands/             Façades #[tauri::command], un fichier par domaine
  errors.rs             Clés i18n des erreurs destinées à l'utilisateur
  overlay/              Base SQLite : un fichier par famille de tables, schéma et
                        migrations ALTER idempotentes dans `schema.rs`
  importer.rs modscan.rs archive.rs    Import : détection, extraction, classement
  fragment.rs           Mod ou couche déguisée en mod : géométrie, recherche de l'hôte
  activation.rs deploy.rs compose.rs layers.rs   Déploiement dans content/
  authoracd.rs          Le `data.acd` de l'auteur, remis en bibliothèque avant retrait
  extras.rs gamebackup.rs              Ce qu'un mod pose hors de content/<type>/<id>
  library.rs submods/ apps.rs others.rs          Bibliothèque et add-ons
  attach.rs inventory.rs usermeta.rs   Inventaire des compléments : sur quoi un
                        mod se greffe, ce qu'il fait, ce que l'utilisateur a saisi
  launch.rs quickdrive.rs weather/     Lancement de session via CM
  championship/         Championnats : base, validation, lancement d'une manche,
                        retour du résultat, import `.champ`, archive (CHAMP§)
  mcp/                  Connecteur IA : lectures, brouillons de championnat (MCP§)
  online/               Serveurs multijoueur : lobby Kunos, détail d'un serveur,
                        rejoindre via CM (SPEC-play-online.md)
  rules.rs harmonize.rs                Moteur de tags
  share/                Le fichier `.pitbox` : manifeste, écriture, lecture et
                        refus, aiguillage des types, mods joints (PITBOX§) ;
                        chaque autre type chez son domaine
  maintenance.rs export.rs             Outils
  gamestate/            L'écran Dossier du jeu, en lecture seule (DOSSIER§9)
  uijson.rs inspect.rs identity.rs     Lecture des fichiers AC
  cardata.rs acd.rs     La physique d'une voiture : `data/` puis `data.acd`
  techsheet/            La fiche technique : faits par source, saisies, valeur
                        effective et cache des colonnes (FICHE§)
  story/                Story Mode, derrière un drapeau (long-chantier.md)
src-tauri/crates/       Crates du workspace
  kn5/ kn5-gltf/ kn5-tool/   Aperçu 3D : parsing pur, textures et glTF, CLI de
                        validation jamais livrée (SPEC-preview-3d-kn5.md)
  catalog/ rules-tool/  Catalogue de règles en deux couches (REGLES§2) et sa CLI
  weather/              Plans météo, pur (SPEC-meteo.md)
  story-engine/ story-tool/  Moteur de Story Mode, pur (lit un dossier d'histoire,
                        valide, fait avancer le flux, sauvegarde), et sa CLI
                        `check`/`play`, jamais livrée
  championship/         Championnats, pur (SPEC-championnats.md)
```

**Ajouter une fonctionnalité = 3 endroits** : la fonction dans son module
métier, la façade `pub fn` dans `commands/<domaine>.rs` **et** son inscription
dans `invoke_handler![…]` de `lib.rs` (l'oublier ne casse rien à la
compilation : l'erreur n'apparaît qu'à l'exécution — `check-conventions` la
voit), puis le binding typé dans le `src/lib/<domaine>/` correspondant.

Une façade ne fait que charger la config, prendre le verrou SQLite et déléguer.
Toute logique qui grossit dans `commands/` descend dans son module métier. Les
commandes sont `pub` et partagent `commands::prelude`.

## Conventions qui ne se devinent pas

- **Le garde-fou des suppressions dans `content/` (règle d'or n°2) n'est pas
  au même endroit partout.** `activation.rs`, `apps.rs` et
  `maintenance::remove_orphan` appellent
  `remove_junction`/`deploy::remove_deployment`, qui refusent d'eux-mêmes ce
  qu'ils ne reconnaissent pas ; `maintenance::delete_broken` est le seul à
  supprimer directement (`std::fs::remove_dir`), protégé par le seul `if
  is_junction(…) … else if is_deployed(…)` qui l'entoure : l'invariant vit
  dans la condition, pas dans la fonction appelée. Le simplifier en
  `remove_dir_all` est à un geste — aucun test d'`activation.rs` ne le
  verrait, d'où `delete_broken_never_touches_an_unmanaged_folder_in_content`.
- **Un réglage qui survit au redémarrage (règle d'or n°6)** : un fichier JSON
  dans `app_config_dir`, écrit en `std::fs::write` synchrone (la commande ne
  rend la main qu'une fois sur disque) — patron
  `session_state.rs`/`saved_sessions.rs`/`library_columns.rs` : l'objet entier
  chargé, modifié et réécrit à chaque sauvegarde, opaque côté Rust
  (`serde_json::Value`), le schéma appartenant au frontend. Pas de fichier
  Rust dédié pour un seul booléen : `ui_prefs.json` est là pour ça.
- **Les erreurs destinées à l'utilisateur sont des clés, pas des phrases** :
  `ok_or(crate::errors::AC_NOT_CONFIGURED)?` (constante =
  `"errors.acNotConfigured"`), résolue côté front par `errorText(e)` de
  `$lib/errors`. Toute nouvelle erreur user-facing ajoute sa constante dans
  `errors.rs` **et** sa clé dans les deux locales. Les détails techniques (E/S,
  SQLite, 7-Zip) gardent leur message brut : ce sont des diagnostics.
- **Un `let _ = ...` sur une opération qui peut échouer s'accompagne d'un
  `log::warn!`.** *Best-effort* ne veut pas dire « sans trace » : sur une
  install packagée il n'y a pas de console, et le journal fichier
  (`tauri-plugin-log`, niveau Warn, `%APPDATA%\com.pitbox.app\logs\`, configuré
  dans `lib.rs`) est ce qui rend un bug rapporté diagnosticable.
- **Une colonne lue par un `SELECT` mais oubliée dans `migrate()` échoue en
  silence** : le SELECT rate, les appelants *best-effort* avalent l'erreur, et
  le symptôme est loin (un mod qui s'importe mais ne s'active plus).
  `overlay::tests::every_listing_runs_on_a_fresh_database` s'en charge.
- **Une commande dont la durée dépend du disque ou de la taille de la
  bibliothèque ne tourne pas sur le fil de la fenêtre** (une commande Tauri
  synchrone fige la fenêtre et fait attendre toutes les autres). Elle passe par
  `off_window` (ou `read_off_window`) et **lit la base d'abord, ses fichiers
  ensuite**, verrou rendu (`list_cards_shared`). Une écriture courte reste
  synchrone (deux gestes d'affilée s'exécutent dans l'ordre) ; une lecture de
  quelques millisecondes en base aussi. Les mesures de dev viennent d'une
  machine haut de gamme : ailleurs, c'est pire. **Le démarrage se mesure avec
  `npm run bench:startup`**, jamais par un chronométrage écrit puis retiré ;
  une commande lente ajoutée au démarrage prend son `crate::timing::step`.
- **Un module métier n'importe pas `tauri::{AppHandle, Emitter}`** : l'import
  suffit à rendre le binaire de test de la lib inexécutable
  (`STATUS_ENTRYPOINT_NOT_FOUND`, 0xc0000139, avant le premier test), alors
  que dans `commands/` ou `import_progress.rs` il ne pose rien. Un module qui
  doit rendre compte prend une **fermeture** (`ProgressSink` de `bulk.rs`), et
  c'est la façade qui émet.
- **Une table livrée ne se recopie jamais chez l'utilisateur** : recopiée, elle
  devient sa vérité et plus aucune mise à jour ne l'atteint. Le modèle est
  `taxonomy.rs` et `rule_overlay.rs` (REGLES§2) : le catalogue relu depuis
  l'embarqué à chaque chargement, et à côté, dans un fichier à part, les seules
  **décisions** de l'utilisateur, indexées par la clé naturelle, une
  suppression étant une pierre tombale. La fusion ne se calcule qu'à un
  endroit, la crate `pitbox-catalog`. **On n'édite pas ce catalogue à la
  main** : on cure dans l'app (Classement › Règles, Marques, Familles, Pays),
  puis `npm run rules:diff` / `npm run rules:promote`.
- **`Prefs` (`config.rs`) est en `#[serde(default)]`** : un champ retiré est
  ignoré dans les `config.json` existants, un champ ajouté prend sa valeur par
  défaut. Pas de migration à écrire.
- **`Metadata::is_dir()` ne distingue pas une junction d'un lien fichier** sur
  un point de reparse Windows (`symlink_metadata` rend `false` pour les deux,
  vérifié empiriquement). `activation::remove_junction` tente donc
  `remove_dir` puis se replie sur `remove_file`, jamais l'inverse.
- **Trois liens, trois fonctions** (`activation.rs`) : `create_junction`
  (`/J`, sans droit : app, livrée, dossier d'autre mod), `create_dir_symlink`
  (`/D`, mode développeur : voiture ou circuit entier, jamais une junction),
  `create_file_link` (hardlink d'un fichier isolé : `remove_junction` le
  refuse, `others::take_back` prouve qu'il est à nous).
- **Toute découverte en jeu s'écrit dans
  `docs/essais-championnats/csp-en-jeu.md`**, pas seulement dans un
  commentaire ou `docs/CHANTIERS.md` : un appel de CSP, comme ce que le jeu
  fait seul (essence, gommes, IA, stands, résultats, séances, affichage,
  lancement). Y noter date, version de CSP, voiture, circuit et séance, et
  « non noté » plutôt qu'une supposition. Le commentaire utile au code reste à
  sa place. À lire avant de compter sur un comportement du jeu.

## Tests Rust

Tout en module, `#[cfg(test)] mod tests` en fin de fichier, pas de dossier
`tests/` : c'est là qu'est le risque réel, là où une erreur détruit des
fichiers de jeu.

- **Un test = une règle**, nommée en phrase
  (`junction_create_remove_and_guard`), avec un commentaire en tête qui
  rappelle la règle protégée et sa section de spec.
- **Un bug corrigé devient un test.**
- **Les assertions portent un message** :
  `assert!(target.join("file.txt").is_file(), "target preserved")`.
- **Vrai système de fichiers, pas de mock** : arbo AC synthétique, vraies
  junctions et hardlinks — donc uniquement sous Windows. Des fabriques locales
  au module (`make_fake_car`) évitent la répétition.
- **Un dossier temporaire par test**, via `crate::testutil::temp_dir("tag")`,
  dont le garde **nettoie sur `Drop`**, même quand le test échoue. Jamais de
  `std::env::temp_dir()` ni de `remove_dir_all` en fin de test (c'est ce qui
  laissait des milliers de dossiers dans `%TEMP%`). Le garde déréférence vers
  `Path` ; pour un `PathBuf` possédé, `base.to_path_buf()`.

**L'app CSP de Pit Box (Lua) a son banc** : `scripts/referee-bench.lua` (et
`referee-bench-tv.lua`, l'aspect et la TV d'époque, `referee-bench-period.lua`, les sanctions d'époque) fait
tourner `pitbox_referee.lua` hors du jeu contre un simulacre de l'API CSP
(`npm run test:lua`, donc `npm run verify`, qui fait aussi passer au moteur
du banc en direct ses commandes, `scripts/referee-live-check.mjs`), avec le LuaJIT de la variable
`LUAJIT` ou du PATH ; sans LuaJIT il est sauté et le dit, sauf en CI qui
l'installe (job `frontend`) et y échoue sans lui. Il ne prouve pas ce que le
jeu fait de ces décisions : ça reste l'essai en jeu. Son simulacre du jeu vit
dans `scripts/referee-game.lua`, partagé avec **`npm run referee:race`**, un
outil qui prépare les essais en jeu (pas une porte) : il regroupe les
règlements livrés qui envoient le même job à l'app en profils, écrit la
matrice des règles et le plus petit jeu d'essais qui les voit toutes, puis
court une course simulée par profil (`scripts/referee-toy.lua`) ; et avec
**`npm run referee:live`**, le banc en direct : la même course, pilotée au
clavier ou à la manette, les fenêtres de l'app dessinées et cliquables
(`docs/essais-championnats/README.md`).

## CI et compilation

`.github/workflows/ci.yml` sur chaque push et PR : types + build front
(Ubuntu), puis clippy `-D warnings` + tests + empaquetage de l'installateur
(Windows). **`tauri-build` exige que `../build` existe** : `npm run build`
précède `cargo test`, même pour de simples tests. `release.yml` sur tag `v*` :
installateurs et release **brouillon** ; la signature Azure y est écrite mais
commentée (binaires non signés, `docs/windows-code-signing.md`).

`src-tauri/` est la **racine d'un workspace Cargo** : d'où le `--workspace` de
clippy/test — sans lui, les crates de `crates/` passeraient en CI sans être
vérifiées.

**Le profil `dev` optimise les dépendances, pas le code de l'app**
(`[profile.dev.package."*"]` et les deux crates de l'aperçu, dans
`src-tauri/Cargo.toml`) : la conversion d'un aperçu 3D passait de 5,5 s sous
`tauri dev` à 0,5 s. Le code de Pit Box reste en `opt-level = 0`, débogable ;
contrepartie, une première compilation plus longue après un `cargo clean`.

`src-tauri/rustfmt.toml` fixe le style (`max_width = 120`), `cargo fmt --all
--check` est dans la CI. Un reformatage massif se fait dans un commit isolé,
jamais mêlé à un changement fonctionnel (`git blame` inexploitable sinon).
