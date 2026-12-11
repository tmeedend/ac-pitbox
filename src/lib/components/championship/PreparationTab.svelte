<script lang="ts">
  // The Preparation tab of a draft (CHAMP§14.2): the checks before the start,
  // each with what it found and its gesture, then « Start the season » — the
  // screen's one filled button —, which says what it fixes (CHAMP§3.2) and
  // what stays free, then opens round 1. A blocker of that round disables it
  // and says why.
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { nav } from "$lib/shell/nav.svelte";
  import { setChampionshipState, type ChampionshipIssue, type ChampionshipView } from "$lib/championship/championship";
  import { RULESETS_SCREEN, reload } from "$lib/championship/open.svelte";
  import { refreshChampionships } from "$lib/championship/state.svelte";
  import { checks, startBlocker, toLook, type Check, type CheckId } from "$lib/championship/preparation";
  import { missingContent } from "$lib/championship/missing";
  import { SESSION_KEYS, TEMPLATE_KEYS, issueKey, rulesetName } from "$lib/championship/labels";
  import { roundTag, templateOf } from "$lib/championship/edit";
  import { weekendTemplates } from "$lib/championship/templates.svelte";
  import Frozen from "./Frozen.svelte";

  type Tab = "calendar" | "entries" | "settings";
  let { view, ontab }: { view: ChampionshipView; ontab: (tab: Tab) => void } = $props();
  const c = $derived(view.championship);

  const TITLES: Record<Exclude<CheckId, "issue">, string> = {
    ruleset: "championship.prep.rulesetTitle",
    weekend: "championship.prep.weekendTitle",
    field: "championship.prep.fieldTitle",
    calendar: "championship.prep.calendarTitle",
    content: "championship.prep.contentTitle",
  };

  const list = $derived(checks(view.issues));
  const pending = $derived(toLook(list));
  const first = $derived(c.rounds[0] ?? null);
  const blocker = $derived(startBlocker(view.issues, first?.id ?? null));
  let error = $state<string | null>(null);
  let starting = $state(false);

  const template = $derived(templateOf(c.settings.format, weekendTemplates()));
  const weekend = $derived(
    template ? t(TEMPLATE_KEYS[template]) : c.settings.format.map((s) => t(SESSION_KEYS[s.kind])).join(", "),
  );
  const day = (iso: string | null) =>
    iso ? new Date(`${iso}T12:00:00`).toLocaleDateString(i18n.locale, { day: "numeric", month: "long", year: "numeric" }) : "—";
  const missingCount = $derived.by(() => {
    const m = missingContent(view.issues);
    return m.tracks.length + m.layouts.length + m.cars.length + m.skins.length;
  });

  function summary(check: Check): string {
    switch (check.id) {
      case "ruleset":
        return view.drift.length
          ? `${rulesetName(view.ruleset)} · ${t("championship.advice.changedCount", { count: view.drift.length })}`
          : `${rulesetName(view.ruleset)} · ${t("championship.prep.adviceApplied")}`;
      case "weekend":
        return weekend;
      case "field":
        return t("championship.prep.field", { count: c.entries.length });
      case "calendar":
        return c.rounds.length
          ? t("championship.prep.calendar", { count: c.rounds.length, from: day(first!.date), to: day(c.rounds.at(-1)!.date) })
          : "";
      case "content":
        return missingCount ? t("championship.prep.missing", { count: missingCount }) : t("championship.prep.nothingMissing");
      case "issue":
        return "";
    }
  }

  function issueText(i: ChampionshipIssue): string {
    const text = t(issueKey(i), { subject: i.subject ?? "" });
    const at = i.round_id ? c.rounds.findIndex((r) => r.id === i.round_id) : -1;
    return at >= 0 ? `${roundTag(at)} · ${text}` : text;
  }

  /** The draft turns active and round 1 opens (CHAMP§3.2). */
  async function start() {
    if (!first || blocker) return;
    starting = true;
    try {
      error = null;
      await setChampionshipState(c.id, "active");
      await reload();
      void refreshChampionships();
      nav.openPack = first.id;
    } catch (e) {
      error = errorText(e);
    } finally {
      starting = false;
    }
  }

  const firstName = $derived(first ? (first.name ?? view.tracks[first.track_id]?.name ?? first.track_id) : "");
