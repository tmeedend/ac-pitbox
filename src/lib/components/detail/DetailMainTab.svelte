<script lang="ts">
  // The overview of a car or a track (REFONTE§7.2): the scene, where the car or
  // the track is the background and what identifies it is laid over, and the
  // figures under it.
  //
  // The scene has two modes, and each block keeps its place in both: the 3D
  // model, edge to edge, or the picture, whole, on its own blurred copy. The
  // picture is imposed when there is no model to show.
  //
  // It draws and keeps nothing: what is selected and what is loaded belong to
  // `DetailPage`, `SheetSounds` and `SheetTrackSkins` — it is unmounted on every
  // tab switch and state kept here would be lost each time.
  import { untrack } from "svelte";
  import { previewSrc, type ModDetail, type LayoutOrigin } from "$lib/library/library";
  import type { CategoryOp } from "$lib/library/categoryDecision";
  import type { SkinItem } from "$lib/launch/launch";
  import type { FicheIdentity } from "$lib/detail/identityEdit";
  import type { SheetSounds } from "$lib/detail/sheetSounds.svelte";
  import type { SheetTrackSkins } from "$lib/detail/sheetTrackSkins.svelte";
  import { preview3dPrefs } from "$lib/preview3d/preview3dPrefs.svelte";
  import { descriptionText, shownDescription } from "$lib/detail/description";
  import { sceneLayout, type Layout, type Rect } from "$lib/detail/sceneLayout";
  import { cockpitSeatAvailable, interiorView } from "$lib/detail/interiorView.svelte";
  import { zoomFactor } from "$lib/shell/zoom.svelte";
  import { shortLayoutNames } from "$lib/detail/layoutNames";
  import { setThumbnailSkin } from "$lib/preferred";
  import { errorText } from "$lib/errors";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import ImageBackdrop from "$lib/components/ui/ImageBackdrop.svelte";
  import TrackOnline from "$lib/components/online/TrackOnline.svelte";
  import type { FicheCategoryEdit } from "./ClassChip.svelte";
  import CarBand from "./CarBand.svelte";
  import CarPreview3D from "./CarPreview3D.svelte";
  import SceneImage from "./SceneImage.svelte";
  import SceneTools from "./SceneTools.svelte";
  import SheetDescription from "./SheetDescription.svelte";
  import SheetIdentity from "./SheetIdentity.svelte";
  import SelectionGrid from "./SelectionGrid.svelte";
  import TrackFigures from "./TrackFigures.svelte";
  import TrackSkinsGroup from "./TrackSkinsGroup.svelte";

  interface Props {
    detail: ModDetail;
    isCar: boolean;
    /** Content revision of the page — see `contentRevision` in DetailPage. */
    revision: number;
    showroomBusy: boolean;
    /** Settings panel of the 3D preview; the page keeps it across tabs. */
    skins: SkinItem[];
    skinIndex: number;
    /** The livery of this car's grid thumbnails (GRILLE§5.4). */
    thumbSkinId: string | null;
    onpickskin: (index: number) => void;
    layoutIndex: number;
    /** Layouts brought by an active layer (REFONTE§7.7). */
    layoutOrigins: LayoutOrigin[];
    onpicklayout: (index: number) => void;
    sounds: SheetSounds;
    trackSkins: SheetTrackSkins;
    identity: FicheIdentity;
    /** A car's class, to choose from. */
    categoryEdit?: FicheCategoryEdit;
    oncategory: (op: CategoryOp) => void;
    ondescription: (value: string | null) => void;
    ontechsaved: () => void | Promise<void>;
  }
  let {
    detail: d,
    isCar,
    revision,
    showroomBusy,
    skins,
    skinIndex,
    thumbSkinId,
    onpickskin,
    layoutIndex,
    layoutOrigins,
    onpicklayout,
    sounds,
    trackSkins,
    identity,
    categoryEdit,
    oncategory,
    ondescription,
    ontechsaved,
  }: Props = $props();

  const layoutNames = $derived(shortLayoutNames((d.track?.layouts ?? []).map((l) => l.name)));
  const originOf = $derived((layoutId: string) => layoutOrigins.find((o) => o.layout === layoutId) ?? null);

  /** The picture: the selected skin of a car, the selected layout of a track,
   * else the mod's own. */
  const heroImg = $derived.by(() => {
    if (isCar && skins[skinIndex]?.preview) return previewSrc(skins[skinIndex].preview, revision);
    const lay = d.track?.layouts[layoutIndex];
    if (!isCar && lay?.preview) return previewSrc(lay.preview, revision);
    return previewSrc(d.preview ?? null, revision);
  });

  /** The model could not be shown — protected, unreadable, no WebGL —, for this
   * car as it is on disk: a layer that comes or goes may bring another. */
  let failure = $state<{ of: string; reason: string | null } | null>(null);
  const model = $derived(`${d.id_interne}|${revision}`);
  const failed = $derived(failure?.of === model ? failure : null);
  const has3d = $derived(isCar && !d.showcase && !failed);
  const in3d = $derived(has3d && preview3dPrefs().enabled);
  /** At the driver's seat the view is the whole scene, and the description
   * would lie across the steering wheel. */
  const seated = $derived(in3d && interiorView() && cockpitSeatAvailable());
  /** Why a car is shown without its model, in the switch's place. */
  const why = $derived.by(() => {
    if (!isCar) return null;
    if (d.showcase) return t("showcase.no3d");
    if (!failed) return null;
    return [t("detail.preview3dUnavailable"), failed.reason && errorText(failed.reason)].filter(Boolean).join(" · ");
  });

  /** Where the picture or the car goes, and the description: measured, since a
   * name, a zoom, a window or a number of skins changes the room the blocks
   * laid over the scene leave. In pixels before the interface's zoom. */
  let sceneEl = $state<HTMLElement | null>(null);
  let bandEl = $state<HTMLElement | null>(null);
  let size = $state({ width: 1, height: Infinity });
  const nowhere: Rect = { left: 0, top: 0, right: 1, bottom: 1 };
  let layout = $state<Layout>({ picture: nowhere, words: nowhere, beside: false, whole: 3, lines: 3, slack: 0 });
  /** The picture's own, once it is loaded; `widest` in pixels of the window. */
  let shown = $state({ ratio: 16 / 9, widest: Infinity });
  /** About what a turning car needs, and the ratio of the game's previews. */
  const CAR = { ratio: 16 / 9, widest: Infinity, framed: false };
  /** The scene is never lower; the page scrolls instead. */
  const LEAST = 380;
  /** The controls at their widest, in 3D. */
  const CONTROLS = 260;
  const readable = $derived(shownDescription(d, i18n.locale));
  /** The mod whose original is shown instead of its translation: another mod
   * opens on its translation again. */
  let originalOf = $state<string | null>(null);
  const showOriginal = $derived(readable.original !== null && originalOf === d.id_interne);
  const description = $derived(showOriginal ? readable.original : readable.text);
  const words = $derived(description ? descriptionText(description) : "");
  $effect(() => {
    const picture = in3d ? CAR : { ...shown, framed: true };
    const text = words;
    // The scene is as high in both modes, or the switch would move under the
    // pointer: a car's height is that of the game's previews.
    const reference = has3d ? { ...CAR, framed: true } : picture;
    // What makes a block come and go.
    void [d.id_interne, d.display_name, why, skins.length, d.track?.layouts.length];
    const el = sceneEl;
    const band = bandEl;
    const overview = el?.parentElement;
    if (!el || !band || !overview) return;
    const identity = el.querySelector(".identity");
    const commands = el.querySelector(".commands");
    const blocks = [identity, commands, el.querySelector(".sel-grid")].filter((b) => b !== null);
    const measure = () => {
      // Unfolded, the grid lies over the car: nothing moves under it.
      if (el.querySelector(".sel-grid.open")) return;
      const s = el.getBoundingClientRect();
      if (!s.width || !s.height) return;
      const zoom = untrack(zoomFactor);
      const width = s.width / zoom;
      const drawn = s.height / zoom;
      /** All the height there is for the scene. */
      const full = (overview.getBoundingClientRect().height - band.getBoundingClientRect().height) / zoom;
      const GAP = 24;
      /** A block and the space around it, by what it always shows: the rest of
       * the identity comes on hover. */
      const place = (b: Element): Rect => {
        const parts = [...b.querySelectorAll("[data-takes]")];
        const rects = (parts.length ? parts : [b]).map((p) => p.getBoundingClientRect());
        return {
          left: (Math.min(...rects.map((r) => r.left)) - s.left) / zoom - GAP,
          top: (Math.min(...rects.map((r) => r.top)) - s.top) / zoom - GAP,
          right: (Math.max(...rects.map((r) => r.right)) - s.left) / zoom + GAP,
          bottom: (Math.max(...rects.map((r) => r.bottom)) - s.top) / zoom + GAP,
        };
      };
      /** The layout in a scene of another height: the controls follow its
       * bottom, and so does a grid that reaches it. */
      const layoutAt = (height: number, of: typeof picture) => {
        const taken = blocks
          .map((b) => {
            const r = place(b);
            if (b === commands) {
              r.top += height - drawn;
              r.bottom += height - drawn;
              if (has3d) r.right = Math.max(r.right, r.left + CONTROLS + 2 * GAP);
            } else if (r.bottom >= drawn - GAP) r.bottom = height;
            return r;
          })
          .filter((r) => r.right - r.left > 2 * GAP && r.bottom - r.top > 2 * GAP);
        const left = identity ? place(identity).left + GAP : GAP;
        const column = {
          left,
          top: identity ? place(identity).bottom : GAP,
          right: left + Math.min(460, Math.max(280, width * 0.24)) + GAP,
          bottom: commands ? place(commands).top + height - drawn : height - GAP,
        };
        const within = { left: GAP, top: GAP, right: width - GAP, bottom: height - GAP };
        return sceneLayout(within, taken, { ...of, widest: of.widest / zoom }, text, column);
      };
      const height = Math.max(LEAST, Math.ceil(full - layoutAt(full, reference).slack));
      size = { width, height };
      layout = layoutAt(height, picture);
    };
    const watch = new ResizeObserver(measure);
    for (const b of [overview, band, el, ...blocks]) watch.observe(b);
    return () => watch.disconnect();
  });
  /** As shares of the scene: how the camera reads it. */
  const carArea = $derived({
    left: layout.picture.left / size.width,
    top: layout.picture.top / size.height,
    right: layout.picture.right / size.width,
    bottom: layout.picture.bottom / size.height,
  });
  const at = (r: Rect) =>
    `left:${r.left}px;top:${r.top}px;width:${r.right - r.left}px;height:${r.bottom - r.top}px`;

  let describe = $state<SheetDescription | null>(null);

  /** Right click on a livery of the grid. */
  let skinMenu = $state<{ x: number; y: number; index: number } | null>(null);

  /** The menu of a livery, its values taken **now**. The menu closes before
   * it runs the action, and an action reading the livery through the open
   * menu found nothing left to read: « Use for the thumbnails » did nothing
   * (reported on screen). */
  function skinMenuItems(index: number) {
    const sk = skins[index];
    const carId = d.id_interne;
    if (!sk) return [];
    return [
      {
        label: t("detail.useForThumbnails"),
        disabled: sk.id === thumbSkinId,
        onclick: () => setThumbnailSkin(carId, { id: sk.id, name: sk.name, preview: sk.preview }),
      },
    ];
  }
