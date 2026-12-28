// The Wikipedia article of a sheet (WIKI§7): read when the sheet opens and at
// each change of mod, read again when the reading language or the pairing
// changes.
//
// Out of `DetailPage.svelte`, like `detail/sheetSounds.svelte.ts`: the page
// keeps what is shown, this keeps the reading.
import { untrack } from "svelte";
import { getWikiPanel, setWikiLang, wikiLang, type WikiPanel } from "./wiki";

/** What the reading needs of the sheet. */
export interface SheetWikiHost {
  /** The mod once its detail is loaded, `null` before. */
  readonly loadedId: string | null;
}

export class SheetWiki {
  #host: SheetWikiHost;

  /** `null` while the search is still running. */
  panel = $state<WikiPanel | null>(null);
  /** Read again after a change: the panel keeps the previous answer meanwhile,
   * or the article would vanish under its reader (WIKI§7.2). */
  loading = $state(false);
  /** Number of the latest reading asked: an earlier one that answers after it
   * is dropped, or a slow language would replace the one chosen since. */
  #asked = 0;

  /** Must be built while the page initialises: it registers the effect that
   * reads the article. */
  constructor(host: SheetWikiHost) {
    this.#host = host;
    // Two traps of the project: the id is read at the head, before any way
    // out, or the effect would subscribe to nothing on its first run; and
    // `wikiLang()` reads the preferences' cache, one global `$state` — without
    // `untrack`, any preference written anywhere would query the network again.
    $effect(() => {
      const key = host.loadedId;
      this.panel = null;
      if (!key) return;
      const lang = untrack(() => wikiLang());
      let cancelled = false;
      void getWikiPanel(key, lang).then((p) => {
        if (!cancelled) this.panel = p;
      });
      return () => {
        cancelled = true;
      };
    });
  }

  /** Read again after the pairing changed by hand (WIKI§7.6). */
  async reload() {
    const p = await this.#read();
    if (p) this.panel = p;
  }

  /** Another reading language (WIKI§5.4), remembered for the whole app and not
   * per mod. The article on screen stays when that one cannot be read. */
  async setLang(lang: string) {
    const p = await this.#read(lang);
    if (!p?.article) return;
    this.panel = p;
    await setWikiLang(lang);
  }

  /** `null` when the sheet moved to another mod meanwhile, or when another
   * reading was asked since. */
  async #read(lang?: string): Promise<WikiPanel | null> {
    const key = this.#host.loadedId;
    if (!key) return null;
    const asked = ++this.#asked;
    this.loading = true;
    const p = await getWikiPanel(key, lang);
    if (asked !== this.#asked) return null;
    this.loading = false;
    return key === this.#host.loadedId ? p : null;
  }
}
