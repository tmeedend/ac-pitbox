<script lang="ts">
  // The conditions a round's sessions run under (CHAMP§5.3, CHAMP§14.3): of the
  // day picked, or of the whole weekend. The weather has its own block.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, Round } from "$lib/championship/championship";
  import type { RoundScope } from "$lib/championship/roundScope.svelte";
  import ConditionsEditor from "./ConditionsEditor.svelte";

  let { view, round, scope }: { view: ChampionshipView; round: Round; scope: RoundScope } = $props();
</script>

<section class="blk">
  <div class="blk-h">
    <span class="blk-t">{t("championship.round.conditions")}</span>
    <span class="blk-n">{scope.label}</span>
  </div>
  <fieldset class="blk-b" disabled={scope.fixed}>
    <ConditionsEditor season={view.championship.settings.conditions} {round} day={scope.dayEdited} onchange={scope.set} />
  </fieldset>
  {#if scope.started && !scope.fixed}<p class="foot">{t("championship.round.toComeOnly")}</p>{/if}
</section>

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
