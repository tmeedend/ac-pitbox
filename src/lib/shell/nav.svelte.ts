// État de navigation partagé + sélection de session (SESSION§1). La bibliothèque EST
// le sélecteur : ouvrir une voiture/un circuit le définit comme choix de session,
// affiché en permanence dans le bloc SESSION de la barre latérale (SESSION§1).

import { tick } from "svelte";
import { invoke } from "@tauri-apps/api/core";
import { StorageKey } from "$lib/storage";
import { durableWriter, type WriteFailure } from "$lib/durableWrite.svelte";
import { getUiPrefs, setUiPrefs } from "$lib/uiPrefs.svelte";
import type { SavedSession } from "$lib/launch/savedSessions";
import { FEATURE_CHAMPIONSHIPS } from "$lib/features";

export interface LaunchPrefill {
  kind: "Car" | "Track";
  id: string;
  name: string;
}

/** Action demandée depuis la sélection groupée de la bibliothèque voitures
 * (§6.3ter) : envoyer les mods sélectionnés comme adversaires de la session
 * course courante. "set" vide la liste d'adversaires existante ; "add" la
 * complète. Consommée par Launch.svelte une fois monté et prêt (même schéma
 * que `autoLaunch`). */
export interface OpponentsAction {
  mode: "set" | "add";
  carIds: string[];
}

/** Élément sélectionné pour la session (voiture ou circuit). */
export interface SessionPick {
  id: string;
  name: string;
  meta: string;
  /** Voiture : preview du skin choisi ; circuit : photo illustratrice (fond). */
  preview: string | null;
  /** Circuit : layout choisi. */
  layout: string | null;
  /** Voiture : id du skin choisi (mémorisé par voiture). */
  skin: string | null;
  /** Circuit : tracé à superposer à la photo dans le bloc Session. */
  outline: string | null;
}

/** Ancien mécanisme (avant fix, voir plus bas) : lu une seule fois pour
 * migrer les choix déjà faits, jamais réécrit. `localStorage` n'est pas
 * garanti synchrone sur disque côté WebView2 — fermer l'app juste après un
 * clic pouvait perdre la sélection la plus récente (bug réel : le circuit,
 * choisi typiquement juste avant de fermer, ne survivait presque jamais à
 * un redémarrage, contrairement à la voiture choisie plus tôt). */
function loadLegacy(key: string): SessionPick | null {
  try {
    const raw = localStorage.getItem(key);
    return raw ? (JSON.parse(raw) as SessionPick) : null;
  } catch {
    return null;
  }
}

interface SessionPicks {
  car: SessionPick | null;
  track: SessionPick | null;
}

/** Persistance durable (§7.4) : fichier écrit côté Rust (`session_state.rs`,
 * `std::fs::write` synchrone) plutôt que `localStorage` — voir `loadLegacy`
 * pour le pourquoi du changement. */
function loadPicks(): Promise<SessionPicks> {
  return invoke<SessionPicks>("get_session_picks").catch(() => ({ car: null, track: null }));
}

// Retried once, then shown on screen (`PrefsToast`): see `durableWrite.svelte.ts`.
const picksWriter = durableWriter<SessionPicks>("save_session_picks", (picks) =>
  invoke<void>("save_session_picks", { picks }),
);

function savePicks(picks: SessionPicks): void {
  picksWriter.save(picks);
}

/** A write of the session pair that did not reach the disk, and since when. */
export function sessionPicksWriteFailure(): WriteFailure {
  return picksWriter.failure;
}

