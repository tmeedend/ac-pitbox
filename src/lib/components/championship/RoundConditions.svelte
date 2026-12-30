<script lang="ts">
  // The conditions a round's sessions run under (CHAMP§5.3, CHAMP§14.3): of the
  // day picked, or of the whole weekend. The weather has its own block.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, Round } from "$lib/championship/championship";
  import type { RoundScope } from "$lib/championship/roundScope.svelte";
  import { readCondition, wearAt, type ConditionKey } from "$lib/championship/edit";
  import ConditionsEditor from "./ConditionsEditor.svelte";
  import RoundBlock from "./RoundBlock.svelte";

  let { view, round, scope }: { view: ChampionshipView; round: Round; scope: RoundScope } = $props();

  const season = $derived(view.championship.settings.conditions);
  const read = (key: ConditionKey) => readCondition(season, round, scope.dayEdited, key).value;
  const rows = $derived.by((): [string, string][] => {
    const wear = wearAt(season, round, scope.dayEdited);
    // Unset, a value is the player's own, which this screen does not know.
    const rates = [wear.tyre_wear, wear.fuel_rate].map((n) => (n === null ? t("championship.cond.fromSession") : `${n}%`));
    const blankets = read("tyre_blankets") as boolean | null;
    return [
      [t("championship.cond.timeMultiplier"), `×${(read("time_multiplier") as number | null) ?? 1}`],
      [t("championship.round.wearAndFuel"), [...new Set(rates)].join(" · ")],
      [
        t("launch.tyreBlankets"),
        t(blankets === null ? "championship.cond.fromSession" : blankets ? "championship.cond.on" : "championship.cond.off"),
      ],
    ];
  });
</script>

<RoundBlock title={t("championship.round.conditions")} note={scope.label} {rows} readOnly={scope.fixed}>
  <fieldset class="blk-b" disabled={scope.fixed}>
    <ConditionsEditor season={view.championship.settings.conditions} {round} day={scope.dayEdited} onchange={scope.set} />
  </fieldset>
  {#if scope.started && !scope.fixed}<p class="foot">{t("championship.round.toComeOnly")}</p>{/if}
</RoundBlock>

<style>
  fieldset.blk-b {
    margin: 0;
    min-width: 0;
    border: none;
  }
  fieldset:disabled {
    opacity: 0.6;
  }
  .foot {
    margin: 0;
    padding: 0 14px 10px;
    font-size: 11px;
    color: var(--muted);
  }
</style>