</script>

<div class="prep">
  <section class="blk checks">
    <div class="blk-h">
      <span class="blk-t">{t("championship.prep.title")}</span>
    </div>
    <div class="blk-b">
      <p class="state">
        {#if pending === 0}{t("championship.prep.ready")}{:else if pending === 1}{t("championship.prep.almostOne")}{:else}{t(
            "championship.prep.almost",
            { count: pending },
          )}{/if}
      </p>
      <ul>
        {#each list as check, n (n)}
          {@const ok = check.issues.length === 0}
          <li>
            <span class="mark" class:ok aria-hidden="true">{ok ? "✓" : "!"}</span>
            <div class="what">
              {#if check.id !== "issue"}<b>{t(TITLES[check.id])}</b>{/if}
              {#if summary(check)}<span class="found">{summary(check)}</span>{/if}
              {#each check.issues as i, k (k)}<span class="found" class:alone={check.id === "issue"}>{issueText(i)}</span>{/each}
            </div>
            {#if check.id === "ruleset"}
              <button class="btn" type="button" onclick={() => (nav.openPack = RULESETS_SCREEN)}>{t("championship.prep.change")}</button>
            {:else if check.id === "weekend"}
              <button class="btn" type="button" onclick={() => ontab("settings")}>{t("championship.prep.change")}</button>
            {:else if check.id === "field"}
              <button class="btn" type="button" onclick={() => ontab("entries")}>{t("championship.prep.seeField")}</button>
            {:else if check.id === "calendar"}
              <button class="btn" type="button" onclick={() => ontab("calendar")}>{t("championship.prep.seeCalendar")}</button>
            {:else if check.id === "issue" && check.issues[0].round_id}
              {@const id = check.issues[0].round_id}
              <button class="btn" type="button" onclick={() => (nav.openPack = id)}>{t("championship.prep.openRound")}</button>
            {/if}
          </li>
        {/each}
      </ul>
    </div>
  </section>

  <aside class="blk start">
    <div class="blk-h"><span class="blk-t">{t("championship.season.activate")}</span></div>
    <div class="blk-b body">
      <p class="fixes">{t("championship.prep.fixes")}</p>
      <p class="free">{t("championship.prep.free")}</p>
      {#if error}<p class="errbox">{error}</p>{/if}
      <Frozen reason={blocker ? t(blocker) : null}>
        <button class="btn btn-primary go" type="button" disabled={!!blocker || starting} onclick={() => void start()}>
          {first ? t("championship.prep.start", { round: firstName }) : t("championship.season.activate")}
        </button>
      </Frozen>
      {#if blocker}<p class="why">{t(blocker)}</p>{/if}
    </div>
  </aside>
</div>

<style>
  /* The checks beside the start while the room allows them, one below the
     other when it does not (the width really available decides, CLAUDE.md). */
  .prep {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 340px;
    gap: 14px;
    align-items: start;
  }
  @container (max-width: 760px) {
    .prep {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  .blk {
    margin-bottom: 0;
  }
  .state {
    margin: 0 0 6px;
    font-size: 15px;
    font-weight: 600;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: grid;
    grid-template-columns: 18px minmax(0, 1fr) auto;
    gap: 12px;
    align-items: center;
    padding: 11px 0;
    border-bottom: 1px solid var(--line);
  }
  li:last-child {
    border-bottom: none;
  }
  .mark {
    color: var(--yellow);
    font-size: 15px;
    text-align: center;
  }
  .mark.ok {
    color: var(--green);
  }
  .what {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  b {
    font-weight: 500;
  }
  .found {
    font-size: 12px;
    color: var(--muted);
  }
  .found.alone {
    color: var(--txt2);
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .fixes {
    margin: 0;
    font-size: 12.5px;
    color: var(--txt2);
    line-height: 1.5;
  }
  .free,
  .why {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
    line-height: 1.5;
  }
  .go {
    width: 100%;
    justify-content: center;
    padding: 10px;
  }
</style>
