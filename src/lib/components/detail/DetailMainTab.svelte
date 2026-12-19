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

<!-- RANGÉE HAUTE : héros + panneau données -->
<div class="row top" class:track={!isCar}>
  <!-- Colonne principale (§7.2) : l'aperçu, le sélecteur qui le pilote,
       puis le bloc textuel en dernier — sa longueur est imprévisible, il ne
       doit donc rien repousser. Le sélecteur est un FRÈRE du héros et non
       son enfant : `.hero` est un conteneur flex centré à ratio fixe, un
       second enfant s'y retrouvait posé au milieu de l'image (signalé). -->
  <div class="maincol">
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
  .row {
    display: grid;
    gap: 1px;
    /* Fond de page (`.page`, plus bas), pas une couleur de carte : c'est ce
       qui se voit dans l'interligne de 1px entre héros et panneau de
       données, et sous le héros lui-même quand celui-ci (16:9, jamais
       étiré — voir `.hero` dans DetailHero) est plus court que sa ligne. `--line`
       y ressortait comme un gris clair qui ne se voyait nulle part ailleurs
       (bug réel signalé). */
    background: var(--card);
  }
  .row.top {
    grid-template-columns: 1.4fr 1fr;
    /* **La rangée se referme sur son contenu.** Par défaut une colonne de
       grille s'étire à la hauteur de la plus haute, et le panneau de données —
       qui porte un fond — courait donc jusqu'en bas de la page alors qu'il
       n'avait de contenu que sur un tiers. Le vide se voyait surtout sur un
       circuit, dont la colonne est la plus maigre. Avec `start`, chaque colonne
       s'arrête où son contenu s'arrête, et le cas inverse — une colonne de
       droite plus haute que l'aperçu, un circuit à vingt habillages — se règle
       du même coup : elle s'allonge, l'aperçu reste aligné en haut, et rien ne
       casse la rangée. */
    align-items: start;
  }
  /* Une seule colonne quand la place manque : l'aperçu, puis le panneau.
     **Requête de conteneur et non de média** : la fiche ne voit pas la fenêtre
     mais ce qui lui reste une fois le rail et la colonne de session pris — et
     le zoom d'interface (un `zoom` CSS sur `<html>`, §13) déplace le seuil
     d'une requête de média sans déplacer la largeur réellement disponible.
     The `detail` container is declared by DetailPage's `.page`. */
  @container detail (max-width: 1100px) {
    .row.top,
    .row.top.track {
      grid-template-columns: 1fr;
    }
  }
  .row.track {
    grid-template-columns: 1fr 1fr;
  }

  /* Colonne principale : le héros garde son ratio et sa taille propres, le
     sélecteur et le bloc textuel s'empilent dessous. */
  .maincol {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    /* `align-self` appartient désormais à la colonne, plus au héros : c'est
       elle qui est l'élément de grille. Sur le héros, dans une colonne flex,
       il ne voudrait plus dire « ne t'étire pas en hauteur » mais « ne t'étire
       pas en largeur » — et un héros de voiture, dont le média est en absolu,
       n'a pas de largeur propre : il se réduirait à rien. */
    align-self: start;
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
