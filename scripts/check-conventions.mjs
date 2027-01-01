// Les conventions de `CLAUDE.md` qu'une machine peut vérifier, lancées par
// `npm run check`.
//
// **Pourquoi.** La section « Conventions qui ne se devinent pas » décrit huit
// classes de bugs silencieux, chacune payée au moins une fois en vrai, et
// aucune n'était vérifiée par quoi que ce soit. Le résultat était prévisible :
// `scrollIntoView` est interdit en gras dans `CLAUDE.md` **et** commenté
// « Jamais `scrollIntoView` » dans deux fichiers — et il était appelé dans deux
// autres. Une règle qu'aucun outil ne vérifie est une règle qu'on suivra
// jusqu'au jour où on est fatigué.
//
// **Ce qui entre ici, et ce qui n'y entre pas.** Seulement les règles dont la
// violation se reconnaît **sans ambiguïté** dans le texte du fichier. Une règle
// qui crie sur du code correct n'est pas une porte, c'est du bruit, et une
// porte bruyante finit désactivée. Mesuré avant d'écrire ce fichier, et donc
// **écarté** :
//
//  - « un `let _ =` s'accompagne d'un `log::warn!` » → 145 occurrences, dont
//    des quantités de légitimes (`let _ = (link, target);` pour taire un
//    paramètre inutilisé, nettoyages de test). Vraie règle, mauvais détecteur.
//  - « aucune chaîne visible en dur » → 1 880 candidats avec un détecteur
//    naïf, parce qu'un nom propre (« Assetto Corsa », « FMOD Studio ») ne se
//    traduit pas et qu'un fragment de balise multi-ligne ressemble à du texte.
//    Il faudrait un vrai parseur Svelte ; à reprendre séparément.
//
// **L'échappatoire.** Une exception légitime se déclare sur la ligne ou juste
// au-dessus : `// conventions: allow <règle>`. Elle est faite pour être rare et
// pour se voir en revue — si elle devient fréquente, c'est la règle qu'il faut
// revoir, pas les exceptions qu'il faut multiplier.

import { readFileSync, readdirSync } from "node:fs";
import { execSync } from "node:child_process";

// `--others --exclude-standard` en plus du suivi : un composant tout juste
// créé et pas encore ajouté à l'index est exactement celui sur lequel on veut
// être prévenu — attendre le commit, c'est prévenir trop tard.
const ls = (paths) =>
  execSync(`git ls-files --cached --others --exclude-standard ${paths}`, { maxBuffer: 1e9 })
    .toString()
    .trim()
    .split("\n")
    .filter(Boolean);

const front = ls("src").filter((f) => /\.(ts|svelte|js)$/.test(f));
const rust = ls("src-tauri/src src-tauri/crates").filter((f) => f.endsWith(".rs"));
const read = (f) => readFileSync(f, "utf8");

const violations = [];
/** @param rule identifiant court, celui qu'on écrit dans l'échappatoire. */
function report(rule, file, line, message) {
  violations.push({ rule, file, line, message });
}

/** Une ligne (ou celle du dessus) porte-t-elle l'échappatoire de cette règle ? */
function allowed(lines, i, rule) {
  const marker = `conventions: allow ${rule}`;
  return (lines[i] ?? "").includes(marker) || (lines[i - 1] ?? "").includes(marker);
}

/** Règle par balayage de lignes, le cas le plus courant. */
function lineRule(rule, files, re, message) {
  for (const f of files) {
    const lines = read(f).split("\n");
    for (let i = 0; i < lines.length; i++) {
      if (re.test(lines[i]) && !allowed(lines, i, rule)) report(rule, f, i + 1, message);
    }
  }
}

