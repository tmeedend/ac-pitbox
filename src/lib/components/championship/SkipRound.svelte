<script lang="ts">
  // « Skip this round… » (CHAMP§14.4bis), on the round and on the season's
  // home: every race it still has is drawn without the player. A round the
  // game can't launch is skipped too; one whose entries are at fault is not,
  // nor while the game runs.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { gameSession } from "$lib/launch/gameSession.svelte";
  import { skipRound, type ChampionshipView, type Round } from "$lib/championship/championship";
  import { sessionLabel } from "$lib/championship/labels";
  import { canSkip, skipConfirm } from "$lib/championship/roundRun";
  import { reload } from "$lib/championship/open.svelte";
  import { refreshChampionships } from "$lib/championship/state.svelte";
  import Frozen from "./Frozen.svelte";

  let { view, round, disabled = false }: { view: ChampionshipView; round: Round; disabled?: boolean } = $props();

  const races = $derived(view.rounds.find((r) => r.round_id === round.id)?.left_races ?? []);
  let busy = $state(false);
  /** Why it is off, said on hover like every fixed button (CHAMP§3.2). */
  const reason = $derived(
    gameSession.phase !== "idle"
      ? t("championship.skip.blockedGame")
      : canSkip(view.issues)
        ? null
        : t("championship.skip.blockedEntries"),
  );
  let error = $state<string | null>(null);

  async function skip() {
    const names = (ranks: number[]) => ranks.map((r) => sessionLabel(view, round, r, round.sessions[r].kind)).join(", ");
    const { key, left } = skipConfirm(view.results, round.id, races);
    const ok = await confirm(t(key, { sessions: names(races), left: names(left) }), {
      title: t("championship.skip.title"),
      kind: "warning",
    });
    if (!ok) return;
    busy = true;
    error = null;
    try {
      await skipRound(view.championship.id, round.id);
      await reload();
      void refreshChampionships();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

{#if view.championship.state === "active" && races.length > 0}
  <Frozen {reason}>
    <button class="btn btn-ghost" type="button" disabled={disabled || busy || !!reason} onclick={() => void skip()}
      >{t("championship.skip.action")}</button
    >
  </Frozen>
  {#if error}<span class="errbox">{error}</span>{/if}
{/if}
