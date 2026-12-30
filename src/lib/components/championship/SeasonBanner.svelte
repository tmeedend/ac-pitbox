<script lang="ts">
  // The one banner of a season (CHAMP§14): the circuit on the left, darkened
  // and fading to black, the player's car on the right, text over it. The
  // list, the season's home and the return from the game share it, and the
  // list's cards show its pictures alone.
  //
  // **A picture shows the player's car, their circuit or their race, or is not
  // there**: no illustration stands in. The box never waits for them nor
  // changes height when they come. None is enlarged past its own size, but
  // the circuit's as its own blurred backdrop: most mods' photos are 355 px
  // wide.
  import type { Snippet } from "svelte";
  import { CarSkins } from "$lib/launch/carSkins.svelte";
  import { getModDetail, previewSrc, type ModDetail } from "$lib/library/library";
  import { disciplineCar } from "$lib/championship/disciplineCars";
  import { gridThumbsOn, presetFor, renderTemplate } from "$lib/gridthumbs/gridThumbPrefs.svelte";
  import { carPicture, requestFrozenThumb, requestGridThumb, wantsGridThumb } from "$lib/gridthumbs/gridThumbs.svelte";
  import type { AmbienceScene } from "$lib/weather/ambience";
  import ImageBackdrop from "$lib/components/ui/ImageBackdrop.svelte";
  import WeatherAmbience from "$lib/components/weather/WeatherAmbience.svelte";
  import { untrack } from "svelte";

  let {
    picture = null,
    track,
    scenes = [],
    car,
    discipline,
    progress,
    card = false,
    aside,
    children,
  }: {
    /** The season's own picture: it takes the circuit's place. */
    picture?: string | null;
    track: { id: string; layout: string | null } | null;
    /** The round's sky, behind the outline of a circuit without a photo. */
    scenes?: AmbienceScene[];
    car: { id: string; skin: string | null } | null;
    discipline: string | null | undefined;
    /** How much of the season is run, 0 to 1. */
    progress?: number;
    /** A card's pictures: low, nothing written over them. */
    card?: boolean;
    /** Beside the pictures, on a ground of its own. */
    aside?: Snippet;
    children?: Snippet;
  } = $props();

  // Values, not the props: a view read again gives new objects, and must not
  // blank the pictures of the same round.
  const trackId = $derived(track?.id ?? null);
  const layoutId = $derived(track?.layout ?? "");
  const carId = $derived(car?.id ?? null);
  const skinId = $derived(car?.skin ?? null);

  let trackDetail = $state<ModDetail | null>(null);
  let carDetail = $state<ModDetail | null>(null);
  /** The car whose detail has answered, present or not. */
  let carRead = $state<string | null>(null);
  $effect(() => {
    const id = trackId;
    let stale = false;
    trackDetail = null;
    if (id) {
      getModDetail(id)
        .then((d) => !stale && (trackDetail = d))
        .catch((e) => console.warn("circuit not read", e));
    }
    return () => {
      stale = true;
    };
  });
  const skins = new CarSkins();
  $effect(() => {
    const id = carId;
    let stale = false;
    carDetail = null;
    carRead = null;
    if (id) {
      untrack(() => skins.want([id]));
      getModDetail(id)
        .then((d) => !stale && (carDetail = d))
        .catch((e) => console.warn("car not read", e))
        .finally(() => !stale && (carRead = id));
    }
    return () => {
      stale = true;
    };
  });

  /** Pictures that would not load: the next one takes their place. */
  let broken = $state<Record<string, true>>({});
  const sound = (src: string | null | undefined) => (src && !broken[src] ? src : null);

  const layout = $derived(trackDetail?.track?.layouts.find((l) => l.id === layoutId) ?? trackDetail?.track?.layouts[0]);
  const photo = $derived(sound(picture) ?? sound(previewSrc(layout?.preview ?? null)));
  const outline = $derived(photo ? null : sound(previewSrc(layout?.outline ?? trackDetail?.outline ?? null)));

  // The car as the Field tab shows it: its thumbnail when they are
  // regenerated, else the livery's photo, else the mod's.
  const preset = $derived(presetFor("session"));
  const template = $derived(renderTemplate(preset));
  const carPhoto = $derived.by(() => {
    const skin = carId && skinId ? skins.byCar[carId]?.find((s) => s.id === skinId) : undefined;
    return previewSrc(skin?.preview ?? carDetail?.preview ?? null);
  });
  const carPic = $derived.by(() => {
    if (!carDetail) return { src: null, waiting: carId !== null && carRead !== carId };
    return gridThumbsOn() ? carPicture(preset, template, carDetail, skinId, carPhoto) : { src: carPhoto, waiting: false };
  });
  const carSrc = $derived(sound(carPic.src));
  const silhouette = $derived(carSrc || carPic.waiting ? null : disciplineCar(discipline));
  $effect(() => {
    // Every dependency read before the first return.
    const on = gridThumbsOn();
    const detail = carDetail;
    const skin = skinId;
    const p = preset;
    const tpl = template;
    if (!on || !detail) return;
    untrack(() => {
      if (detail.showcase) requestFrozenThumb(p.id, tpl, detail.id_interne);
      else if (wantsGridThumb(p, detail)) requestGridThumb(tpl, detail.id_interne, skin, detail.display_name ?? undefined);
    });
  });

  const shown = (e: Event) => (e.currentTarget as HTMLImageElement).classList.add("in");

  /** A picture's own size, its largest: the box may be larger. */
  function atMost(e: Event) {
    const img = e.currentTarget as HTMLImageElement;
    img.style.maxWidth = `${img.naturalWidth}px`;
    img.style.maxHeight = `${img.naturalHeight}px`;
    img.classList.add("in");
  }
