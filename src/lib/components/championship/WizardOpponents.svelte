<script lang="ts">
  // Where the wizard's opponents are drawn from (CHAMP§14.1bis): the pool's
  // choices, what the chosen one gives, and what it cannot fill.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { t } from "$lib/i18n/index.svelte";
  import type { CarClass } from "$lib/championship/championship";
  import { carClassName } from "$lib/championship/labels";
  import type { PoolChoice } from "$lib/championship/wizard";
  import { poolName, type WizardPool } from "$lib/championship/wizardPool.svelte";
  import { previewSrc } from "$lib/library/library";
  import { webSearchUrl } from "$lib/online/outside";
  import ImageSelectDropdown from "$lib/components/ui/ImageSelectDropdown.svelte";
  import RangeSlider from "$lib/components/ui/RangeSlider.svelte";
  import Seg from "$lib/components/ui/Seg.svelte";

  let {
    pool,
    classRows,
    onpick,
    onmanual,
  }: {
    pool: WizardPool;
    classRows: CarClass[];
    /** Another choice, or « same era » on these years. */
    onpick: (choice: PoolChoice, years?: [number, number]) => void;
    /** The picker of « By hand ». */
    onmanual: () => void;
  } = $props();
</script>

<div class="lbl">{t("championship.wizard.poolTitle")}</div>
<Seg items={pool.items} value={pool.choice} onselect={(v) => onpick(v as PoolChoice)} />
{#if pool.choice === "era" && pool.span && pool.years}
  <div class="years">
    <RangeSlider
      label={t("championship.wizard.eraYears.label")}
      lowLabel={t("championship.wizard.eraYears.from")}
      highLabel={t("championship.wizard.eraYears.to")}
      low={pool.years[0]}
      high={pool.years[1]}
      min={pool.span[0]}
      max={pool.span[1]}
      onchange={(low, high) => onpick("era", [low, high])}
    />
  </div>
{/if}
<p class="quiet small">{pool.line}{pool.undatedOut ? ` · ${t("championship.wizard.eraYears.undatedOut", { count: pool.undatedOut })}` : ""}</p>
{#if pool.choice === "same_car" && pool.liveries.length}
  <ImageSelectDropdown
    label={t("championship.wizard.playerLivery")}
    options={pool.liveries.map((l) => ({ id: l.id, name: l.name, image: previewSrc(l.livery ?? l.preview) }))}
    selectedId={pool.playerSkin ?? pool.liveries[0].id}
    placeholder={t("championship.wizard.playerLivery")}
    emptyText={t("session.noSkinsAvailable")}
    onselect={(id) => (pool.playerSkin = id)}
  />
{/if}
{#if pool.choice === "manual"}
  <button class="btn pick" type="button" onclick={onmanual}>{t("championship.wizard.pickOpponents")}</button>
{/if}
{#if classRows.length}
  {#each pool.emptyClasses as c (c.id)}
    {#if pool.noneInstalled(c.id)}
      <div class="warnbox">
        {t("championship.wizard.noClassCar", { name: carClassName(c) })}
        <button class="link" type="button" onclick={() => void openUrl(webSearchUrl(carClassName(c))).catch((e) => console.error("openUrl", e))}>
          {t("championship.wizard.searchClass", { name: carClassName(c) })}
        </button>
      </div>
    {:else}
      <p class="warnbox">{t("championship.wizard.noClassCarInPool", { name: carClassName(c) })}</p>
    {/if}
  {/each}
  {#each classRows as c (c.id)}
    {@const short = pool.repeatingClasses.find((x) => x.id === c.id)}
    {#if short}
      <p class="warnbox">{t("championship.wizard.classRepeats", { name: carClassName(c), found: short.found, places: short.places })}</p>
    {/if}
  {/each}
{:else if pool.shortfall}
  <div class="warnbox short">
    <span>{t(pool.shortfall.kind === "empty" ? "championship.wizard.poolEmpty" : "championship.wizard.poolRepeats", { found: pool.shortfall.found, places: pool.shortfall.places })}</span>
    {#if pool.repair}
      {@const repair = pool.repair}
      <button class="btn" type="button" onclick={() => onpick(repair.choice)}>
        {t("championship.wizard.takePool", { choice: poolName(repair.choice), count: repair.found })}
      </button>
    {/if}
  </div>
{/if}

<style>
  .quiet {
    color: var(--muted);
    margin: 0;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    color: var(--blue);
    cursor: pointer;
    text-align: left;
  }
  .years {
    max-width: 320px;
  }
  .small {
    font-size: 12px;
  }
  .pick {
    align-self: flex-start;
  }
  .short {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
</style>
