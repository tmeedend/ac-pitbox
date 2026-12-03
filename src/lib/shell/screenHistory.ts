// The list behind the back/forward buttons (§7.2bis), without the app around
// it: what is recorded, what a move returns. `navHistory.ts` puts the screens
// back on display; this module only keeps the list and its cursor, so its rules
// run under a plain unit test.
//
// **A screen can also carry its own state** (`local`): the filters of a
// library. Changing them is a step of its own, so the back button undoes a
// chip, a tile of the index or "Clear all" the way it undoes an opened sheet.
// The state is an opaque string owned by the screen that writes it.

export interface Screen {
  section: string;
  openFull: string | null;
  openPack: string | null;
  /** The screen's own state when it was left, if it declares one. */
  local?: string;
}

const same = (a: Screen, b: Screen) =>
  a.section === b.section && a.openFull === b.openFull && a.openPack === b.openPack;

export class ScreenHistory {
  private entries: Screen[] = [];
  private index = -1;
  /** The latest state each section declared: a screen recorded on arrival
   * starts from it, since that is what the section shows again. */
  private lastLocal = new Map<string, string>();

  constructor(private readonly max: number) {}

  /** Notes the screen on display. The same screen twice in a row is one entry. */
  record(screen: Screen): void {
    const at = this.entries[this.index];
    if (at && same(at, screen)) return;
    this.push({ ...screen, local: this.lastLocal.get(screen.section) });
  }

  /**
   * Notes a section's own state. A change is a new step; `replace` folds it
   * into the current one instead, for the keystrokes of a search, which are
   * one gesture and not one step per letter. A state noted while another
   * section is on display only updates what that section will show again.
   */
  noteLocal(section: string, state: string, replace = false): void {
    this.lastLocal.set(section, state);
    const at = this.entries[this.index];
    if (!at || at.section !== section || at.local === state) return;
    if (at.local === undefined || replace) {
      at.local = state;
      return;
    }
    this.push({ ...at, local: state });
  }

  /** What the section shows if nothing is restored: compared with the target
   * of a move to know whether there is anything to put back. */
  localOf(section: string): string | undefined {
    return this.lastLocal.get(section);
  }

  /**
   * Moves the cursor one step and returns the screen to put back on display,
   * or null at either end. The cursor moves BEFORE the screen does (see
   * `step` in `navHistory.ts`); `undo` puts it back when the move is refused.
   */
  move(delta: 1 | -1): Screen | null {
    const next = this.index + delta;
    if (next < 0 || next >= this.entries.length) return null;
    this.index = next;
    return this.entries[next];
  }

  undo(delta: 1 | -1): void {
    this.index -= delta;
  }

  /** Anything ahead of the cursor is dropped, as a browser does: navigating
   * somewhere new after going back rewrites that future. */
  private push(screen: Screen): void {
    this.entries = this.entries.slice(0, this.index + 1);
    this.entries.push(screen);
    if (this.entries.length > this.max) this.entries.shift();
    this.index = this.entries.length - 1;
  }
}
