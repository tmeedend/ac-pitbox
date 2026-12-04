// Petits réglages d'interface encore épars (§7.4/§11) : vue galerie/tableau
// et tri de la bibliothèque, filtres, regroupement/tri de la vue
// transversale, mode copier/déplacer à l'import, tags de fichier affichés,
// skin/layout préféré par mod. Persistance durable (`ui_prefs.json`, écrit
// côté Rust en synchrone), pas `localStorage` — `localStorage` n'est pas
// garanti synchrone sur disque côté WebView2, ce qui perdait ces réglages à
// la fermeture de l'app plutôt qu'au moment du changement (bug réel constaté :
// la vue galerie/tableau ne survivait pas à un redémarrage). Même mécanisme
// que `session_state.rs`/`saved_sessions.ts`/`columns.ts`.
//
// `.svelte.ts` (pas juste `.ts`) : le cache est un `$state` plutôt qu'une
// variable de module ordinaire — `preferred.ts` le lit de façon *synchrone*
// depuis des expressions de template (`{@const}` par carte de la bibliothèque,
// potentiellement des centaines) ; une variable de module plate ne
// déclencherait aucun re-rendu quand le chargement asynchrone se termine, la
// préférence resterait invisible jusqu'au prochain rendu déclenché par autre
// chose (bug réel évité, pas seulement une préférence de style).
import { untrack } from "svelte";
import { invoke } from "@tauri-apps/api/core";
import { invokeSafe } from "./invokeSafe";

const PREFIX = "pitbox.";
// Clés qui vivent déjà dans un fichier Rust dédié (session, presets de
// lancement, sessions enregistrées, colonnes de bibliothèque) : jamais les
// reprendre ici, sous peine de dupliquer une donnée déjà migrée par son
// propre module, ou d'écraser sa version faisant foi avec une copie plus
// ancienne encore traînant en `localStorage`.
const EXCLUDED_PREFIXES = [
  `${PREFIX}session.`,
  `${PREFIX}launchSel`,
  `${PREFIX}launchPresets`,
  `${PREFIX}savedSessions`,
  `${PREFIX}cols.`,
];

/** Migration en bloc (une fois pour toutes les clés, pas une par une) : toute
 * clé `pitbox.*` encore en `localStorage` (hors celles exclues ci-dessus) est
 * reprise telle quelle — valeur brute, jamais réinterprétée ici, chaque
 * appelant continue de la (dé)sérialiser exactement comme il le faisait avec
 * `localStorage.getItem`. */
function migrateLegacyLocalStorage(): Record<string, string> {
  const migrated: Record<string, string> = {};
  for (let i = 0; i < localStorage.length; i++) {
    const key = localStorage.key(i);
    if (!key || !key.startsWith(PREFIX)) continue;
    if (EXCLUDED_PREFIXES.some((p) => key.startsWith(p))) continue;
    const value = localStorage.getItem(key);
    if (value != null) migrated[key] = value;
  }
  return migrated;
}

/**
 * Écrit le fichier, **sans repli silencieux**.
 *
 * `invokeSafe` était employé ici comme pour les lectures : au bout de cinq
 * secondes il rendait la main comme si tout allait bien. Sur une lecture c'est
 * un bon compromis (un réglage manquant vaut mieux qu'un écran figé) ; sur une
 * écriture c'est la perte de donnée elle-même, déguisée en succès. Constaté :
 * `ui_prefs.json` inchangé pendant six heures d'utilisation, alors que
 * favoris, tenues et corps de pilote étaient adoptés — tout vivait en mémoire
 * et rien n'atteignait le disque. Personne ne l'a vu avant un redémarrage.
 *
 * L'appel n'a donc plus de délai : une écriture lente reste une écriture, et
 * rien à l'écran ne l'attend (tous les appelants sont en `void`). Un échec
 * réel est **réessayé une fois** — un fichier verrouillé une seconde par un
 * antivirus est le cas courant — puis journalisé sans être caché.
 */
async function persist(all: Record<string, string>): Promise<void> {
  try {
    await invoke<void>("save_ui_prefs", { prefs: all });
    failure.since = null;
  } catch (first) {
    console.error("save_ui_prefs : premier essai échoué, nouvelle tentative", first);
    try {
      await invoke<void>("save_ui_prefs", { prefs: all });
      failure.since = null;
    } catch (second) {
      console.error("save_ui_prefs : réglages non enregistrés sur disque", second);
      failure.since ??= Date.now();
      failure.reason = String(second);
    }
  }
}

