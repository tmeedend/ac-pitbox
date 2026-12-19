<script lang="ts">
  // The first tab of a car's or a track's detail page (§7.1), as a fixed frame
  // (REFONTE§7.2): the scene, the selection strip against it, the key figures,
  // then two columns — reading on the left, the rest of the data on the right.
  // Whatever a mod brings or lacks, only these columns change height; each
  // piece of information appears once on the tab.
  //
  // It only lays out: the page (`DetailPage`) owns the data, the selection and
  // what gets pushed to the session, because this tab is unmounted on every
  // tab switch and state kept here would be lost each time.
  import { previewSrc, type ModDetail, type LayoutOrigin } from "$lib/library/library";
  import type { SkinItem } from "$lib/launch/launch";
  import type { WikiPanel } from "$lib/wiki/wiki";
  import type { SheetSounds } from "$lib/detail/sheetSounds.svelte";
  import type { SheetTrackSkins } from "$lib/detail/sheetTrackSkins.svelte";
  import { setThumbnailSkin } from "$lib/preferred";
  import { t } from "$lib/i18n/index.svelte";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import MyTimes from "$lib/components/results/MyTimes.svelte";
  import TrackOnline from "$lib/components/online/TrackOnline.svelte";
  import DetailHero from "./DetailHero.svelte";
  import CarSpecsBlock from "./CarSpecsBlock.svelte";
  import EngineSoundBlock from "./EngineSoundBlock.svelte";
  import SelectionStrip from "./SelectionStrip.svelte";
  import CarFigures from "./CarFigures.svelte";
  import TrackFigures from "./TrackFigures.svelte";
  import TrackSkinsBlock from "./TrackSkinsBlock.svelte";
  import DescriptionCard, { type TextTab } from "./DescriptionCard.svelte";

  interface Props {
    detail: ModDetail;
    isCar: boolean;
    /** Content revision of the page — see `contentRevision` in DetailPage. */
    revision: number;
    showroomBusy: boolean;
    /** Settings panel of the 3D preview; the page keeps it across tabs. */
    preview3dPanel: boolean;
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
    textTab: TextTab;
    wikiPanel: WikiPanel | null;
    onreloadwiki: (lang?: string) => void;
    ondescription: (value: string | null) => void;
    onnote: (value: string | null) => void;
    ontechsaved: () => void | Promise<void>;
  }
  let {
    detail: d,
    isCar,
    revision,
    showroomBusy,
    preview3dPanel = $bindable(),
    skins,
    skinIndex,
    thumbSkinId,
    onpickskin,
    layoutIndex,
    layoutOrigins,
    onpicklayout,
    sounds,
    trackSkins,
    textTab = $bindable(),
    wikiPanel,
    onreloadwiki,
    ondescription,
    onnote,
    ontechsaved,
  }: Props = $props();

  const originOf = $derived((layoutId: string) => layoutOrigins.find((o) => o.layout === layoutId) ?? null);

  // Image héros : voiture → skin sélectionné ; circuit → preview du layout
  // sélectionné ; sinon preview par défaut du mod.
  const heroImg = $derived.by(() => {
    if (isCar && skins[skinIndex]?.preview) return previewSrc(skins[skinIndex].preview, revision);
    const lay = d.track?.layouts[layoutIndex];
    if (!isCar && lay?.preview) return previewSrc(lay.preview, revision);
    return previewSrc(d.preview ?? null, revision);
  });

  /** Right click on a livery of the strip. */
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

<!-- The scene (REFONTE§7.2), on the blurred picture: the frame keeps the
     same height whatever the mod brings, only what is below it grows. -->
<div class="stage">
  {#if heroImg}<img class="backdrop" src={heroImg} alt="" />{/if}
  <div class="over">
    <DetailHero
      car={isCar}
      modId={d.id_interne}
      name={d.display_name ?? d.id_interne}
      image={heroImg}
      skinId={skins[skinIndex]?.id ?? null}
      carClass={d.car_class}
      {revision}
      outline={isCar ? null : previewSrc(d.track?.layouts[layoutIndex]?.outline ?? null)}
      freed={d.showcase}
      {showroomBusy}
      bind:panelOpen={preview3dPanel}
    />
    {#if isCar && skins.length > 1}
      <SelectionStrip
        label={t("detail.skinsLabel")}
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
    {:else if !isCar && (d.track?.layouts.length ?? 0) > 1}
      <SelectionStrip
        label={t("detail.layoutsLabel")}
        fit="contain"
        items={(d.track?.layouts ?? []).map((l, i) => {
          const from = originOf(l.id);
          return {
            id: l.id || String(i),
            name: l.name,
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
    {/if}
    {#if isCar}
      <CarFigures sheet={d.tech ?? { values: {}, edited: [], fallback: {} }} />
    {:else}
      <TrackFigures detail={d} layout={d.track?.layouts[layoutIndex]} />
    {/if}
  </div>
</div>

<div class="cols">
  <!-- Reading column: its length is anyone's guess, and nothing is below it. -->
  <DescriptionCard
    car={isCar}
    modKey={d.id_interne}
    text={isCar ? (d.specs?.description ?? null) : (d.track?.description ?? null)}
    overridden={!!d.description_user}
    notes={d.notes_user ?? null}
    {wikiPanel}
    bind:tab={textTab}
    {ondescription}
    {onnote}
    {onreloadwiki}
  />

  <div class="data">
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
      <!-- The car as driven (RESULTAT§10): with its data. -->
      <MyTimes modId={d.id_interne} isCar={true} />
    {:else}
      <TrackSkinsBlock
        skins={trackSkins.list}
        active={trackSkins.active}
        loading={trackSkins.loading}
        busy={trackSkins.busy}
        ontoggle={(name) => trackSkins.toggle(name)}
      />
      <MyTimes
        modId={d.id_interne}
        isCar={false}
        layoutNames={Object.fromEntries((d.track?.layouts ?? []).map((l) => [l.id, l.name]))}
      />
      <TrackOnline trackId={d.id_interne} layouts={d.track?.layouts.map((l) => l.id) ?? []} />
    {/if}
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
  /* The blurred backdrop of the scene, the session column's recipe
     (`SessionSlot`, low window): the picture in `cover`, slightly enlarged so
     the blur's soft fringe falls outside the box and is clipped, then darkened
     until text reads over it. The blur radius grows with the size — 3 px on
     the column's thumbnail, ~1 % of the width there as here. It fades out
     downwards: the stage melts into the page instead of ending on an edge. */
  .stage {
    position: relative;
    overflow: hidden;
  }
  .backdrop {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    transform: scale(1.08);
    filter: blur(14px) brightness(0.38);
    mask-image: linear-gradient(to bottom, #000 55%, transparent);
    pointer-events: none;
  }
  /* Positioned, so that it paints above the backdrop (tree order). */
  .over {
    position: relative;
  }
  /* Two columns under the frame, **without card backgrounds**: they may end
     at different heights, and what showed as a hole was the cards' fill, not
     the difference. Below the threshold only they stack — the scene, the
     strip and the figures above never move. A container query, not a media
     one: the zoom and what the rail and the session column take move a
     window threshold without moving the width left to the sheet. The
     `detail` container is declared by DetailPage's `.page`. */
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 0 40px;
    align-items: start;
    padding: 0 32px 32px;
  }
  @container detail (max-width: 1100px) {
    .cols {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  .data {
    min-width: 0;
  }
  /* The cards of the data column become sections: the one title style (red,
     mono, capitals) and the one rule above it, no box and no fill. `:global`
     because the cards are child components. */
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
