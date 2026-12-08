<script lang="ts">
  // The pole and fastest lap of each race of a round (DISC§14.2), in place of
  // the ruleset's single pole and fastest lap once a race has its own, and
  // the share of the winner's laps the fastest lap asks for.
  import { t } from "$lib/i18n/index.svelte";
  import type { Ruleset } from "$lib/championship/championship";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let { ruleset, update }: { ruleset: Ruleset; update: (change: (r: Ruleset) => void) => void } = $props();

  const bonuses = $derived(ruleset.race_bonuses ?? []);
</script>

<div class="blk-sub">{t("championship.ruleset.raceBonuses")}</div>
{#each bonuses as b, i (i)}
  <div class="line">
    <span class="lbl race">{t("championship.ruleset.raceN", { n: i + 1 })}</span>
    <span class="lbl">{t("championship.ruleset.pole")}</span>
    <NumberStepper
      value={b.pole}
      min={0}
      max={50}
      variant="compact"
      width={60}
      onchange={(n: number) => update((r) => (r.race_bonuses![i].pole = n))}
    />
    <span class="lbl">{t("championship.ruleset.fastestLap")}</span>
    <NumberStepper
      value={b.fastest_lap}
      min={0}
      max={50}
      variant="compact"
      width={60}
      onchange={(n: number) => update((r) => (r.race_bonuses![i].fastest_lap = n))}
    />
    <button class="link" type="button" title={t("common.remove")} onclick={() => update((r) => r.race_bonuses!.splice(i, 1))}
      >✕</button
    >
  </div>
{/each}
<button
  class="btn add"
  type="button"
  onclick={() => update((r) => (r.race_bonuses = [...(r.race_bonuses ?? []), { pole: 0, fastest_lap: 0 }]))}
>
  + {t("championship.ruleset.addRaceBonus")}
</button>
<div class="line">
  <span class="lbl">{t("championship.ruleset.fastestLapMinLaps")}</span>
  <NumberStepper
    value={ruleset.fastest_lap_min_laps_percent ?? 0}
    min={0}
    max={100}
    emptyValue={0}
    variant="compact"
    width={60}
    onchange={(n: number) => update((r) => (r.fastest_lap_min_laps_percent = n > 0 ? n : null))}
  />
</div>

<style>
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .race {
    min-width: 70px;
  }
  .add {
    align-self: flex-start;
  }
  .link {
    background: none;
    border: none;
    color: var(--muted);
    cursor: pointer;
  }
</style>