export const nav = $state<{
  section: string;
  prefill: LaunchPrefill | null;
  /** Demande d'ouverture d'une fiche détail depuis une vue transversale (§8.3). */
  openMod: string | null;
  /** Livrée à **montrer** en ouvrant la fiche d'une voiture, posée par
   * l'inventaire quand on y clique une livrée (REFONTE§4.2).
   *
   * Montrer, et rien d'autre : surtout pas `selectSkin`, qui écrit la livrée
   * préférée **et** le choix de session. Aller voir une livrée depuis
   * l'inventaire changerait alors en silence la voiture qui partira en
   * session — décider à la place de l'utilisateur sur un geste qui ne
   * demandait qu'à regarder. */
  openSkin: string | null;
  /** Tab to show when the sheet opens — from a link that leads to one part of
   * it (the in-game failures list leads to Media and documents). Consumed. */
  openTab: "media" | null;
  /** Terme de recherche à appliquer à la bibliothèque (ex. filtrer par pack, §4.4). */
  search: string | null;
  /** Duo de session courant (SESSION§1) — la bibliothèque le met à jour à l'ouverture. */
  sessionCar: SessionPick | null;
  sessionTrack: SessionPick | null;
  /** Id du mod affiché en fiche pleine page (Library), ou null si aucune n'est
   * ouverte — centralisé ici (plutôt que local à Library) pour que la
   * navigation manette globale (`gamepadNav.ts`) sache si elle doit céder la main
   * gauche/droite au visualiseur (mod précédent/suivant) et gérer B = fermer.
   *
   * On the `championships` screen, the championship open on top of the list
   * (CHAMP§14.2), and `openPack` its round (CHAMP§14.3): the same stack of
   * sheets, so the history, the "←" and the B button serve them unchanged. */
  openFull: string | null;
  /** Nom du pack affiché en fiche pleine page (§4.4), ou `null`. Posé par
   * dessus `openFull` plutôt qu'à sa place : fermer la fiche du pack ramène
   * à la fiche du mod d'où l'on venait, ce qui est le chemin normal pour y
   * arriver. */
  openPack: string | null;
  /** A car's page laid over the screen of `section` (CHAMP§7): the screen stays
   * mounted under it, hidden, so closing it gives back the very place one was
   * at, choices not saved yet included. Not a screen of the history: the way
   * back closes it before going anywhere (`navHistory.ts`). */
  overCar: { id: string; skin: string | null; section: string } | null;
  /** Qui consomme les entrées manette en exclusivité, ou `null` si personne
   * (cas normal : c'est la navigation globale de `gamepadNav.ts` qui les lit).
   *
   * - `"lightbox"` : visionneuse plein écran ouverte (galerie Screenshots/
   *   Backgrounds, §6.1) — elle gère elle-même gauche/droite/B ; sans ce
   *   drapeau, une même pression ferait à la fois défiler les images ET
   *   changer de mod, ou fermerait la fiche entière au lieu de la visionneuse.
   * - `"controller"` : panneau de configuration du périphérique (§7.4) — sa
   *   zone d'essai consomme les entrées du périphérique en cours de
   *   calibration ; sans ça, « haut » validerait un bouton derrière le
   *   panneau.
   *
   * Un seul drapeau pour les deux plutôt qu'un booléen par cas : un deuxième
   * drapeau parallèle finit toujours par être oublié dans l'une des trois
   * lectures (`gamepadNav.ts`, `Library.svelte::navigateFull`, ici). */
  inputCapture: "lightbox" | "controller" | null;
  /** Demande de lancement immédiat (bouton rouge « Démarrer la session » de
   * la barre latérale) : posée avant de naviguer vers l'écran de réglages,
   * consommée par Launch.svelte une fois monté et prêt (mêmes réglages que
   * s'ils avaient été ouverts normalement — dernier preset du type courant). */
  autoLaunch: boolean;
  /** Action « adversaires » en attente (§6.3ter), posée depuis la sélection
   * groupée de la bibliothèque voitures. */
  opponentsAction: OpponentsAction | null;
  /** Onglet à ouvrir dans l'écran Réglages, posé avant d'y naviguer et
   * consommé par `Settings.svelte` une fois monté — même schéma que
   * `autoLaunch`. Sert au raccourci « régler l'aperçu » de la fiche voiture,
   * qui doit tomber directement sur l'onglet Aperçu et non sur Général. */
  settingsTab: string | null;
  /** A sheet to open on arrival on the Apps or Extras screen, set by a screen
   * that names an element without owning its sheet - the game folder's
   * "open the sheet" (DOSSIER§8.2). Read and cleared by the arriving screen,
   * like `openSkin`. */
  openSheet: { kind: "app" | "other" | "sound" | "skin"; id: string } | null;
  /** The launch whose result the `result` screen shows (RESULTAT§4), set
   * when the game closes after a session of the user's. */
  resultLaunch: number | null;
  /** `resultLaunch` is a championship round's: its result is the
   * championship's screen, out of the session zone (CHAMP§14.4). */
  resultChampionship: boolean;
  /** The recorded session the `result` screen shows when opened from the
   * history (RESULTAT§7.4); `resultLaunch` wins when both are set. */
  resultSession: number | null;
  /** A session to load in the settings screen ("Edit", RESULTAT§8), consumed
   * by `Launch.svelte` once ready, like `autoLaunch`. */
  loadSession: { session: SavedSession; notes: string[] } | null;
}>({
  resultLaunch: null,
  resultChampionship: false,
  resultSession: null,
  loadSession: null,
  section: "cars",
  prefill: null,
  settingsTab: null,
  openSheet: null,
  openMod: null,
  openSkin: null,
  openTab: null,
  search: null,
  // Hydraté juste en dessous, de façon asynchrone (lecture fichier côté
  // Rust) : reste `null` le temps d'un aller-retour IPC au tout premier
  // rendu, comme le zoom/la langue (`getConfig()` dans `shellServices.ts`).
  sessionCar: null,
  sessionTrack: null,
  openFull: null,
  openPack: null,
  overCar: null,
  inputCapture: null,
  autoLaunch: false,
  opponentsAction: null,
});

