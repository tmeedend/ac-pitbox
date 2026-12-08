<script lang="ts">
  // The races of a round not run to the end (CHAMP§14.4ter): the player
  // chooses to run them again or to forfeit and have them simulated — never
  // one without the other being offered.
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { simulateRace } from "$lib/championship/championship";

  interface LeftRace {
    rank: number;
    label: string;
    /** Some laps were run before the game was left. */
    interrupted: boolean;
  }

  let {
    championshipId,
    roundId,
    races,
    disabled = false,
    onrerun,
    ondone,
  }: {
    championshipId: string;
    roundId: string;
    races: LeftRace[];
    disabled?: boolean;
    onrerun: (rank: number) => void;
    ondone: () => void;
  } = $props();

  let busy = $state(false);
  let error = $state<string | null>(null);

  async function simulate(rank: number) {
    busy = true;
    error = null;
    try {
      await simulateRace(championshipId, roundId, rank);
      ondone();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

{#each races as r (r.rank)}
  <section class="blk">
    <div class="blk-h">
      <span class="blk-t">{r.label}</span>
      <span class="blk-n">{t(r.interrupted ? "championship.left.interrupted" : "championship.left.missing")}</span>
    </div>
    <div class="blk-b row">
      <button class="btn" type="button" disabled={disabled || busy} onclick={() => onrerun(r.rank)}>
        {t(r.interrupted ? "championship.round.runAgain" : "championship.left.run")}
      </button>
      <button class="btn" type="button" disabled={disabled || busy} onclick={() => void simulate(r.rank)}>
        {t("championship.left.simulate")}
      </button>
    </div>
  </section>
{/each}
{#if error}<p class="errbox">{error}</p>{/if}

<style>
  .row {
    display: flex;
    gap: 8px;
  }
</style>