</script>

<div class="overview">
  <section class="scene" style:min-height="{LEAST}px" style:max-height="{size.height}px" bind:this={sceneEl}>
    {#if in3d}
      <div class="model">
        <CarPreview3D
          carId={d.id_interne}
          skinId={skins[skinIndex]?.id ?? null}
          carClass={d.car_class}
          {revision}
          cockpit
          free={carArea}
          onunavailable={(reason) => (failure = { of: model, reason })}
        />
      </div>
    {:else if heroImg}
      <div class="back"><ImageBackdrop src={heroImg} /></div>
    {/if}
    <div class="veil"></div>

    <div class="identity">
      <SheetIdentity
        detail={d}
        {identity}
        {categoryEdit}
        {oncategory}
        ondescribe={description ? undefined : () => void describe?.write()}
      />
    </div>
    {#if !in3d && heroImg}
      <div class="picture" style={at(layout.picture)}>
        <SceneImage
          src={heroImg}
          alt={d.display_name ?? d.id_interne}
          onsize={(of) => (shown = of)}
          outline={isCar ? null : previewSrc(d.track?.layouts[layoutIndex]?.outline ?? null)}
        />
      </div>
    {/if}
    <div
      class="description"
      class:beside={layout.beside}
      class:away={seated}
      style="{at(layout.words)};--above:{layout.words.bottom - 24}px;--below:{size.height -
        layout.words.top -
        24}px"
    >
      <!-- Keyed on the mod: another one opened under the unfolded panel closes
           it, rather than carrying one mod's draft onto the next. -->
      {#key d.id_interne}
        <SheetDescription
          bind:this={describe}
          text={description}
          translated={readable.original === null ? null : !showOriginal}
          onswap={() => (originalOf = showOriginal ? null : d.id_interne)}
          overridden={!!d.description_user}
          beside={layout.beside}
          whole={layout.whole}
          lines={layout.lines}
          onsave={ondescription}
        />
      {/key}
    </div>
    <!-- Keyed on the mod: unfolded on one, the grid does not stay so on the
         next, where it would also hold back the layout of the scene. -->
    {#key d.id_interne}
      {#if isCar && skins.length > 1}
        <div class="choices"><div class="fit">
          <SelectionGrid
            label={t("detail.skinsLabel")}
            total={t("detail.skinsTotal", { count: skins.length })}
            items={skins.map((sk) => ({
              id: sk.id,
              name: sk.name,
              image: previewSrc(sk.preview, revision),
              mark: sk.id === thumbSkinId ? t("detail.thumbnailSkin") : null,
            }))}
            index={skinIndex}
            onpick={onpickskin}
            oncontext={(index, e) => (skinMenu = { x: e.clientX, y: e.clientY, index })}
            itemTitle={t("detail.chooseSkinTooltip")}
          />
        </div></div>
      {:else if !isCar && (d.track?.layouts.length ?? 0) > 1}
        <div class="choices"><div class="fit">
          <SelectionGrid
            label={t("detail.layoutsLabel")}
            total={t("detail.layoutsTotal", { count: d.track?.layouts.length ?? 0 })}
            items={(d.track?.layouts ?? []).map((l, i) => {
              const from = originOf(l.id);
              return {
                id: l.id || String(i),
                name: l.name,
                under: layoutNames[i],
                image: previewSrc(l.outline),
                origin: from
                  ? {
                      label: t("detail.layoutFromLayer"),
                      title: t("detail.layoutFromLayerTip", { layer: from.layer_name }),
                    }
                  : null,
              };
            })}
            index={layoutIndex}
            onpick={onpicklayout}
            itemTitle={t("detail.chooseLayoutTooltip")}
          />
        </div></div>
      {/if}
    {/key}
    <div class="commands" style:--room="{size.height - 90}px">
      <!-- Keyed on the car: the sounds of one do not stay open on the next. -->
      {#key d.id_interne}
        <SceneTools {has3d} {why} modId={d.id_interne} sounds={isCar && !d.showcase ? sounds : null} {showroomBusy} />
      {/key}
    </div>
  </section>

  <div class="band" bind:this={bandEl}>
    <!-- Keyed on the mod: another one opened under an open form or window
         closes it, rather than carrying one's draft onto the next. -->
    {#key d.id_interne}
      {#if isCar}
        <CarBand detail={d} onchanged={ontechsaved} />
      {:else}
        <div class="track">
          <TrackFigures detail={d} layout={d.track?.layouts[layoutIndex]} />
          <TrackSkinsGroup skins={trackSkins} />
          <TrackOnline trackId={d.id_interne} layouts={d.track?.layouts.map((l) => l.id) ?? []} />
        </div>
      {/if}
    {/key}
  </div>
</div>

{#if skinMenu}
  <ContextMenu
    x={skinMenu.x}
    y={skinMenu.y}
    items={skinMenuItems(skinMenu.index)}
    onclose={() => (skinMenu = null)}
  />
{/if}

<style>
  .overview {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  /* The height the tabs and the band leave, as far as the picture and the text
     use it (`slack`), never a share of the window. The identity, the grid and the
     controls hold three corners; the car or the picture takes the room they
     leave, its description under it or at its left (`sceneLayout`). Every
     other threshold is a container query, on the width left to the sheet
     (`detail`, declared by DetailPage's `.page`). */
  .scene {
    position: relative;
    flex: 1;
    overflow: hidden;
    display: grid;
    grid-template: "identity choices" auto ". choices" 1fr "commands choices" auto / minmax(0, 1fr) auto;
    column-gap: 28px;
    padding: 24px 32px;
  }
  .model,
  .back,
  .veil {
    position: absolute;
    inset: 0;
  }
  /* Behind the text, whatever is under it: red on a white picture is the pair
     that sets how dark it has to be. */
  .veil {
    background:
      linear-gradient(90deg, rgb(8 8 12 / 65%), transparent 45%),
      linear-gradient(270deg, rgb(8 8 12 / 45%), transparent 24%),
      linear-gradient(0deg, rgb(8 8 12 / 60%), transparent 24%);
    pointer-events: none;
  }
  /* Only as wide as what they hold: beside them, the pointer turns the car. */
  .identity {
    grid-area: identity;
    /* Not stretched when the grid beside it is the taller of the two. */
    place-self: start;
    max-width: 100%;
  }
  .commands {
    grid-area: commands;
    align-self: end;
    justify-self: start;
  }
  /* Over the car's area: what the identity shows on hover may reach it. */
  .identity,
  .commands,
  .choices {
    position: relative;
    z-index: 1;
  }
  .picture {
    position: absolute;
    container-type: size;
    display: grid;
    place-items: center;
    pointer-events: none;
  }
  .description {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: center;
    pointer-events: none;
  }
  .description.beside {
    align-items: flex-start;
  }
  .description.away {
    display: none;
  }
  .description > :global(*) {
    pointer-events: auto;
  }
  /* The grid of thumbnails takes the height there is and never makes any: out
     of the flow, eighty liveries do not stretch the scene. */
  .choices {
    grid-area: choices;
    width: 208px;
    pointer-events: none;
  }
  .fit {
    position: absolute;
    inset: 0;
  }
  .fit > :global(*) {
    pointer-events: auto;
  }
  /* Room to spare: every skin that holds in the height. Less, a few rows, and
     the car goes under them. */
  @container detail (max-width: 1300px) {
    .choices {
      --rows: 4;
    }
  }
  @container detail (max-width: 1080px) {
    .scene {
      column-gap: 24px;
      padding: 18px 24px;
    }
    .choices {
      --rows: 3;
    }
  }
  @container detail (max-width: 620px) {
    .choices {
      --columns: 1;
      --rows: 2;
      width: 112px;
    }
  }
  .band {
    flex: none;
    min-height: calc(22 * var(--vh));
    padding: 14px 32px;
    border-top: 1px solid var(--line);
    /* Between two cards, here and in `CarBand`. */
    --between: 14px;
  }
  .track {
    display: flex;
    flex-wrap: wrap;
    gap: var(--between);
  }
  @container detail (max-width: 1180px) {
    .band {
      padding: 10px 24px;
      --between: 10px;
    }
  }
</style>
