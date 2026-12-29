<script lang="ts">
  // The format a round's weekend runs (CHAMP§3.2, CHAMP§6.1), at the top of
  // « Régler le week-end… »: the season's or one of its own. On a round with a
  // result, it first says what goes — the round's results and penalties, the
  // standings worked out again —, and the change saves through the one path
  // that clears them.
  import { t } from "$lib/i18n/index.svelte";
  import {
    reformatRound,
    roundWeekends,
    templateSessions,
    type Championship,
    type Round,
    type Session,
    type Template,
  } from "$lib/championship/championship";
  import { resetRoundFormat, setRoundFormat, templateOf } from "$lib/championship/edit";
  import { errorText } from "$lib/errors";
  import { edit, opened } from "$lib/championship/open.svelte";
  import { realHours } from "$lib/championship/wizard";
  import { TEMPLATE_KEYS, TEMPLATES } from "$lib/championship/labels";
  import { weekendTemplates } from "$lib/championship/templates.svelte";

  let {
    championship,
    round,
    started,
  }: {
    championship: Championship;
    round: Round;
    /** The round has a result: changing its format clears it. */
    started: boolean;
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
    picked = null;
  }

  async function confirmChoice() {
    if (!choice) return;
    const sessions: Session[] = await templateSessions(choice, true);
    await apply((r) => setRoundFormat(r, sessions));
  }

  /** Back to the season's weekend, at the hours the real round ran. */
  async function backToSeason() {
    try {
      const weekends = await roundWeekends(championship.ruleset_id);
      await apply((r, c) => resetRoundFormat(c, r, realHours(c.settings.format, weekends, r.date)));
    } catch (e) {
      // Not read: the round stays as it is, rather than losing its hours.
      opened.error = errorText(e);
    }
  }
</script>

<div class="row">
  <label class="cell">
    <span class="lbl">{t("championship.roundFormat.format")}</span>
    <select class="input" value={choice} onchange={(e) => (picked = e.currentTarget.value as Template)}>
      <option value="" disabled>{t("championship.season.applyTemplate")}</option>
      {#each TEMPLATES as tpl (tpl)}<option value={tpl}>{t(TEMPLATE_KEYS[tpl])}</option>{/each}
    </select>
  </label>
  {#if choice && choice !== current}
    <button class="btn" type="button" disabled={busy} onclick={() => void confirmChoice()}>
      {t(started ? "championship.roundFormat.clearAndApply" : "championship.roundFormat.apply")}
    </button>
  {/if}
  {#if round.format_overridden}
    <button class="link" type="button" disabled={busy} onclick={() => void backToSeason()}>
      {t("championship.format.backToSeason")}
    </button>
  {/if}
</div>
{#if started}<p class="warnbox">{t("championship.roundFormat.clears")}</p>{/if}

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 10px;
  }
  .cell {
    display: flex;
    flex-direction: column;
  }
  .link {
    padding-bottom: 8px;
    background: none;
    border: none;
    font-size: 12px;
    color: var(--muted);
    text-decoration: underline;
    cursor: pointer;
  }
  .warnbox {
    margin: 0;
  }
</style>
