// The list behind the back/forward buttons (§7.2bis), without the app around
// it: what is recorded, what a move returns. `navHistory.ts` puts the screens
// back on display; this module only keeps the list and its cursor, so its rules
// run under a plain unit test.

export interface Screen {
  section: string;
  openFull: string | null;
  openPack: string | null;
}

const same = (a: Screen, b: Screen) =>
  a.section === b.section && a.openFull === b.openFull && a.openPack === b.openPack;

export class ScreenHistory {
  private entries: Screen[] = [];
  private index = -1;

  constructor(private readonly max: number) {}

  /** Notes the screen on display. The same screen twice in a row is one entry. */
  record(screen: Screen): void {
    const at = this.entries[this.index];
    if (at && same(at, screen)) return;
    this.push(screen);
  }

  /**
   * Moves the cursor one step and returns the screen to put back on display,
   * or null at either end. The cursor moves BEFORE the screen does (see
   * `goBack` in `navHistory.ts`); `undo` puts it back when the move is refused.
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
