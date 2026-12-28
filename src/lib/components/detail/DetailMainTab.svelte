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
  import { freeArea, pictureHeight, type Rect } from "$lib/detail/freeArea";
  import { cockpitSeatAvailable, interiorView } from "$lib/detail/interiorView.svelte";
  import { zoomFactor } from "$lib/shell/zoom.svelte";
  import { shortLayoutNames } from "$lib/detail/layoutNames";
  import { setThumbnailSkin } from "$lib/preferred";
  import { errorText } from "$lib/errors";
  import { t } from "$lib/i18n/index.svelte";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import ImageBackdrop from "$lib/components/ui/ImageBackdrop.svelte";
  import TrackOnline from "$lib/components/online/TrackOnline.svelte";
  import type { FicheCategoryEdit } from "./ClassChip.svelte";
  import CarPreview3D from "./CarPreview3D.svelte";
  import SceneImage from "./SceneImage.svelte";
  import SceneTools from "./SceneTools.svelte";
  import SheetDescription from "./SheetDescription.svelte";
  import SheetIdentity from "./SheetIdentity.svelte";
  import CarSpecsBlock from "./CarSpecsBlock.svelte";
  import EngineSoundBlock from "./EngineSoundBlock.svelte";
  import SelectionGrid from "./SelectionGrid.svelte";
  import CarFigures from "./CarFigures.svelte";
  import TrackFigures from "./TrackFigures.svelte";
  import TrackSkinsBlock from "./TrackSkinsBlock.svelte";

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

  /** The room the blocks laid over the scene leave, and the height the
   * description takes in it, as shares of the scene (0 to 1): CSS and the
   * camera read them the same way, whatever the interface's zoom. Measured: a
   * name, a zoom, a window or a number of skins changes them all. */
  let sceneEl = $state<HTMLElement | null>(null);
  let free = $state<Rect>({ left: 0, top: 0, right: 1, bottom: 1 });
  let text = $state(0);
  /** The car's, above the description; the picture is centred with it. */
  let carArea = $state<Rect>({ left: 0, top: 0, right: 1, bottom: 1 });
  /** Of every preview the game and the mods ship, and about what a turning car
   * needs: the room found is the same in both modes. */
  const RATIO = 16 / 9;
  /** Room kept for the description when the area is chosen, from its length:
   * its real height depends on the area, and choosing by it could go back and
   * forth. */
  const textRoom = $derived(description ? 40 + 20 * Math.min(3, Math.floor(description.length / 90)) : 0);
  /** The picture is not enlarged past this, in pixels of the window. */
  let widest = $state(Infinity);
  $effect(() => {
    // What makes a block come and go.
    const content = { ratio: RATIO, widest: in3d ? Infinity : widest, under: textRoom };
    void [d.id_interne, d.display_name, why, skins.length, d.track?.layouts.length, description];
    const el = sceneEl;
    if (!el) return;
    const blocks = [...el.querySelectorAll(".identity, .sel-grid, .commands")];
    const teaser = el.querySelector(".description");
    const measure = () => {
      // Unfolded, the grid lies over the car: nothing moves under it.
      if (el.querySelector(".sel-grid.open")) return;
      const s = el.getBoundingClientRect();
      if (!s.width || !s.height) return;
      const zoom = untrack(zoomFactor);
      const gap = 24 * zoom;
      const taken = blocks
        .map((b) => {
          // The identity by what it always shows: the rest comes on hover.
          const parts = [...b.querySelectorAll("[data-takes]")];
          const rects = (parts.length ? parts : [b]).map((p) => p.getBoundingClientRect());
          return {
            left: Math.min(...rects.map((r) => r.left)),
            top: Math.min(...rects.map((r) => r.top)),
            right: Math.max(...rects.map((r) => r.right)),
            bottom: Math.max(...rects.map((r) => r.bottom)),
          };
        })
        .filter((r) => r.right > r.left && r.bottom > r.top)
        .map((r) => ({ left: r.left - gap, top: r.top - gap, right: r.right + gap, bottom: r.bottom + gap }));
      const within = { left: s.left + gap, top: s.top + gap, right: s.right - gap, bottom: s.bottom - gap };
      const r = freeArea(within, taken, { ...content, under: content.under * zoom });
      const share = (a: Rect): Rect => ({
        left: (a.left - s.left) / s.width,
        top: (a.top - s.top) / s.height,
        right: (a.right - s.left) / s.width,
        bottom: (a.bottom - s.top) / s.height,
      });
      free = share(r);
      const words = teaser?.getBoundingClientRect() ?? { width: 0, height: 0 };
      text = words.height / s.height;

      // The car stands over its description. In a small window the controls
      // leave the two a narrow strip, while above them the scene is free from
      // edge to edge: the car goes there when it gains by it.
      const over = { ...r, bottom: r.bottom - words.height };
      const middle = (r.left + r.right) / 2;
      const under = { left: middle - words.width / 2, right: middle + words.width / 2, top: over.bottom, bottom: r.bottom };
      const alone = { ratio: RATIO, widest: Infinity, under: 0 };
      const wider = freeArea(within, [...taken, under], alone);
      carArea = share(pictureHeight(wider, alone) > 1.25 * pictureHeight(over, alone) ? wider : over);
    };
    const watch = new ResizeObserver(measure);
    for (const b of [el, ...blocks, teaser]) if (b) watch.observe(b);
    return () => watch.disconnect();
  });

  let describe = $state<SheetDescription | null>(null);
  const description = $derived((isCar ? d.specs?.description : d.track?.description) ?? null);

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
  <section class="scene" bind:this={sceneEl}>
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
    <div
      class="middle"
      class:in3d
      style:left="{free.left * 100}%"
      style:top="{free.top * 100}%"
      style:width="{(free.right - free.left) * 100}%"
      style:height="{(free.bottom - free.top) * 100}%"
      style:--text="{(text / (free.bottom - free.top)) * 100}cqh"
    >
      {#if !in3d && heroImg}
        <SceneImage
          src={heroImg}
          alt={d.display_name ?? d.id_interne}
          onwidest={(px) => (widest = px)}
          outline={isCar ? null : previewSrc(d.track?.layouts[layoutIndex]?.outline ?? null)}
        />
      {/if}
      <div class="description" class:away={seated}>
        <!-- Keyed on the mod: another one opened under the unfolded panel closes
             it, rather than carrying one mod's draft onto the next. -->
        {#key d.id_interne}
          <SheetDescription
            bind:this={describe}
            text={description}
            overridden={!!d.description_user}
            onsave={ondescription}
          />
        {/key}
      </div>
    </div>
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
    <div class="commands"><SceneTools {has3d} {why} {showroomBusy} /></div>
  </section>

  <div class="band">
    {#if isCar}
      <CarFigures sheet={d.tech ?? { values: {}, edited: [], fallback: {} }} />
    {:else}
      <TrackFigures detail={d} layout={d.track?.layouts[layoutIndex]} />
    {/if}
  </div>

  <!-- shortcut: until the band holds the tech sheet, the track skins and the
       servers (trial's lot 4) and the scene its sound panel (lot 3), they stay
       under the fold; no height of their own, so the scene already has its final
       one. -->
  <div class="below"><div class="data">
    {#if isCar}
      <!-- Keyed on the car: another car opened under an open edit form
           closes it, rather than carrying one car's draft onto the next. -->
      {#key d.id_interne}<CarSpecsBlock detail={d} onchanged={ontechsaved} />{/key}
      <EngineSoundBlock
        modId={d.id_interne}
        sounds={sounds.list}
        busy={sounds.busy}
        freed={d.showcase}
        onpick={(subId) => sounds.pick(subId)}
        onlisten={(subId) => sounds.listen(subId)}
      />
    {:else}
      <TrackSkinsBlock
        skins={trackSkins.list}
        active={trackSkins.active}
        loading={trackSkins.loading}
        busy={trackSkins.busy}
        ontoggle={(name) => trackSkins.toggle(name)}
      />
      <TrackOnline trackId={d.id_interne} layouts={d.track?.layouts.map((l) => l.id) ?? []} />
    {/if}
  </div></div>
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
  /* All the height the tabs and the band leave, never a share of the window;
     below its minimum the page scrolls. The identity, the grid and the
     controls hold three corners; the car or the picture takes the room they
     leave (`.middle`), its description under it. Every threshold is a
     container query, on the width left to the sheet (`detail`, declared by
     DetailPage's `.page`). */
  .scene {
    position: relative;
    flex: 1;
    min-height: 440px;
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
    justify-self: start;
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
  .middle {
    position: absolute;
    container-type: size;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    pointer-events: none;
  }
  .middle.in3d {
    justify-content: flex-end;
  }
  .description {
    flex: none;
  }
  .description.away {
    display: none;
  }
  .description > :global(*) {
    pointer-events: auto;
  }
  .description > :global(.teaser) {
    padding-top: 14px;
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
    .description {
      --lines: 2;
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
    border-top: 1px solid var(--line);
    background: var(--panel);
  }
  .below {
    flex: none;
    height: 0;
  }
  .data {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    align-items: start;
    gap: 0 40px;
    padding: 0 32px 32px;
    background: var(--panel);
  }
  @container detail (max-width: 1000px) {
    .data {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  /* The cards become sections: the one title style and the one rule above it,
     no box and no fill. `:global` because the cards are child components. */
  .data :global(.blk) {
    background: none;
    border: none;
    border-top: 1px solid var(--line);
    margin: 0;
  }
  .data :global(.blk > .blk-h) {
    padding: 12px 0 10px;
    border-bottom: none;
  }
  .data :global(.blk > .blk-b) {
    padding: 0 0 16px;
  }
</style>