// --- 1. scrollIntoView ------------------------------------------------------
// Il fait défiler *tous* les ancêtres scrollables jusqu'à la fenêtre, document
// compris. Or `html`/`body` sont en `overflow: hidden` exprès : un décalage
// posé là est définitif, la molette ne peut plus le rattraper, et seul un
// redémarrage efface. Le remplaçant est `scrollIntoContainer` de
// `$lib/shellScroll`, qui ne fait défiler que le conteneur.
lineRule(
  "no-scroll-into-view",
  front,
  /\.scrollIntoView\s*\(/,
  "défilement jusqu'à la fenêtre — utiliser `scrollIntoContainer` de `$lib/shellScroll`",
);

// --- 2. écriture dans localStorage ------------------------------------------
// Règle d'or n°6 : `localStorage` n'est pas garanti synchrone sur disque côté
// WebView2, et le réglage survit tant que l'app reste ouverte mais jamais à un
// vrai redémarrage. La **lecture** reste permise : plusieurs modules la font
// pour migrer un réglage déjà posé, une fois, et ne réécrivent jamais.
lineRule(
  "no-localstorage-write",
  front,
  /\blocalStorage\s*\.\s*(setItem|removeItem|clear)\s*\(/,
  "règle d'or n°6 — persister via un fichier Rust ou `ui_prefs.json`, jamais `localStorage`",
);

// --- 3. pixels de fenêtre écrits sans diviser par le zoom -------------------
// Le zoom d'interface est un `zoom` CSS posé sur `<html>` : `getBoundingClientRect`
// et `clientX/Y` rendent des pixels **déjà multipliés**, alors qu'un `left`/`top`
// écrit sur un descendant est en pixels CSS que le zoom multipliera encore.
// Trois fois le même bug (menu contextuel, listes déroulantes, colonnes).
for (const f of front) {
  const lines = read(f).split("\n");
  for (let i = 0; i < lines.length; i++) {
    if (!/\.style\.(left|top|right|bottom|width|height)\s*=/.test(lines[i])) continue;
    const window_ = lines.slice(Math.max(0, i - 12), i + 3).join("\n");
    if (!/getBoundingClientRect|clientX|clientY|innerWidth|innerHeight/.test(window_)) continue;
    if (/zoomFactor/.test(window_) || allowed(lines, i, "zoom-unscaled")) continue;
    report(
      "zoom-unscaled",
      f,
      i + 1,
      "mesure de fenêtre écrite dans un style — diviser par `zoomFactor()` (`$lib/zoom.svelte`)",
    );
  }
}

// --- 4. composant jamais importé --------------------------------------------
// Le CSS d'un composant Svelte est scopé et rien ne signale un fichier que plus
// personne ne rend : deux y ont survécu à la refonte de la navigation, 876
// lignes en tout, et l'un d'eux tenait encore des clés i18n vivantes.
for (const f of front.filter((f) => f.endsWith(".svelte"))) {
  const name = f.split("/").pop().replace(".svelte", "");
  // Une route SvelteKit (`+page.svelte`…) n'est jamais importée : c'est le
  // routeur qui la monte.
  if (name.startsWith("+")) continue;
  const imported = front.some((g) => g !== f && new RegExp(`/${name}\\.svelte["']`).test(read(g)));
  if (!imported) report("orphan-component", f, 1, "composant importé nulle part");
}

// --- 5. commande Tauri non enregistrée --------------------------------------
// Oublier `invoke_handler` ne casse **rien** à la compilation : l'erreur
// n'apparaît qu'à l'exécution, quand l'écran qui appelle la commande reste
// vide. C'est exactement le genre d'écart qu'une machine doit tenir.
{
  const defined = new Map();
  for (const f of ls("src-tauri/src/commands")) {
    const lines = read(f).split("\n");
    for (let i = 0; i < lines.length; i++) {
      if (!/#\[tauri::command/.test(lines[i])) continue;
      // Entre l'attribut et la signature peuvent s'intercaler d'autres
      // attributs (`#[cfg(windows)]`) et des commentaires.
      for (let j = i + 1; j < Math.min(i + 8, lines.length); j++) {
        const m = /^\s*pub\s+(?:async\s+)?fn\s+([a-z_0-9]+)/.exec(lines[j]);
        if (m) {
          defined.set(m[1], [f, j + 1]);
          break;
        }
      }
    }
  }
  const lib = read("src-tauri/src/lib.rs").split("\n");
  const from = lib.findIndex((l) => l.includes("generate_handler!["));
  // Jusqu'à la ligne qui referme la macro — et non le premier `]` venu : la
  // liste contient des `#[cfg(windows)]`, qui en portent un chacun.
  const to = lib.findIndex((l, i) => i > from && /^\s*\]\)/.test(l));
  const registered = new Set(
    lib
      .slice(from, to)
      .join("\n")
      .match(/commands::[a-z_0-9]+::([a-z_0-9]+)/g)
      ?.map((s) => s.split("::").pop()) ?? [],
  );
  for (const [name, [f, line]] of defined) {
    if (!registered.has(name)) report("tauri-command-unregistered", f, line, `\`${name}\` absente d'\`invoke_handler\``);
  }
}

// --- 6. clé i18n jamais atteignable -----------------------------------------
// `check-locales.mjs` vérifie la cohérence **entre** locales, pas l'usage : une
// clé dont l'écran a disparu y reste indéfiniment (119 retrouvées d'un coup).
//
// **Le détecteur est volontairement conservateur** : tout littéral qui
// ressemble à un préfixe de clé protège ce qui est dessous, quel que soit ce
// qui le suit. Rater un préfixe garde une clé morte, c'est sans gravité ;
// l'inverse supprime une clé vivante. C'est ce qui a sauvé
// `driver.fromLivery.*`, construite par `(cond ? "a." : "b.") + lane`.
{
  const en = JSON.parse(read("src/lib/i18n/locales/en.json"));
  const keys = [];
  (function walk(o, p) {
    for (const k in o) {
      const q = p ? `${p}.${k}` : k;
      if (o[k] && typeof o[k] === "object") walk(o[k], q);
      else keys.push(q);
    }
  })(en, "");

  const sources = [...front, ...rust].filter((f) => !f.includes("i18n/locales")).map(read).join("\n");
  const prefixes = new Set();
  for (const m of sources.matchAll(/[`"']([a-zA-Z][a-zA-Z0-9_.]*)\$\{/g)) prefixes.add(m[1]);
  for (const m of sources.matchAll(/[`"']([a-zA-Z][a-zA-Z0-9_.]*[._])[`"']/g)) prefixes.add(m[1]);

  // Le singulier d'une clé vivante (`…One`) n'est écrit nulle part : `t()` le
  // choisit d'après `count`.
  const live = (k) => sources.includes(k) || [...prefixes].some((p) => k.startsWith(p));
  const dead = keys.filter((k) => !live(k) && !(k.endsWith("One") && live(k.slice(0, -3))));
  for (const k of dead) {
    report("i18n-unused-key", "src/lib/i18n/locales/en.json", 1, `\`${k}\` n'est plus atteignable`);
  }

  // --- 6 bis. clé i18n utilisée mais absente --------------------------------
  // Le symétrique de la règle ci-dessus, et le cas qui se voit à l'écran :
  // `t()` rend la clé elle-même quand elle manque, donc un oubli ne casse rien
  // et s'affiche tel quel — `library.filterModel` est resté des semaines en
  // libellé du filtre « Modèle ». `check-locales` n'y voyait rien : il vérifie
  // que les langues sont d'accord entre elles, pas qu'elles contiennent ce que
  // le code demande.
  //
  // Seules les clés **écrites en toutes lettres** sont vérifiables : `t("a.b")`,
  // une propriété `…Key: "a.b"` (`labelKey`, `unsetLabelKey`, `tooltipKey`…),
  // et côté Rust les constantes `"errors.…"` d'`errors.rs`. Une clé construite
  // (`t(\`history.${k}\`)`) échappe au contrôle, et un début de clé complété par
  // concaténation (`t("settings.gridThumb_" + id)`, finissant par `_` ou `.`)
  // n'en est pas une. Mesuré en l'écrivant : 1 811 clés en toutes lettres, zéro
  // fausse alerte une fois ces débuts écartés.
  const known = new Set(keys);
  const KEY = String.raw`([a-zA-Z][a-zA-Z0-9_]*(?:\.[a-zA-Z0-9_]+)+)`;
  const literal = [
    new RegExp(String.raw`\bt\(\s*["']` + KEY + `["']`, "g"),
    new RegExp(String.raw`\b[a-z][A-Za-z]*Key\s*[:=]\s*["']` + KEY + `["']`, "g"),
  ];
  const missing = (file, text, patterns) => {
    const lines = text.split("\n");
    for (let i = 0; i < lines.length; i++) {
      for (const re of patterns) {
        for (const m of lines[i].matchAll(re)) {
          const key = m[1];
          if (/[._]$/.test(key) || known.has(key) || allowed(lines, i, "i18n-missing-key")) continue;
          report("i18n-missing-key", file, i + 1, `\`${key}\` n'existe pas dans en.json — elle s'afficherait telle quelle`);
        }
      }
    }
  };
  for (const f of front.filter((f) => !f.includes("i18n/locales"))) missing(f, read(f), literal);
  for (const f of rust) missing(f, read(f), [/"(errors\.[a-zA-Z0-9_]+)"/g]);
}

// --- 7. renvoi de spec dans une chaîne visible -------------------------------
// Trouvé en vrai : « contenu de base Kunos : déjà présent, non activable
// (§12bis.1). » s'affichait tel quel. Un numéro de section ne veut rien dire
// pour qui utilise l'app, et il périme en silence — celui-là désignait une
// section disparue depuis longtemps. Le renvoi appartient au commentaire du
// code, jamais au libellé ; c'est aussi ce que dit la règle « un libellé
// d'écran n'explique jamais son propre fonctionnement ».
for (const locale of ["fr", "en", "it", "de", "es", "pt"]) {
  const file = `src/lib/i18n/locales/${locale}.json`;
  const walk = (o, path) => {
    for (const k in o) {
      const q = path ? `${path}.${k}` : k;
      if (o[k] && typeof o[k] === "object") walk(o[k], q);
      else if (typeof o[k] === "string" && /§[0-9]/.test(o[k])) {
        report("no-spec-ref-in-locale", file, 1, `\`${q}\` affiche un renvoi de spec`);
      }
    }
  };
  walk(JSON.parse(read(file)), "");
}

// --- 8. secret sur le point d'être versionné --------------------------------
// **Le dépôt est public.** Un jeton poussé sur GitHub est moissonné par des
// robots en quelques secondes, et le retirer d'un commit ultérieur ne le
// dépublie pas : il reste dans l'historique, et il est déjà copié ailleurs. Le
// seul remède qui vaille est de ne jamais l'écrire — d'où un contrôle **avant**
// le commit plutôt qu'une consigne qu'on relit quand on y pense.
//
// Deux familles, et la première seule est sûre à 100 % : les jetons qui portent
// leur propre préfixe (`ghp_`, `sk-ant-`, `AKIA`…) ne ressemblent à rien
// d'autre. La seconde — une affectation dont le nom dit « secret » et dont la
// valeur est longue — attrape le cas courant sans prétendre à l'exhaustivité.
// Un contrôle qui ne voit pas tout vaut mieux qu'aucun ; il ne dispense pas de
// faire attention.
{
  const SECRETS = [
    [/\bghp_[A-Za-z0-9]{20,}/, "jeton GitHub"],
    [/\bgithub_pat_[A-Za-z0-9_]{20,}/, "jeton GitHub (fine-grained)"],
    [/\bsk-ant-[A-Za-z0-9_-]{20,}/, "clé API Anthropic"],
    [/\bsk-[A-Za-z0-9]{32,}/, "clé API (format OpenAI)"],
    [/\bAKIA[0-9A-Z]{16}\b/, "clé d'accès AWS"],
    [/\bxox[baprs]-[A-Za-z0-9-]{10,}/, "jeton Slack"],
    [/-----BEGIN [A-Z ]*PRIVATE KEY-----/, "clé privée"],
    [
      /\b(?:api[_-]?key|secret|password|passwd|token|credential)\s*[:=]\s*["'][^"'\s]{12,}["']/i,
      "affectation qui ressemble à un secret",
    ],
  ];
  // Le fichier de licences est généré, les verrous sont pleins de hachages : ni
  // l'un ni l'autre ne contient de secret, et tous deux déclencheraient le
  // motif d'affectation.
  const SKIP = /package-lock\.json$|Cargo\.lock$|generated\/|refs-baseline\.json$|check-conventions/;

  for (const f of ls(".").filter((f) => !SKIP.test(f))) {
    let lines;
    try {
      lines = read(f).split("\n");
    } catch {
      continue; // binaire ou illisible : rien à y lire de toute façon
    }
    for (let i = 0; i < lines.length; i++) {
      if (lines[i].length > 4000) continue; // ligne minifiée ou encodée
      for (const [re, what] of SECRETS) {
        if (re.test(lines[i]) && !allowed(lines, i, "no-secret")) {
          report("no-secret", f, i + 1, `${what} — ne jamais versionner, le dépôt est public`);
          break;
        }
      }
    }
  }

  // Un fichier dont le **nom** annonce un secret n'a rien à faire ici, même
  // vide : c'est le plus souvent un certificat ou un `.env` déposé « le temps
  // d'un essai ».
  const RISKY = /\.(pfx|p12|pem|key|keystore|jks|ppk)$|(^|\/)\.env(\.|$)|(^|\/)(secrets?|credentials?)\./i;
  for (const f of ls(".")) {
    if (RISKY.test(f)) report("no-secret-file", f, 1, "fichier de secret ou de certificat");
  }
}

// --- 9. tout `docs/` est dans l'index ---------------------------------------
// `docs/README.md` promet de lister **tout** le dossier. Il ne le faisait pas :
// dix fichiers sur trente-trois y manquaient, et il renvoyait à un
// `archives.py` supprimé depuis. Un document que l'index ignore est un document
// que personne ne retrouvera — et c'est exactement ce qui est arrivé aux six
// instructions de l'écran de session, restées hors du dépôt des mois durant.
{
  const index = read("docs/README.md");
  for (const entry of readdirSync("docs")) {
    if (entry === "README.md") continue;
    if (!index.includes(entry)) {
      report("docs-index-incomplete", "docs/README.md", 1, `\`${entry}\` n'est pas dans l'index`);
    }
  }
  // Et l'inverse : un fichier cité mais absent. `acmm-spec.md` a survécu des
  // mois dans l'index après son renommage en `SPEC.md`.
  const present = new Set(readdirSync("docs"));
  for (const m of index.matchAll(/`([A-Za-z0-9._-]+\.(?:md|html|json|py))`/g)) {
    const name = m[1];
    // Les noms cités comme « anciens » ou hors `docs/` sont dans la prose, pas
    // dans une entrée d'index : on ne réclame que ceux annoncés en gras.
    if (!present.has(name) && index.includes(`**\`${name}\`**`)) {
      report("docs-index-incomplete", "docs/README.md", 1, `\`${name}\` est cité mais n'existe pas`);
    }
  }
}

// --- 10. Story ne fuit pas dans le reste de l'app -----------------------------
// Story Mode est un chantier long, construit sur `main` derrière un drapeau
// plutôt que sur une branche (`CLAUDE.md`, « Chantiers longs derrière un
// drapeau »). Le drapeau cache un écran, pas du code : ce qui empêche le
// chantier de casser ce que les utilisateurs voient, c'est que **rien d'autre
// ne dépend de lui**. Story peut importer l'app ; l'app n'importe Story que par
// les coutures listées ici. En ajouter une est permis, mais se voit dans le
// diff de ce fichier — jamais un import de passage au milieu d'un écran.
{
  const FRONT_SEAMS = [
    "src/lib/components/shell/AppShell.svelte", // l'aiguillage, chargement paresseux
    "src/lib/components/shell/NavRail.svelte", // l'entrée du rail et son `when`
    "src/lib/shell/shellServices.ts", // l'option de ligne de commande, lue au démarrage
  ];
  const RUST_SEAMS = [
    "src-tauri/src/lib.rs", // `mod story;` et `invoke_handler`
    "src-tauri/src/commands/mod.rs",
    "src-tauri/src/commands/story.rs",
    "src-tauri/src/startup.rs", // le guet du jeu : la fin d'une session d'histoire
  ];
  const inStory = (f) =>
    f.startsWith("src/lib/story/") ||
    f.startsWith("src/lib/components/story/") ||
    f.startsWith("src-tauri/src/story/");
  // Le code seul, pas ses commentaires : nommer `$lib/story/access.ts` dans
  // une doc n'est pas en dépendre — le premier jet a crié sur `storage.ts`.
  const check = (files, seams, re, message) => {
    for (const f of files) {
      if (inStory(f) || seams.includes(f)) continue;
      const lines = read(f).split("\n");
      for (let i = 0; i < lines.length; i++) {
        const code = lines[i].replace(/\/\/.*$/, "");
        if (re.test(code) && !allowed(lines, i, "story-isolation")) report("story-isolation", f, i + 1, message);
      }
    }
  };
  check(
    front,
    FRONT_SEAMS,
    // `from "…"`, `import("…")` et l'import nu `import "…"`.
    /(\bfrom\s*|\bimport\s*\(?\s*)["']\$lib\/(components\/)?story\//,
    "l'app n'importe pas Story hors de ses coutures (`CLAUDE.md`, « Chantiers longs derrière un drapeau »)",
  );
  check(
    rust,
    RUST_SEAMS,
    /\b(crate|super|commands)::story\b/,
    "le backend n'appelle pas `story` hors de ses coutures (`CLAUDE.md`, « Chantiers longs derrière un drapeau »)",
  );
}

// --- 12. system dialogs ------------------------------------------------------
// The boxes of `plugin-dialog` and of the browser ignore the theme, the zoom and
// the gamepad. `askConfirm`/`askChoice`/`notify` of `$lib/shell/dialog.svelte`
// replace them; only the file pickers (`open`, `save`) stay the system's.
for (const f of front.filter((f) => !f.endsWith(".test.ts"))) {
  const src = read(f);
  const lines = src.split("\n");
  const re =
    /import\s*\{[^}]*\b(?:confirm|ask|message)\b[^}]*\}\s*from\s*["']@tauri-apps\/plugin-dialog["']|\bwindow\.(?:alert|confirm|prompt)\s*\(|(?<![.\w$]|function )(?:alert|confirm|prompt)\((?!\s*\))/g;
  for (const m of src.matchAll(re)) {
    const i = src.slice(0, m.index).split("\n").length - 1;
    if (!allowed(lines, i, "no-native-dialog"))
      report("no-native-dialog", f, i + 1, "fenêtre du système — `askConfirm`, `askChoice` ou `notify` de `$lib/shell/dialog.svelte`");
  }
}

// --- 13. order of the buttons ------------------------------------------------
// The way out on the left, what goes ahead on the right (SPEC §6). Only the
// case that cannot be mistaken: a primary button directly followed by one whose
// label is a way out.
for (const f of front.filter((f) => f.endsWith(".svelte"))) {
  const src = read(f);
  const lines = src.split("\n");
  const re =
    /<button\b(?:(?!<\/button)[\s\S])*?\bbtn-primary\b(?:(?!<\/button)[\s\S])*<\/button\s*>\s*<button\b(?:(?!<\/button)[\s\S])*?\bt\("[\w.]*\.(?:cancel|discard|dismiss|ignore|close)"/g;
  for (const m of src.matchAll(re)) {
    const i = src.slice(0, m.index).split("\n").length - 1;
    if (!allowed(lines, i, "button-order"))
      report("button-order", f, i + 1, "« Annuler » se place à gauche, avant le bouton qui valide");
  }
}

// --- Rapport ----------------------------------------------------------------

if (!violations.length) {
  console.log("[conventions] rien à signaler");
  process.exit(0);
}

const byRule = new Map();
for (const v of violations) byRule.set(v.rule, [...(byRule.get(v.rule) ?? []), v]);

console.error(`[conventions] ${violations.length} écart(s) :\n`);
for (const [rule, list] of byRule) {
  console.error(`  ${rule} (${list.length})`);
  for (const v of list.slice(0, 12)) console.error(`    ${v.file}:${v.line} — ${v.message}`);
  if (list.length > 12) console.error(`    … et ${list.length - 12} de plus`);
  console.error("");
}
console.error("Exception légitime : `// conventions: allow <règle>` sur la ligne ou juste au-dessus.");
process.exit(1);
