// What the session block of the column shows, and what it and the gallery of
// types command (SESSION§1.1).
//
// **Why a store, like `gridMods` and `playerHandicap`.** The session type is
// picked in the gallery and shown by the session column, which stays mounted on
// every screen (only hidden outside the session zone, SPEC §7.2), while the
// settings screen (`Launch.svelte`) is mounted only while it is open. The type
// cannot live in a component that may not be there.
//
// **One direction only.** This store is the live value: the settings screen
// copies it into its own `setup` and never writes back except on a load (its
// own mount, a preset, a saved session), which is the same rule
// `playerHandicap` follows. Two effects facing each other wake each other up.
//
// The summaries are here for the same reason: they have to read right before
// the settings screen has ever been opened, which is the very case it exists
// for — one must be able to see how many opponents a session carries without
// going to look.

import { invoke } from "@tauri-apps/api/core";
import type { SessionType } from "$lib/launch/launch";
import { setCarAssists } from "$lib/launch/carAssists.svelte";
import { summarySettings, type SummarySettings } from "$lib/launch/sessionSummary";
import { defaultSetup } from "$lib/launch/setupRules";
import { readPreset, type TypePreset } from "$lib/launch/typePresets";

/** Which page of the settings screen the navigation points at. `opponents` is
 * a page of the type, never a type of its own. */
export type SessionPage = "setup" | "opponents";

/** The four types, in the order the gallery shows them. */
export const SESSION_TYPES: SessionType[] = ["practice", "hotlap", "race", "trackday"];

/** Only these two field a grid of opponents. */
export function hasOpponents(type: SessionType): boolean {
  return type === "race" || type === "trackday";
}

export const sessionNav = $state<{
  type: SessionType;
  page: SessionPage;
  /** What the line under each type says (`sessionSummary`). Per type, like the
   * presets it is read from: the type can change while the settings screen is
   * not there to say what the new one holds. */
  settings: Record<SessionType, SummarySettings>;
  /** Number of opponents on the grid, and the difficulty band the draw spreads
   * over — the `6 AI · 87% ± 3` of the opponents line (L5§1.2). */
  count: number;
  center: number;
  spread: number;
  /** An alert living on the opponents page (thin pool, duplicate drivers).
   * Raised here because an alert on a page one is not looking at is worth no
   * more than no alert at all (L5§1.3). */
  alert: boolean;
}>({
  type: "practice",
  page: "setup",
  settings: {
    practice: summarySettings(defaultSetup()),
    hotlap: summarySettings(defaultSetup()),
    race: summarySettings(defaultSetup()),
    trackday: summarySettings(defaultSetup()),
  },
  count: 0,
  center: 95,
  spread: 3,
  alert: false,
});

/** The type a grid sent from the library moved the session away from, while
 * its notification is up (`SessionTypeToast`). */
const switched = $state<{ from: SessionType | null }>({ from: null });

/** Whether the user has already picked a type by hand. The seeding below must
 * not overwrite a deliberate pick with what was on disk: the two races each
 * other only during the few milliseconds after startup, but losing that race
 * would send the session screen to the wrong type without a word. */
let picked = false;

/**
 * Seeds the block from `launch_state.json` at startup, exactly as `gridMods`
 * does for the activation guard, and for the same reason: the column shows the
 * type and its summary before the settings screen has ever been mounted.
 *
 * Never an error — an unreadable file simply leaves the defaults, which is
 * what the settings screen would start from too.
 */
async function loadSessionNav(): Promise<void> {
  try {
    const state = await invoke<{
      selection: { session_type?: SessionType; opponents?: unknown[] } | null;
      presets: Record<string, TypePreset> | null;
    }>("get_launch_state");
    const type = state?.selection?.session_type;
    if (!picked && type && SESSION_TYPES.includes(type)) sessionNav.type = type;
    sessionNav.count = state?.selection?.opponents?.length ?? 0;
    const preset = state?.presets?.[sessionNav.type];
    if (preset?.ai_level != null) sessionNav.center = preset.ai_level;
    if (preset?.ai_spread != null) sessionNav.spread = preset.ai_spread;
    // Read back as the settings screen does, migrations included.
    if (preset) {
      const v = readPreset(preset);
      setCarAssists(sessionNav.type, v.abs, v.tractionControl);
    }
    for (const t of SESSION_TYPES) {
      const p = state?.presets?.[t];
      if (p) sessionNav.settings[t] = summarySettings(readPreset(p).setup);
    }
  } catch {
    /* nothing to say */
  }
}

/**
 * Picks a type from the gallery.
 *
 * Landing on the settings page of that type, always: `Opponents` is a page
 * of the type one is on, so leaving Race for Practice cannot keep pointing at a
 * page Practice does not have (L5§1.4). What the grid holds is untouched — the
 * type decides what is shown and what is sent to the game, never what is
 * remembered.
 */
export function pickSessionType(type: SessionType): void {
  picked = true;
  // A type picked by hand settles the question the notification was asking.
  switched.from = null;
  sessionNav.type = type;
  sessionNav.page = "setup";
}

/**
 * Where opponents sent from the library land (§7.4): the opponents page,
 * under a type that fields a grid. Practice and Hotlap have none, so the
 * session turns into a Race — said, and undoable, since the user was building
 * something else.
 */
export function openGridForOpponents(): void {
  const from = sessionNav.type;
  if (!hasOpponents(from)) {
    pickSessionType("race");
    switched.from = from;
  }
  sessionNav.page = "opponents";
}

export function typeSwitchedFrom(): SessionType | null {
  return switched.from;
}

export function dismissTypeSwitch(): void {
  switched.from = null;
}

/** Back to the type the grid moved the session away from. The grid itself
 * stays: the type never decides what is remembered (L5§1.4). */
export function revertTypeSwitch(): void {
  const from = switched.from;
  if (from) pickSessionType(from);
}

/** The opponents page. Only ever reachable under a type that fields a grid. */
export function openOpponentsPage(): void {
  if (hasOpponents(sessionNav.type)) sessionNav.page = "opponents";
}

/** Back to the settings of the current type — what clicking the session block
 * does from the opponents page. */
export function openSetupPage(): void {
  sessionNav.page = "setup";
}

/**
 * Hydration, started once at module load like `nav`'s own.
 *
 * Exported so the settings screen can **await** it before reading the type:
 * it reads the same file, and the two of them racing would have it start on
 * the persisted type while the user had already picked another from the
 * column.
 */
export const sessionNavReady: Promise<void> = loadSessionNav();
