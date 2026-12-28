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

  /** Read again: another reading language (WIKI§5.4, remembered for the whole
   * app and not per mod), or an article paired by hand (WIKI§7.6). */
  async reload(lang?: string) {
    const key = this.#host.loadedId;
    if (!key) return;
    if (lang) await setWikiLang(lang);
    this.panel = null;
    this.panel = await getWikiPanel(key, lang);
  }
}