/** Settled once the session pair is read: the start screen waits for it
 * (`restoreStartScreen`), so a session screen does not open on an empty pair. */
const picksLoaded = loadPicks().then((picks) => {
  // Repli sur l'ancien `localStorage` seulement si le nouveau fichier n'a
  // rien pour cette entité (première ouverture après la mise à jour) — et
  // dans ce cas, persiste tout de suite au nouvel endroit pour ne plus
  // jamais redépendre de `localStorage`.
  const car = picks.car ?? loadLegacy(StorageKey.sessionCar);
  const track = picks.track ?? loadLegacy(StorageKey.sessionTrack);
  nav.sessionCar = car;
  nav.sessionTrack = track;
  if ((car && !picks.car) || (track && !picks.track)) {
    savePicks({ car, track });
  }
});

/** Définit le choix de session (persisté) — appelé à l'ouverture d'un mod (SESSION§1). */
export function pickSession(kind: "Car" | "Track", pick: SessionPick): void {
  if (kind === "Car") {
    nav.sessionCar = pick;
  } else {
    nav.sessionTrack = pick;
  }
  savePicks({ car: nav.sessionCar, track: nav.sessionTrack });
}

/** Pose une action « adversaires » à destination de l'écran de session (§6.3ter). */
export function queueOpponentsAction(mode: "set" | "add", carIds: string[]): void {
  nav.opponentsAction = { mode, carIds };
}

// --- Garde de navigation (§11) ---
// Un écran avec des modifications non enregistrées (ex. Réglages, zoom/langue
// appliqués en aperçu live avant la sauvegarde) peut poser une garde : avant
// tout changement de section, on lui laisse la main pour proposer
// d'enregistrer ou d'annuler, plutôt que de quitter en silence en laissant
// un état incohérent (aperçu appliqué mais jamais sauvegardé).
let sectionGuard: (() => Promise<boolean>) | null = null;

/** Posée par l'écran courant à son montage, retirée à son démontage. */
export function setSectionGuard(guard: (() => Promise<boolean>) | null): void {
  sectionGuard = guard;
}

/** Seul point d'entrée pour changer de section — respecte la garde posée.
 * Renvoie `true` si la navigation a bien eu lieu (utile pour enchaîner une
 * action, ex. ouvrir un mod précis, seulement si on a effectivement changé
 * d'écran). */
