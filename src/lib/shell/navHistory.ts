// Back/forward history for the app's screens (§7.2bis), driven by the two
// side buttons of the mouse.
//
// What a "screen" is: the section shown by `AppShell` plus the sheets stacked
// on top of it (`openFull`, then `openPack`). That triple is the whole visible
// address of the app — everything else in `nav` is either a transient request
// consumed by the screen it was meant for (`openMod`, `search`, `autoLaunch`,
// `settingsTab`) or state that belongs to a screen rather than naming one.
//
// **Screens are observed, not declared.** A dozen places set `nav.openFull` or
// call `requestSection` — a card's double-click, the context menu, the gamepad,
// a transversal view, the sidebar. Asking each of them to also push a history
// entry would mean the history is wrong the day someone adds a thirteenth. So
// the history watches the triple change (the effect lives in `AppShell`) and
// records what it sees, which no new caller can forget to do.
import { tick } from "svelte";
import { closeCarPage, nav, requestSection } from "./nav.svelte";
import { ScreenHistory, type Screen } from "./screenHistory";

/** Enough to walk back through a browsing session, small enough that the list
 * is never worth thinking about. Never persisted: an app reopened tomorrow has
 * no "previous screen", the same way a fresh browser tab has no back button. */
const MAX_ENTRIES = 60;

const history = new ScreenHistory(MAX_ENTRIES);
/** Raised while a back/forward is being applied, so the screens it walks
 * through are not recorded as new ones. It has to stay up until the observer
 * effect has run (hence the `tick()` in `apply`): `requestSection` clears the
 * open sheets before we restore them, and that intermediate state can be
 * flushed to the effect before we are done — recording it would push a screen
 * nobody ever saw and truncate the forward history. */
let applying = false;

/** Notes the screen currently on display. Called from an effect watching the
 * triple, so it fires on every arrival whatever the path taken. */
export function recordScreen(screen: Screen): void {
  if (applying) return;
  history.record(screen);
}

// --- A screen's own state (§7.2bis) ------------------------------------
//
// The library's filters are not part of the screen's address, yet stepping
// back through them is what the back button is expected to do. A screen that
// has such a state declares it here; the history keeps it with each entry and
// hands it back on a move.

type Restore = (state: string) => void;
const restorers = new Map<string, Restore>();
/** A state to put back once its screen is mounted: a move that changes
 * section lands before the screen has read its saved settings, and restoring
 * then would be overwritten by them. */
const pending = new Map<string, string>();

/**
 * Declares the state of a section's screen, once that screen has read its
 * saved settings. Returns the unregister function, for `onDestroy`.
 */
export function registerScreenState(section: string, snapshot: () => string, restore: Restore): () => void {
  restorers.set(section, restore);
  const want = pending.get(section);
  pending.delete(section);
  if (want !== undefined) restore(want);
  // Folded into the current entry, never a step: reading the saved settings is
  // not a gesture, and their round trip through the disk can reorder what the
  // entry noted on arrival without changing anything shown.
  history.noteLocal(section, snapshot(), true);
  return () => {
    if (restorers.get(section) === restore) restorers.delete(section);
  };
}

/** Notes a change of that state. `replace`: see `ScreenHistory.noteLocal`. */
export function noteScreenState(section: string, state: string, replace = false): void {
  if (applying) return;
  history.noteLocal(section, state, replace);
}

function restoreLocal(target: Screen, sectionChanged: boolean): void {
  const want = target.local;
  if (want === undefined || want === history.localOf(target.section)) return;
  const restore = sectionChanged ? undefined : restorers.get(target.section);
  if (restore) restore(want);
  else pending.set(target.section, want);
  history.noteLocal(target.section, want);
}

/** Puts a recorded screen back on display. Returns false when the move was
 * refused, which only the unsaved-changes guard of §11 can do. */
async function apply(target: Screen): Promise<boolean> {
  applying = true;
  try {
    const sectionChanged = target.section !== nav.section;
    if (sectionChanged) {
      // Through `requestSection` and not `nav.section` directly: leaving a
      // screen with unsaved changes must still offer to save, whether the user
      // left it by clicking the sidebar or by pressing the back button.
      if (!(await requestSection(target.section))) return false;
    }
    nav.openFull = target.openFull;
    nav.openPack = target.openPack;
    restoreLocal(target, sectionChanged);
    await tick();
    return true;
  } finally {
    applying = false;
  }
}

export async function goBack(): Promise<boolean> {
  // Laid over the screen without being one: it goes first.
  if (closeCarPage()) return true;
  return step(-1);
}

/**
 * Le **retour arrière de l'application**, celui des flèches « ← » d'écran et du
 * bouton B de la manette : l'historique d'abord, le repli ensuite.
 *
 * C'est le travers classique des applications Android, et il a été signalé ici :
 * une flèche qui ramène toujours au même endroit — la liste de l'écran courant —
 * au lieu de revenir d'où l'on vient. Arrivé sur une voiture depuis l'inventaire
 * des compléments, « précédent » doit rendre l'inventaire, pas la bibliothèque.
 *
 * Le repli sert quand il n'y a pas d'historique derrière : une fiche ouverte au
 * tout premier écran de la session doit quand même pouvoir se fermer.
 */
export async function goBackOr(fallback: () => void): Promise<void> {
  if (!(await goBack())) fallback();
}

export async function goForward(): Promise<void> {
  // A car's page would stay over a screen that is no longer the one left.
  if (await step(1)) closeCarPage();
}

/**
 * The cursor moves BEFORE the screen does, and rolls back if the guard says
 * no. The other order looks more natural and is wrong: the observer effect can
 * run before an `await` gives us the chance to move the cursor, and it would
 * then compare the restored screen against the entry we are leaving, decide it
 * is new, and truncate the very future we are walking into.
 */
async function step(delta: 1 | -1): Promise<boolean> {
  const target = history.move(delta);
  if (!target) return false;
  if (!(await apply(target))) {
    history.undo(delta);
    return false;
  }
  return true;
}
