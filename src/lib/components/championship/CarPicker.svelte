<script lang="ts">
  // Picks cars for a season being created (CHAMP§14.1bis): the player's, or
  // the opponents' pool by hand. The library's own search (`matchesQuery`),
  // its thumbnails; « Fits the season » narrows to what goes with the
  // discipline and the ruleset's classes. Oldest first, the list opens on the
  // car picked, else on the season's year.
  import { onMount, tick } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { matchesQuery } from "$lib/library/cardSearch";
  import { previewSrc, type ModCard } from "$lib/library/library";
  import { chronological, seasonCars, type Fit } from "$lib/championship/wizard";
  import { scrollIntoContainer } from "$lib/shell/shellScroll";
  import Modal from "$lib/components/ui/Modal.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";

  interface Props {
    cars: ModCard[];
    fit: Fit | null;
    season: number | null;
    /** Cars that go with the season beyond its discipline's fit. */
    also?: (car: ModCard) => boolean;
    /** What the season takes beyond the discipline: its ruleset's classes. */
    within?: (car: ModCard) => boolean;
    /** The ruleset's suggested cars that are installed, tagged as such. */
    suggested: string[];
    selected: string[];
    /** Several cars, confirmed at the end; else one, picked by its click. */
    multiple?: boolean;
    onpick: (ids: string[]) => void;
    onclose: () => void;
  }
  const { cars, fit, season, also, within = () => true, suggested, selected, multiple = false, onpick, onclose }: Props = $props();

  let query = $state("");
  let fitsOnly = $state(true);
  let chosen = $state<string[]>([]);
  let field = $state<HTMLInputElement | null>(null);
  let listEl = $state<HTMLUListElement | null>(null);

  onMount(async () => {
    chosen = [...selected];
    field?.focus();
    // Open on the car picked, else on the one closest to the season's year.
    const fitting = fit ? seasonCars(cars, fit, season, also).filter(within) : [];
    const target = selected.find((id) => list.some((c) => c.id_interne === id)) ?? fitting[0]?.id_interne;
    await tick();
    const el = target ? listEl?.querySelector<HTMLElement>(`[data-car="${CSS.escape(target)}"]`) : null;
    if (el) scrollIntoContainer(el, "center");
  });

  const name = (c: ModCard) => c.display_name ?? c.id_interne;
  const list = $derived.by(() => {
    const base = fitsOnly && fit ? seasonCars(cars, fit, season, also).filter(within) : cars;
    return chronological(base).filter((c) => matchesQuery(c, query));
  });

  function click(id: string) {
    if (!multiple) return onpick([id]);
    chosen = chosen.includes(id) ? chosen.filter((x) => x !== id) : [...chosen, id];
  }
</script>

<Modal title={t(multiple ? "championship.wizard.pickOpponents" : "championship.wizard.pickCar")} {onclose} width="600px">
  <div class="top">
    <input class="input search" bind:this={field} bind:value={query} placeholder={t("championship.wizard.searchCar")} aria-label={t("championship.wizard.searchCar")} />
    {#if fit}
      <span class="lbl">{t("championship.wizard.fitsSeason")}</span>
      <Switch on={fitsOnly} label={t("championship.wizard.fitsSeason")} onclick={() => (fitsOnly = !fitsOnly)} />
    {/if}
  </div>
  {#if list.length === 0}
    <p class="empty">{t("championship.wizard.noCarFits")}</p>
  {:else}
    <ul class="list" bind:this={listEl}>
      {#each list as c (c.id_interne)}
        <li data-car={c.id_interne}>
          <button class="item" class:on={multiple ? chosen.includes(c.id_interne) : selected.includes(c.id_interne)} type="button" onclick={() => click(c.id_interne)}>
            <span class="thumb">{#if c.preview}<img src={previewSrc(c.preview)} alt="" loading="lazy" />{/if}</span>
            <span class="what">
              <span class="name">{name(c)}</span>
              {#if suggested.includes(c.id_interne)}<span class="tag">{t("championship.wizard.suggestedCar")}</span>{/if}
            </span>
            {#if c.year}<span class="year mono">{c.year}</span>
            {:else if season !== null}<span class="year unknown">{t("championship.wizard.unknownYear")}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.cancel")}</button>
    {#if multiple}
      <button class="btn btn-primary" type="button" disabled={!chosen.length} onclick={() => onpick(chosen)}>
        {t("championship.wizard.pickCount", { count: chosen.length })}
      </button>
    {/if}
  {/snippet}
</Modal>

<style>
  .top {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .search {
    flex: 1;
  }
  .empty {
    color: var(--muted);
    margin: 14px 0 4px;
  }
  .list {
    list-style: none;
    margin: 10px 0 0;
    padding: 0;
    max-height: calc(55 * var(--vh));
    overflow: auto;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 6px 8px;
    text-align: left;
    background: transparent;
    border: none;
    color: var(--txt2);
    cursor: pointer;
  }
  .item:hover {
    background: var(--raised);
    color: var(--txt);
  }
  .item.on {
    background: var(--raised);
    color: var(--txt);
    box-shadow: inset 2px 0 0 var(--rosso);
  }
  .thumb {
    width: 64px;
    height: 36px;
    flex-shrink: 0;
    background: var(--raised);
    overflow: hidden;
  }
  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .what {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tag {
    color: var(--muted);
    font-size: 11.5px;
  }
  .year {
    color: var(--muted);
    flex-shrink: 0;
  }
  /* An undated car, in « same era » after the dated ones (CHAMP§14.1bis). */
  .year.unknown {
    color: var(--faint);
    font-size: 11.5px;
  }
</style>