export async function requestSection(id: string): Promise<boolean> {
  if (sectionGuard) {
    const ok = await sectionGuard();
    if (!ok) return false;
  }
  nav.section = id;
  // `openFull` n'est jamais remis à zéro par la fiche pleine page elle-même
  // en quittant (seul son bouton "retour" le fait) : sans ce reset, changer
  // de section par un autre chemin (ex. « Changer » dans la colonne de session)
  // laisse l'id traîner, et la bibliothèque fraîchement montée (potentiellement
  // d'un AUTRE type — voiture vs circuit) le rouvre tel quel, comme s'il lui
  // appartenait. Bug réel : ouvrir un circuit puis basculer vers les voitures
  // sans en avoir choisi une rouvrait la fiche du circuit en tant que voiture
  // (aperçu 3D lancé avec l'id du circuit → crash natif d'acShowroom.exe).
  nav.openFull = null;
  nav.openPack = null;
  nav.overCar = null;
  return true;
}

/** What had the focus when the car's page opened, given back when it closes. */
let beforeCarPage: HTMLElement | null = null;

/** Lays a car's page over the current screen, on `skin` when one is given. */
export function openCarPage(id: string, skin: string | null): void {
  beforeCarPage = document.activeElement as HTMLElement | null;
  nav.overCar = { id, skin, section: nav.section };
}

/** The car's page on display: one left behind by a change of section is not. */
export function carPage(): { id: string; skin: string | null } | null {
  return nav.overCar?.section === nav.section ? nav.overCar : null;
}

/** Closes it; false when there was none to close. */
export function closeCarPage(): boolean {
  if (!carPage()) return false;
  nav.overCar = null;
  void tick().then(() => beforeCarPage?.focus({ preventScroll: true }));
  return true;
}

// --- The session zone (SPEC §7.2) ---
//
// The session column is not permanent furniture: it is shown only on the
// screens that choose or tune what will be launched, and its width goes back to
// the screen everywhere else. The zone has two doors on the rail — the library,
// where one also manages one's mods, and the session, which opens on the gallery
// of its types. A single entry hid one of the two trades whatever its name. The
// other parts (driver, opponents) have none: the column's own cards open them.

/** The screens the `Cars & tracks` rail entry covers. */
export const LIBRARY_SCREENS: readonly string[] = ["cars", "tracks"];

/** The screens the `Session` rail entry covers: the gallery of session types
 * (`session`), then what is reached from it and from the column. */
export const SESSION_SCREENS: readonly string[] = ["session", "race", "driver", "result", "history"];

/** Screens on which the session column is shown. `result` is the screen of
 * the session just driven, shown when the game closes (RESULTAT§4), and
 * history the sessions driven (RESULTAT§7): in the zone, so the column stays. */
export const SESSION_ZONE: readonly string[] = [...LIBRARY_SCREENS, ...SESSION_SCREENS];

/** The session zone's screens that are moments, not places: never reopened
 * at startup (RESULTAT§7.1). */
const MOMENTS: readonly string[] = ["result", "history"];

export function inSessionZone(section: string): boolean {
  return SESSION_ZONE.includes(section) && !(section === "result" && nav.resultChampionship);
}

/** The section the rail shows active: the result of a championship round is
 * the championship's (CHAMP§14.4), not the session's. */
export function railSection(): string {
  return nav.section === "result" && nav.resultChampionship ? "championships" : nav.section;
}

/** The library the `Cars & tracks` rail entry returns to: the last one consulted.
 * Stored with the screen (`rememberScreen`): an app reopened on its settings
 * must still send `Cars & tracks` back to the tracks if that is where the user was. */
let lastLibrary: "cars" | "tracks" = "cars";

/** Opens the last library consulted (the `Cars & tracks` rail entry). */
export function openLibrary(): Promise<boolean> {
  return requestSection(lastLibrary);
}

/** Opens the gallery of session types (the `Session` rail entry, the
 * controller's Start button from outside the zone). */
export function openSessionGallery(): Promise<boolean> {
  return requestSection("session");
}

// --- The two tabbed rail entries (SPEC §7.2quater, DOSSIER§3.1) ---
//
// The former Workshop gathered two trades with nothing in common: sorting the
// library (rules, no write to the disk) and handling files (import, profiles,
// repair). It is split into two entries of the same shape, each tab being a
// section of its own - so the `requestSection("import")` calls spread across
// the app keep landing on the right tab without knowing which screen holds it.

