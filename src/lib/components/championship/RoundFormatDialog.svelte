<script lang="ts">
  // « Format de la manche… » (CHAMP§3.2, CHAMP§6.1): the weekend a round runs,
  // the season's or one of its own. On a round with a result, the box first
  // says what goes — the round's results and penalties, the standings worked
  // out again —, and the change saves through the one path that clears them.
  import { t } from "$lib/i18n/index.svelte";
  import {
    reformatRound,
    templateSessions,
    type Championship,
    type Round,
    type Session,
    type Template,
  } from "$lib/championship/championship";
  import { resetRoundFormat, setRoundFormat, templateOf } from "$lib/championship/edit";
  import { edit } from "$lib/championship/open.svelte";
  import { TEMPLATE_KEYS, TEMPLATES } from "$lib/championship/labels";
  import { weekendTemplates } from "$lib/championship/templates.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";

  let {
    championship,
    round,
    started,
    onclose,
  }: {
    championship: Championship;
    round: Round;
    /** The round has a result: changing its format clears it. */
    started: boolean;
    onclose: () => void;
  } = $props();

  const current = $derived(templateOf(round.sessions, weekendTemplates()));
  let picked = $state<Template | "" | null>(null);
  const choice = $derived(picked ?? current ?? "");
  let busy = $state(false);

  /** Saves the round on `change`; a started round through the clearing save. */
  async function apply(change: (r: Round, c: Championship) => void) {
    busy = true;
    await edit(
      (x) => {
        const r = x.rounds.find((y) => y.id === round.id);
        if (r) change(r, x);
      },
      started ? (x) => reformatRound(x, round.id) : undefined,
    );
    busy = false;
    onclose();
  }

  async function confirmChoice() {
    if (!choice) return;
    const sessions: Session[] = await templateSessions(choice, championship.settings.spread);
    await apply((r) => setRoundFormat(r, sessions));
  }
</script>

<Modal title={t("championship.roundFormat.title")} {onclose}>
  <label class="cell">
    <span class="lbl">{t("championship.format.title")}</span>
    <select class="input" value={choice} onchange={(e) => (picked = e.currentTarget.value as Template)}>
      <option value="" disabled>{t("championship.season.applyTemplate")}</option>
      {#each TEMPLATES as tpl (tpl)}<option value={tpl}>{t(TEMPLATE_KEYS[tpl])}</option>{/each}
    </select>
  </label>
  {#if round.format_overridden}
    <button class="link" type="button" disabled={busy} onclick={() => void apply((r, c) => resetRoundFormat(c, r))}>
      {t("championship.format.backToSeason")}
    </button>
  {/if}
  {#if started}<p class="warnbox">{t("championship.roundFormat.clears")}</p>{/if}
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.cancel")}</button>
    <button
      class="btn btn-primary"
      type="button"
      disabled={busy || !choice || choice === current}
      onclick={() => void confirmChoice()}
    >
      {t(started ? "championship.roundFormat.clearAndApply" : "championship.roundFormat.apply")}
    </button>
  {/snippet}
</Modal>

<style>
  .cell {
    display: flex;
    flex-direction: column;
  }
  .link {
    margin-top: 8px;
    background: none;
    border: none;
    padding: 0;
    font-size: 12px;
    color: var(--muted);
    text-decoration: underline;
    cursor: pointer;
  }
  .warnbox {
    margin: 12px 0 0;
  }
</style>
