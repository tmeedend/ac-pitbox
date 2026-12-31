<script lang="ts">
  // What the car or the track is, over the scene (REFONTE§7.2): where and when
  // it is from and its class, its name — the largest text of the app —, who
  // made it, its brand and the use made of it. A part nobody knows is left out, with no orphan separator.
  //
  // What acts on these, and what is worth knowing without being worth reading
  // each time, shows when the block is pointed at or focused, on the line it
  // belongs to: "Why this class?" after the class, a pencil after the name and
  // another after the brand, the way to write a missing description. Their
  // room is always kept, so nothing moves — but the car or the picture may
  // stand in it: only what is marked `data-takes` pushes it aside (`DetailMainTab`).
  import type { ModDetail } from "$lib/library/library";
  import type { CategoryOp } from "$lib/library/categoryDecision";
  import type { FicheIdentity } from "$lib/detail/identityEdit";
  import { previewSrc } from "$lib/library/library";
  import { carEmblem } from "$lib/library/brandLogos.svelte";
  import { shownClass, trackLevelLabel } from "$lib/library/carClasses.svelte";
  import { countryLabel, flagFor } from "$lib/flags.svelte";
  import { usageLine } from "$lib/detail/odometer";
  import { t } from "$lib/i18n/index.svelte";
  import { editBrand } from "$lib/workshop/termFocus.svelte";
  import Pencil from "$lib/components/ui/Pencil.svelte";
  import Emblem from "$lib/components/ui/Emblem.svelte";
  import ClassChip, { type FicheCategoryEdit } from "./ClassChip.svelte";
  import ClassWhyLine from "./ClassWhyLine.svelte";
  import IdentityEdit from "./IdentityEdit.svelte";

  interface Props {
    detail: ModDetail;
    identity: FicheIdentity;
    /** A car's class, to choose from; a track's level is only read. */
    categoryEdit?: FicheCategoryEdit;
    oncategory: (op: CategoryOp) => void;
    /** There is no description: the way to write one is here. */
    ondescribe?: () => void;
  }
  let { detail: d, identity, categoryEdit, oncategory, ondescribe }: Props = $props();

  const name = $derived(d.display_name ?? d.id_interne);
  const flag = $derived(flagFor(d.country));
  const emblem = $derived(d.kind === "Car" ? carEmblem(d.badge, d.brand) : null);
  let editing = $state(false);

  /** Two lines at most: a longer name is written smaller, step by step, and
   * only cut past the last one. Measured, since the width left depends on the
   * window, the zoom and the skins beside it. */
  const SHRINK = [1, 0.82, 0.68, 0.56];
  let title = $state<HTMLElement | null>(null);
  $effect(() => {
    void name;
    const el = title;
    const box = el?.parentElement;
    if (!el || !box) return;
    const fit = () => {
      for (const step of SHRINK) {
        el.style.setProperty("--shrink", String(step));
        // A quarter over, not a pixel: the glyphs themselves stand out of a
        // line this tight, and a third line is half as much again.
        if (el.scrollHeight <= el.clientHeight * 1.25) break;
      }
    };
    fit();
    const watch = new ResizeObserver(fit);
    watch.observe(box);
    return () => watch.disconnect();
  });
</script>

<div class="id" class:editing>
  {#if !editing}
    <div class="line">
      {#if flag}<img class="flag" src={flag} alt="" />{/if}
      {#if d.country}<span data-takes>{countryLabel(d.country)}</span>{/if}
      {#if d.year}<span class="mono" data-takes>{d.year}</span>{/if}
      {#if categoryEdit}
        <span class="class" data-takes><ClassChip category={shownClass(d)} edit={categoryEdit} /></span>
        <div class="more why"><ClassWhyLine detail={d} {oncategory} /></div>
      {:else if d.track_level}
        <span class="class level mono" data-takes>{trackLevelLabel(d.track_level)}</span>
      {/if}
    </div>
  {/if}
  <!-- One form, never moved: it holds what is being typed. Open, it takes the
       place of the whole block. -->
  <div class="name" data-takes={editing ? "" : undefined}>
    {#if !editing}<h1 data-takes bind:this={title} title={name}>{name}</h1>{/if}
    <span class="pen" class:more={!editing}><IdentityEdit {identity} bind:editing /></span>
  </div>
  {#if !editing}
    <div class="line by">
      {#if d.author}<span data-takes>{t("detail.byAuthor", { author: d.author })}</span>{/if}
      {#if d.brand}
        <span class="fact" data-takes>
          {#if emblem}<Emblem src={previewSrc(emblem.path) ?? ""} plaque={emblem.plaque} size={16} />{/if}{d.brand}
          <!-- The brand itself, in its editor (TAXO§10): this car's own brand is
               in the form of the pencil beside the name. -->
          {#if d.kind === "Car"}
            {@const brand = d.brand}
            <span class="more brand-pen"><Pencil label={t("detail.editBrand", { brand })} onclick={() => void editBrand(brand)} /></span>
          {/if}
        </span>
      {/if}
      <span class="fact" data-takes>{usageLine(d)}</span>
      {#if ondescribe}
        <button class="more" type="button" onclick={ondescribe}>{t("detail.addDescription")}</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .id {
    /* Text over a picture nobody chose for it. */
    text-shadow: 0 1px 3px rgb(0 0 0 / 70%);
  }
  .line {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 24px;
    font-size: 16px;
  }
  .flag {
    height: 20px;
  }
  /* The chip keeps the header's look, at this line's size. */
  .class,
  .class :global(.cat) {
    font-size: 13px;
  }
  .class {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .level {
    color: var(--rosso-bright);
  }
  .name {
    display: flex;
    align-items: flex-end;
    gap: 8px;
    margin: 2px 0;
  }
  h1 {
    min-width: 0;
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    overflow-wrap: anywhere;
    font-size: calc(var(--shrink, 1) * clamp(32px, 2.2cqw + 24px, 58px));
    line-height: 1.15;
    /* Room for the last line's descenders, which this height would cut. */
    padding-bottom: 0.12em;
    margin-bottom: -0.12em;
    font-weight: 700;
    letter-spacing: -0.01em;
  }
  .by {
    flex-wrap: wrap;
    gap: 0 16px;
    font-size: 16px;
    color: var(--txt2);
  }
  .more {
    opacity: 0;
    transition: opacity 0.15s;
  }
  /* Read over whatever they reach, a white picture included. */
  .line .more {
    padding: 2px 8px;
    background: rgb(8 8 12 / 78%);
  }
  .line .brand-pen {
    padding: 0;
    background: none;
  }
  .id:hover .more,
  .id:focus-within .more {
    opacity: 1;
  }
  /* One line high whatever it says: hidden, a long explanation pushed the name
     down in a small window. Shown, it runs over what is below. */
  .line .why {
    flex: 1;
    min-width: 0;
    height: 24px;
    padding: 0;
    background: none;
    position: relative;
    z-index: 1;
  }
  .why :global(.why) {
    padding: 4px 8px;
    background: rgb(8 8 12 / 90%);
    color: var(--txt2);
    line-height: 1.3;
  }
  .fact {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }
  .by button {
    color: var(--txt2);
    font-size: 12px;
    text-decoration: underline;
  }
  .editing {
    width: 480px;
    max-width: 100%;
    padding: 14px 16px;
    background: var(--panel);
    border: 1px solid var(--line);
    text-shadow: none;
  }
  .editing .pen {
    flex: 1;
  }
  @media (prefers-reduced-motion: reduce) {
    .more {
      transition: none;
    }
  }
</style>