/** How the library is sorted: rules, and the three taxonomy tabs (TAXO§6). */
export const SORTING_TABS: readonly string[] = ["rules", "brands", "categories", "classes", "countries"];
/** What is on the disk: mods coming in, bulk activation, repair, and the game
 * folder as it is (DOSSIER§3.1). */
export const FILES_TABS: readonly string[] = ["import", "profiles", "maintenance", "gamefolder"];

/** The tabs of the tabbed screen `section` belongs to, or `null` when it is
 * not one of them. The first tab is the one the rail entry opens. */
export function tabGroupOf(section: string): readonly string[] | null {
  if (SORTING_TABS.includes(section)) return SORTING_TABS;
  if (FILES_TABS.includes(section)) return FILES_TABS;
  return null;
}

// --- The start screen (SPEC §7.2) ---
//
// The app reopens on the screen it was closed on. Only the section: an open
// sheet is not restored (the mod may be gone, and a sheet is a moment, not a
// place), nor Big Picture.

/** Every section `AppShell` shows. A stored screen outside it - renamed or
 * removed by an update - falls back to the car library. */
const KNOWN_SECTIONS: readonly string[] = [
  ...SESSION_ZONE.filter((s) => !MOMENTS.includes(s)),
  "apps",
  "others",
  "online",
  ...(FEATURE_CHAMPIONSHIPS ? ["championships"] : []),
  ...SORTING_TABS,
  ...FILES_TABS,
  "settings",
  "about",
];

const isLibrary = (s: string | null): s is "cars" | "tracks" => s === "cars" || s === "tracks";

/** What `ui_prefs.json` holds, so an unchanged screen is not rewritten. */
let stored: { section: string | null; library: string | null } = { section: null, library: null };

/** Puts back the screen the app was closed on. Called once, before the shell
 * is mounted, so its first frame is that screen - not the car library
 * flashing by, with its listing started for nothing. Waits for the session
 * pair too: until now no session screen could open before it was read, and
 * the Driver screen would otherwise say "no car" for a moment. */
export async function restoreStartScreen(): Promise<void> {
  const [prefs] = await Promise.all([getUiPrefs([StorageKey.navSection, StorageKey.navLibrary]), picksLoaded]);
  stored = { section: prefs[StorageKey.navSection], library: prefs[StorageKey.navLibrary] };
  if (isLibrary(stored.library)) lastLibrary = stored.library;
  if (stored.section && KNOWN_SECTIONS.includes(stored.section)) nav.section = stored.section;
}

/** Called on every screen change (an effect of `AppShell`): the screen to
 * reopen on, and the library `Cars & tracks` returns to. */
export function rememberScreen(section: string): void {
  if (!KNOWN_SECTIONS.includes(section)) return;
  if (isLibrary(section)) lastLibrary = section;
  if (stored.section === section && stored.library === lastLibrary) return;
  stored = { section, library: lastLibrary };
  void setUiPrefs({ [StorageKey.navSection]: section, [StorageKey.navLibrary]: lastLibrary });
}

/**
 * Change de section **et** ouvre une fiche, d'un seul tenant.
 *
 * `requestSection` remet `openFull` à zéro, et l'appelant qui la pose juste
 * après le fait forcément dans un autre tour de boucle — l'`await` le garantit.
 * L'observateur d'historique (`navHistory.ts`) voit donc passer un écran
 * intermédiaire que personne n'a regardé : la liste de la section d'arrivée.
 * Revenir en arrière ramenait à cette liste au lieu de l'écran d'où l'on
 * venait — signalé depuis l'inventaire des compléments.
 *
 * Les deux écritures d'affilée, sans `await` entre elles, n'en font qu'un seul
 * état observable.
 */
export async function openInSection(section: string, openFull: string, openPack: string | null = null): Promise<boolean> {
  if (sectionGuard) {
    const ok = await sectionGuard();
    if (!ok) return false;
  }
  nav.section = section;
  nav.openFull = openFull;
  nav.openPack = openPack;
  nav.overCar = null;
  return true;
}
