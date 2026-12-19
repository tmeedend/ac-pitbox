<script lang="ts">
  // The first tab of a car's or a track's detail page (§7.1): the preview, the
  // picker that drives it, the data cards and the text block.
  //
  // It only lays out: the page (`DetailPage`) owns the data, the selection and
  // what gets pushed to the session, because this tab is unmounted on every
  // tab switch and state kept here would be lost each time.
  import {
    previewSrc,
    type ModDetail,
    type LayoutOrigin,
  } from "$lib/library/library";
  import type { SkinItem } from "$lib/launch/launch";
  import type { WikiPanel } from "$lib/wiki/wiki";
  import type { SheetSounds } from "$lib/detail/sheetSounds.svelte";
  import type { SheetTrackSkins } from "$lib/detail/sheetTrackSkins.svelte";
  import { setThumbnailSkin } from "$lib/preferred";
  import { trackLength } from "$lib/detail/trackLength";
  import { t } from "$lib/i18n/index.svelte";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import MyTimes from "$lib/components/results/MyTimes.svelte";
  import TrackOnline from "$lib/components/online/TrackOnline.svelte";
  import DetailHero from "./DetailHero.svelte";
  import CarSpecsBlock from "./CarSpecsBlock.svelte";
  import EngineSoundBlock from "./EngineSoundBlock.svelte";
  import PickerCard from "./PickerCard.svelte";
  import TrackInfoBlock from "./TrackInfoBlock.svelte";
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
    /** Unfolded picker grid, folded at each opening of a sheet (§7.3). */
    pickerOpen: boolean;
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
    pickerOpen = $bindable(),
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

  /** Right click on a livery of the unfolded grid. */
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
  </div>
</div>

<div class="row">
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
      <PickerCard
        title={t("detail.skinsLabel")}
        items={skins.map((sk) => ({
          id: sk.id,
          name: sk.name,
          // `livery.png` — couleurs et motif de la livrée seule — et non la
          // photo de la voiture entière : à 20 px dans une liste déroulante,
          // celle-ci ne montre plus rien. Même choix que le sélecteur de la
          // colonne de session, et la convention de CM. La photo reprend ses
          // droits dans la grille dépliée, où elle a la place.
          thumb: previewSrc(sk.livery ?? sk.preview, revision),
          image: previewSrc(sk.preview, revision),
          livery: previewSrc(sk.livery, revision),
          mark: sk.id === thumbSkinId ? t("detail.thumbnailSkin") : null,
        }))}
        index={skinIndex}
        onpick={onpickskin}
        oncontext={(index, e) => (skinMenu = { x: e.clientX, y: e.clientY, index })}
        expanded={pickerOpen}
        ontoggle={() => (pickerOpen = !pickerOpen)}
        emptyText={t("detail.noSkins")}
        cellTitle={t("detail.chooseSkinTooltip")}
      />
      <!-- The car as driven (RESULTAT§10): with its data, under the skins. -->
      <MyTimes modId={d.id_interne} isCar={true} />
    {:else}
      <TrackInfoBlock detail={d} layout={d.track?.layouts[layoutIndex]} addedLayouts={layoutOrigins.length} />
      <TrackSkinsBlock
        skins={trackSkins.list}
        active={trackSkins.active}
        loading={trackSkins.loading}
        busy={trackSkins.busy}
        ontoggle={(name) => trackSkins.toggle(name)}
      />
      <!-- Même carte que le sélecteur de livrée, et même raison : il vit
           parmi les cartes de la colonne, il en prend le cadre. -->
      <PickerCard
        title={t("detail.layoutsLabel")}
        fit="contain"
        items={d.track?.layouts.map((l, i) => {
          const from = originOf(l.id);
          const outline = previewSrc(l.outline);
          return {
            id: l.id || String(i),
            name: l.name,
            thumb: outline,
            image: outline,
            origin: from
              ? {
                  label: t("detail.layoutFromLayer"),
                  title: t("detail.layoutFromLayerTip", { layer: from.layer_name }),
                }
              : null,
          };
        }) ?? null}
        index={layoutIndex}
        onpick={onpicklayout}
        expanded={pickerOpen}
        ontoggle={() => (pickerOpen = !pickerOpen)}
        emptyText={t("detail.singleLayout")}
        cellTitle={t("detail.chooseLayoutTooltip")}
        note={trackLength(d.track?.layouts[layoutIndex]?.length) ?? undefined}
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

<!-- ZONE 2 — le bloc de lecture, pleine largeur mais **contenu centré sur
     une largeur de mesure**. Il occupait jusqu'ici le bas de la colonne de
     gauche, où une description de trois mots laissait la colonne de droite
     courir seule sur toute la hauteur de la page. Sorti de la rangée, il la
     laisse se refermer sur la hauteur de l'aperçu, et gagne au passage une
     ligne lisible : un paragraphe qui court sur 900 px se relit mal, l'œil
     perdant le début de la ligne suivante. -->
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
  .data {
    background: var(--card);
    padding: 14px;
    min-width: 0;
  }
  /* La rangée se refermant sur son contenu, la marge basse de la dernière
     carte se lirait comme un reste de l'ancien fond qui courait jusqu'en bas.
     `:global` because the cards are now child components, whose root elements
     do not carry this component's scoping class. */
  .data > :global(:last-child) {
    margin-bottom: 0;
  }
</style>
