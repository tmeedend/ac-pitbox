// The library grid asking for its cards' regenerated thumbnails (GRILLE§5.4):
// the cards on screen first, as they enter the view, then everything the
// filters let through, behind them.
//
// **Not when the list loads.** Three hundred conversions asked for at once is
// five minutes of work for cards nobody looks at; asked for as they come into
// view, the library normalises itself while it is used. One observer for the
// whole grid: one per card would be three hundred subscriptions for the same
// information.
import type { GridTemplate } from "./gridThumbs";
import type { GridPreset } from "./gridThumbPrefs.svelte";
import { enqueueGridThumbs, requestFrozenThumb, requestGridThumb, type PicturedCar } from "./gridThumbs.svelte";

/** `frozen`: a car in the showcase, whose thumbnail is looked up in its
 * skeleton and never rendered (ESPACE§3.3). */
export type ThumbWant = { car: string; skin: string | null; name: string; want: boolean; frozen: boolean };

/** What the grid currently renders with: read at each request, since density
 * switches the preset (FMOD§6bis) without the cards moving. */
type Current = () => { preset: GridPreset; template: GridTemplate };

export class CardThumbs {
  private readonly wanted = new WeakMap<Element, ThumbWant>();
  private visibility: IntersectionObserver | null = null;
  /** The cards on screen (and just around it), for what must be asked again
   * when the template changes: the observer does not fire again for a card
   * that stays visible. */
  private readonly onScreen = new Set<Element>();

  constructor(private readonly current: Current) {}

  private requestFor(want: ThumbWant) {
    const { preset, template } = this.current();
    if (want.frozen) requestFrozenThumb(preset.id, template, want.car);
    else if (want.want) requestGridThumb(template, want.car, want.skin, want.name);
  }

  /** The action on a card's thumbnail (`use:thumbs.whenVisible`). */
  whenVisible = (node: HTMLElement, want: ThumbWant) => {
    // `IntersectionObserver` is missing in some test contexts: its absence
    // must cost the ordering by visibility, never the screen - a card waits
    // for its thumbnail without showing its photo, so it has to ask.
    if (typeof IntersectionObserver === "undefined") {
      this.requestFor(want);
      return;
    }
    this.visibility ??= new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (!entry.isIntersecting) {
            this.onScreen.delete(entry.target);
            continue;
          }
          this.onScreen.add(entry.target);
          const target = this.wanted.get(entry.target);
          if (target) this.requestFor(target);
        }
      },
      // A little before the edge: the thumbnail of a card on its way in has a
      // chance to be there when it really arrives.
      { rootMargin: "300px" },
    );
    this.wanted.set(node, want);
    this.visibility.observe(node);
    return {
      update: (next: ThumbWant) => {
        const previous = this.wanted.get(node);
        this.wanted.set(node, next);
        // Another livery, or a card that now wants a thumbnail: asked again
        // if it is on screen - the observer will not fire for it.
        const changed = !previous || previous.car !== next.car || previous.skin !== next.skin || previous.want !== next.want;
        if (changed && this.onScreen.has(node)) this.requestFor(next);
      },
      destroy: () => {
        this.visibility?.unobserve(node);
        this.onScreen.delete(node);
        this.wanted.delete(node);
      },
    };
  };

  /** A new template (density switched, preset applied): the cards on screen
   * ask for their thumbnail under it at once, instead of waiting for the
   * background pass while showing nothing. */
  refreshOnScreen(): void {
    for (const node of this.onScreen) {
      const want = this.wanted.get(node);
      if (want) this.requestFor(want);
    }
  }

  dispose(): void {
    this.visibility?.disconnect();
    this.visibility = null;
  }
}

export interface QueuedCar extends PicturedCar {
  skin: string | null;
  name: string;
}

/**
 * **And everything else behind**, once the filtered list is known (§5).
 * Without this second half, generation would only ever produce what was
 * looked at: the work would have no end, and the background task no
 * denominator - its queue would empty at each pause in the scrolling. The
 * cards on screen keep jumping the queue.
 */
export function queueBehind(preset: GridPreset, template: GridTemplate, cars: QueuedCar[]): void {
  // The showcase cars' frozen thumbnails, looked up here too and not only
  // when a card enters the view: switching density changes the preset, and
  // cards already on screen fire no new intersection (ESPACE§3.3).
  for (const c of cars) if (c.showcase) requestFrozenThumb(preset.id, template, c.id_interne);
  enqueueGridThumbs(
    template,
    cars
      // A car in the showcase has no model to render: it shows what its
      // skeleton froze (GRILLE§7), and stays out of the count. « Leave the
      // base content as it is »: Kunos cars already look exactly like a
      // preset imitating them would render them, so regenerating them costs
      // three minutes for an identical result; a preset seeking uniformity,
      // on the contrary, is ruined by skipping them - hence a property of the
      // preset, not a global setting.
      .filter((c) => !c.showcase && (!preset.skipStock || !c.is_stock))
      .map((c) => ({ id: c.id_interne, skin: c.skin, name: c.name })),
  );
}