/** Une écriture qui n'atteint pas le disque, et depuis quand.
 *
 * **Elle se voit à l'écran** (`PrefsToast`), et c'est le vrai enseignement de
 * ce bug : un réglage perdu en silence ne se découvre qu'au redémarrage
 * suivant, quand plus personne ne peut relier la perte au geste qui l'a
 * causée. Un `console.error` ne suffit pas — personne n'ouvre la console d'une
 * app empaquetée. */
const failure = $state<{ since: number | null; reason: string }>({ since: null, reason: "" });

export function prefsWriteFailure(): { since: number | null; reason: string } {
  return failure;
}

// Chargé une seule fois pour toute la session (plusieurs composants lisent
// des clés différentes du même fichier) : un seul aller-retour Rust, les
// lectures suivantes retombent sur le cache en mémoire.
// `.raw` : jamais de mutation en profondeur, `cache` est toujours remplacé en
// bloc (`cache = updated`) — pas besoin (ni souhaitable) que Svelte proxifie
// récursivement chaque valeur du Record à chaque lecture/écriture.
let cache = $state.raw<Record<string, string> | null>(null);
let loadPromise: Promise<Record<string, string>> | null = null;
/** The file was really read. Until it is, the screen runs on defaults and
 * nothing is written: each write is a whole object, and one built on a failed
 * read would erase every setting (golden rule 6). */
let readFromDisk = false;

function ensureLoaded(): Promise<Record<string, string>> {
  if (cache) return Promise.resolve(cache);
  if (!loadPromise) {
    loadPromise = invokeSafe<Record<string, string> | null>("get_ui_prefs", undefined, null).then(
      async (fromRust) => {
        if (fromRust === null) {
          // Slow or failed read: defaults for now, `enqueue` reads again.
          cache = {};
          return cache;
        }
        readFromDisk = true;
        if (Object.keys(fromRust).length > 0) {
          cache = fromRust;
          return fromRust;
        }
        // Rien côté Rust : premier démarrage après la mise à jour, ou tout
        // simplement premier lancement de l'app. Migre ce qu'il y a à migrer,
        // et persiste tout de suite pour ne plus jamais redépendre de
        // `localStorage` (même si la migration ne trouve rien : le fichier
        // existe désormais, on ne retentera pas la migration à chaque coup).
        const migrated = migrateLegacyLocalStorage();
        cache = migrated;
        await persist(migrated);
        return migrated;
      });
  }
  return loadPromise;
}

// Amorcé dès le premier import du module plutôt qu'à la première lecture :
// `peekUiPref` (lecture synchrone, `preferred.ts`) a besoin que le cache soit
// déjà chaud le plus tôt possible, pas seulement à la demande.
void ensureLoaded();

/** Lit un réglage — valeur brute telle que stockée, à charge de l'appelant de
 * la (dé)sérialiser comme il le faisait avec `localStorage.getItem`. */
export async function getUiPref(key: string): Promise<string | null> {
  const all = await ensureLoaded();
  return all[key] ?? null;
}

/** Lit plusieurs réglages d'un coup — pratique pour un écran qui a plusieurs
 * clés à restaurer à l'ouverture (filtres, tri…), un seul aller-retour. */
export async function getUiPrefs(keys: string[]): Promise<Record<string, string | null>> {
  const all = await ensureLoaded();
  return Object.fromEntries(keys.map((k) => [k, all[k] ?? null]));
}

/** Lecture synchrone, réactive : `null` tant que le cache n'a pas fini de
 * charger (fenêtre brève, cache amorcé dès l'import du module — même repli
 * transitoire que `nav.sessionCar`/`sessionTrack`, `null` jusqu'à leur
 * résolution asynchrone). Réservée aux appelants qui ne peuvent pas être
 * asynchrones (expressions de template) ; préférer `getUiPref` sinon. */
export function peekUiPref(key: string): string | null {
  return cache?.[key] ?? null;
}

