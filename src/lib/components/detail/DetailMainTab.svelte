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
  import { previewSrc, type ModDetail, type LayoutOrigin } from "$lib/library/library";
  import type { CategoryOp } from "$lib/library/categoryDecision";
  import type { SkinItem } from "$lib/launch/launch";
  import type { FicheIdentity } from "$lib/detail/identityEdit";
  import type { SheetSounds } from "$lib/detail/sheetSounds.svelte";
  import type { SheetTrackSkins } from "$lib/detail/sheetTrackSkins.svelte";
  import { preview3dPrefs } from "$lib/preview3d/preview3dPrefs.svelte";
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
  /** Why a car is shown without its model, in the switch's place. */
  const why = $derived.by(() => {
    if (!isCar) return null;
    if (d.showcase) return t("showcase.no3d");
    if (!failed) return null;
    return [t("detail.preview3dUnavailable"), failed.reason && errorText(failed.reason)].filter(Boolean).join(" · ");
  });

  // **The wheel scrolls the page, Ctrl + wheel zooms the camera**
  // (REFONTE§7.2). Stopped here, in the capture phase, before it reaches the
  // canvas: the orbit controls and the cockpit's field of view never see it.
  // Nothing is cancelled, so the listener stays passive.
  function plainWheelToPage(el: HTMLElement) {
    const wheel = (e: WheelEvent) => {
      if (!e.ctrlKey) e.stopPropagation();
    };
    el.addEventListener("wheel", wheel, { capture: true, passive: true });
    return () => el.removeEventListener("wheel", wheel, { capture: true });
  }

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
  <section class="scene">
    {#if in3d}
      <div class="model" {@attach plainWheelToPage}>
        <CarPreview3D
          carId={d.id_interne}
          skinId={skins[skinIndex]?.id ?? null}
          carClass={d.car_class}
          {revision}
          cockpit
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
    <div class="description">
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
    {#if !in3d && heroImg}
      <div class="picture">
        <SceneImage
          src={heroImg}
          alt={d.display_name ?? d.id_interne}
          outline={isCar ? null : previewSrc(d.track?.layouts[layoutIndex]?.outline ?? null)}
        />
      </div>
    {/if}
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
     below its minimum the page scrolls. A grid, so that each block has its
     place whatever the mode: the picture stands beside the description. Every
     threshold is a container query, on the width left to the sheet (`detail`,
     declared by DetailPage's `.page`). */
  .scene {
    position: relative;
    flex: 1;
    min-height: 440px;
    overflow: hidden;
    display: grid;
    grid-template: "identity identity choices" auto "description picture choices" 1fr "commands picture choices" auto /
      minmax(220px, 20%) minmax(0, 1fr) auto;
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
      linear-gradient(270deg, rgb(8 8 12 / 45%), transparent 24%);
    pointer-events: none;
  }
  /* Only as wide as what they hold: beside them, the pointer turns the car. */
  .identity {
    grid-area: identity;
    justify-self: start;
    max-width: 100%;
    margin-bottom: 18px;
  }
  .description {
    grid-area: description;
    align-self: start;
  }
  .commands {
    grid-area: commands;
    align-self: end;
    justify-self: start;
  }
  .identity,
  .commands,
  .description > :global(.teaser),
  .picture,
  .choices {
    position: relative;
  }
  .picture {
    grid-area: picture;
    min-width: 0;
    min-height: 0;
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
  @container detail (max-width: 1080px) {
    .scene {
      grid-template: "identity choices" auto "description choices" auto "picture choices" 1fr "commands choices" auto /
        minmax(0, 1fr) auto;
      column-gap: 24px;
      padding: 18px 24px;
    }
    .identity {
      margin-bottom: 10px;
    }
    .description {
      --lines: 2;
    }
    .picture {
      margin: 10px 0;
      min-height: 120px;
    }
  }
  @container detail (max-width: 1000px) {
    .choices {
      --columns: 1;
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