</script>

<section class="banner" class:card>
  <div class="stage">
    <div class="place" aria-hidden="true">
      {#if photo}
        <ImageBackdrop src={photo} />
        <img class="photo" src={photo} alt="" onload={atMost} onerror={() => (broken[photo] = true)} />
      {:else if scenes.length}
        <WeatherAmbience {scenes} />
      {/if}
      {#if outline}
        <img class="outline" src={outline} alt="" onload={atMost} onerror={() => (broken[outline] = true)} />
      {/if}
    </div>
    <div class="shade" aria-hidden="true"></div>
    <div class="car" aria-hidden="true">
      {#if carSrc}
        <img src={carSrc} class="own" alt="" onload={shown} onerror={() => (broken[carSrc] = true)} />
      {:else if silhouette}
        <img src={silhouette} alt="" onload={shown} />
      {/if}
    </div>
    {#if children}<div class="text">{@render children()}</div>{/if}
  </div>
  {#if aside}<div class="aside">{@render aside()}</div>{/if}
  {#if progress !== undefined}
    <span class="progress" aria-hidden="true" style:width="{Math.min(1, Math.max(0, progress)) * 100}%"></span>
  {/if}
</section>

<style>
  .banner {
    position: relative;
    /* Its own layers: the sky sits at `z-index: -1`. */
    isolation: isolate;
    overflow: hidden;
    container-type: inline-size;
    display: flex;
    flex-wrap: wrap;
    min-height: 280px;
    background: #000;
    border: 1px solid var(--line);
  }
  .stage {
    position: relative;
    flex: 1 1 520px;
    min-width: 0;
    display: flex;
  }
  /* Beside the pictures, under them when the window is narrow. */
  .aside {
    flex: 1 0 280px;
    max-width: 100%;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 12px;
    padding: 18px;
    background: var(--panel);
  }
  @container (min-width: 820px) {
    .aside {
      max-width: 320px;
    }
  }
  .banner.card {
    min-height: 0;
    height: 150px;
    border: none;
  }
  .place,
  .shade {
    position: absolute;
    inset: 0 auto 0 0;
    width: 60%;
  }
  .place {
    overflow: hidden;
    isolation: isolate;
    --backdrop-blur: 22px;
    --backdrop-dim: 0.75;
  }
  .place img {
    position: absolute;
    opacity: 0;
    transition: opacity 0.2s;
  }
  .place :global(img.in),
  .car :global(img.in) {
    opacity: 1;
  }
  /* The largest box its own pixels fill, melted into its blurred self. */
  .photo {
    inset: 0;
    margin: auto;
    width: 100%;
    height: 100%;
    object-fit: cover;
    mask-image: linear-gradient(90deg, transparent, #000 14%, #000 86%, transparent),
      linear-gradient(transparent, #000 14%, #000 86%, transparent);
    mask-composite: intersect;
  }
  .outline {
    inset: 8% 8% 8% auto;
    margin: auto 0;
    width: 62%;
    height: 84%;
    object-fit: contain;
  }
  .place :global(img.outline.in) {
    opacity: 0.35;
  }
  /* Never lighter than what the text below needs over a white photo: 4.5:1,
     held by `bannerContrast.test.ts`. */
  .shade {
    width: 100%;
    background: linear-gradient(90deg, rgb(0 0 0 / 0.76), rgb(0 0 0 / 0.66) 34%, #000 60%);
  }
  .card .shade {
    background: linear-gradient(90deg, rgb(0 0 0 / 0.3), rgb(0 0 0 / 0.4) 25%, #000 60%);
  }
  .car {
    position: absolute;
    inset: 14px 28px 14px auto;
    width: 46%;
    display: flex;
    align-items: center;
    justify-content: flex-end;
  }
  .card .car {
    inset: 10px 12px;
    width: auto;
  }
  /* As large as the picture itself, so that its edges are the ones that melt. */
  .car img {
    max-width: 100%;
    max-height: 100%;
    opacity: 0;
    transition: opacity 0.2s;
  }
  .card .car img {
    max-width: 68%;
  }
  .car .own {
    mask-image: linear-gradient(90deg, transparent, #000 12%, #000 92%, transparent),
      linear-gradient(transparent, #000 10%, #000 86%, transparent);
    mask-composite: intersect;
  }
  .text {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 24px 28px;
    color: var(--txt);
    /* The greys are made for the panels: over a photo they do not read. */
    --muted: var(--txt2);
    --faint: var(--txt2);
  }
  /* Too narrow for the two side by side: the text keeps its ground. */
  @container (max-width: 720px) {
    .banner:not(.card) .car {
      opacity: 0.35;
    }
  }
  /* Beside the car, not over it. */
  @container (min-width: 721px) {
    .text > :global(*) {
      max-width: 56%;
    }
  }
  .progress {
    position: absolute;
    left: 0;
    bottom: 0;
    height: 3px;
    background: var(--rosso);
  }
</style>