/**
 * Toutes les écritures passent par ici, **en file**.
 *
 * Elles ne l'étaient pas, et ça perdait des réglages. `ensureLoaded()` rend
 * `Promise.resolve(cache)` en capturant `cache` **au moment de l'appel** :
 * deux `setUiPref` dans le même tick recevaient donc le même instantané
 * d'avant les deux écritures, et le second `cache = { ...all, … }` effaçait la
 * clé du premier. Bug réel : adopter un casque dans l'écran Pilote écrivait la
 * tenue *puis* la liste des récents, et la tenue disparaissait aussitôt —
 * l'écran clignotait sans rien retenir. Il dormait depuis longtemps, masqué
 * partout où l'appelant gardait sa propre copie en mémoire.
 *
 * Deux remèdes en un : la file sérialise les écritures, et chacune relit
 * `cache` **après** son attente au lieu de réutiliser l'instantané d'avant.
 * La file protège aussi le fichier — deux `save_ui_prefs` concurrents
 * pouvaient arriver dans le désordre et écraser le plus complet par le plus
 * ancien.
 *
 * `untrack` autour de la mise en file — pas juste par prudence, bug réel
 * trouvé ici. Un `async () => { await ensureLoaded(); ... }` s'exécute de
 * façon SYNCHRONE jusqu'à son premier `await` (sémantique standard des
 * fonctions async JS) — donc si l'écriture est déclenchée depuis un `$effect`
 * (cas des réglages auto-sauvegardés à chaque changement, ex. filtres de
 * `Library.svelte`), la lecture `if (cache)` au tout début d'`ensureLoaded`
 * s'exécutait encore dans le contexte réactif de CET effet, ce qui l'abonnait
 * silencieusement à `cache`. Le `cache = updated` qui suit redéclenchait alors
 * ce même effet, qui réécrivait, qui relisait `cache`… boucle infinie sans
 * qu'aucun des champs lus explicitement par l'effet n'ait changé (constaté :
 * 285 000+ appels, `save_ui_prefs` en rafale).
 */
let writing: Promise<void> = Promise.resolve();

function enqueue(mutate: (all: Record<string, string>) => Record<string, string> | null): Promise<void> {
  return untrack(() => {
    writing = writing
      .then(async () => {
        await ensureLoaded();
        if (!readFromDisk) {
          try {
            cache = await invoke<Record<string, string>>("get_ui_prefs");
            readFromDisk = true;
          } catch (e) {
            failure.since ??= Date.now();
            failure.reason = String(e);
            throw e;
          }
        }
        // `cache` relu ICI, après l'attente, et jamais l'instantané capturé
        // avant : c'est toute la correction.
        const next = mutate(cache ?? {});
        if (!next) return;
        cache = next;
        await persist(next);
      })
      // **Un maillon rompu ne casse pas la chaîne.** Sans ce `catch`, une seule
      // écriture en échec laisse `writing` rejetée, et tous les `.then` suivants
      // sont sautés : plus aucun réglage n'est jamais enregistré jusqu'au
      // prochain démarrage, sans le moindre signe à l'écran.
      .catch((e: unknown) => {
        console.error("ui_prefs : écriture abandonnée", e);
      });
    return writing;
  });
}

/** Écrit un réglage. L'appel ne s'attend pas : mêmes usages fire-and-forget
 * que `persistLaunchState`/`persistColumnsPrefs` ailleurs dans le projet. */
export function setUiPref(key: string, value: string): void {
  void enqueue((all) => ({ ...all, [key]: value }));
}

/** Writes several settings in one go, and **awaits the disk**. Two reasons to
 * exist next to `setUiPref`: a caller that saves five values (the 3D preview
 * sliders) would otherwise rewrite the whole file five times, and a caller
 * that displays "saved" has to know when it really is. */
export function setUiPrefs(entries: Record<string, string>): Promise<void> {
  return enqueue((all) => ({ ...all, ...entries }));
}

/** Drops a setting for good — for a key that has been read one last time and
 * replaced by something else (migration), or for a per-entity entry whose
 * absence *is* the information (aucune tenue choisie pour cette voiture).
 * Écrire une chaîne vide laisserait la clé traîner, et la prochaine migration
 * la retrouverait. */
export function removeUiPref(key: string): void {
  void enqueue((all) => {
    if (!(key in all)) return null;
    const next = { ...all };
    delete next[key];
    return next;
  });
}

/** Reads the file again after something else wrote it — a library import
 * (EXPORT§7.3) lays the other machine's `ui_prefs.json` in place, and this
 * module's copy would put the old one back at its next write. Queued like a
 * write: one waiting before it lands first, none after it can bring back the
 * old content. A failed read keeps the copy it has. */
export function reloadUiPrefs(): Promise<void> {
  return untrack(() => {
    writing = writing
      .then(async () => {
        cache = await invoke<Record<string, string>>("get_ui_prefs");
        readFromDisk = true;
      })
      .catch((e: unknown) => {
        console.error("ui_prefs: reload abandoned", e);
      });
    return writing;
  });
}
