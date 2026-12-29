<script lang="ts">
  // The Preparation tab of a draft (CHAMP§14.2): the checks before the start,
  // each with what it found and its gesture, then « Start the season » — the
  // screen's one filled button —, which opens round 1. A blocker of that
  // round disables it and says why.
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { nav } from "$lib/shell/nav.svelte";
  import { setChampionshipState, type ChampionshipIssue, type ChampionshipView } from "$lib/championship/championship";
  import { RULESETS_SCREEN, reload } from "$lib/championship/open.svelte";
  import { refreshChampionships } from "$lib/championship/state.svelte";
  import { checks, linesByText, startBlocker, toLook, type Check, type CheckId } from "$lib/championship/preparation";
  import { readingFailed, realReadings } from "$lib/championship/realWeather";
  import { realReader, retryRealWeathers } from "$lib/championship/realWeatherReader.svelte";
  import { missingContent } from "$lib/championship/missing";
  import { SESSION_KEYS, TEMPLATE_KEYS, issueKey, rulesetName } from "$lib/championship/labels";
  import { roundTag, templateNamed } from "$lib/championship/edit";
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
    real_weather: "championship.prep.realWeatherTitle",
  };

  const list = $derived(checks(view.issues));
  const pending = $derived(toLook(list));
  const first = $derived(c.rounds[0] ?? null);
  const firstReading = $derived(
    first !== null &&
      !readingFailed(c.settings.conditions.weather, first, view.rounds.find((r) => r.round_id === first.id), realReader.failed),
  );
  const blocker = $derived(startBlocker(view.issues, first?.id ?? null, firstReading));
  let error = $state<string | null>(null);
  let starting = $state(false);

  const template = $derived(templateNamed(c.settings.format, weekendTemplates(), view.ruleset.recommended?.format));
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
      case "real_weather":
        return realReader.running
          ? t("championship.prep.realWeatherReading", { read: real.length - toRead.length, total: real.length })
          : t("championship.prep.realWeatherLeft", { count: toRead.length });
      case "issue":
        return "";
    }
  }

  const real = $derived(realReadings(c, view.rounds));
  const toRead = $derived(real.filter((r) => r.key !== null));

  function tagOf(id: string | null): string | null {
    const at = c.rounds.findIndex((r) => r.id === id);
    return at >= 0 ? roundTag(at) : null;
  }
  /** What a check found: its anomalies, or why a real weather was not read. */
  function found(check: Check): string[] {
    if (check.id === "real_weather")
      return linesByText(
        toRead.flatMap((r) => {
          const failure = realReader.failed[r.key!];
          return failure ? [{ round: tagOf(r.round_id), text: failure.error }] : [];
        }),
      );
    return linesByText(check.issues.map((i) => ({ round: tagOf(i.round_id), text: t(issueKey(i), { subject: i.subject ?? "" }) })));
  }
  const roundsOf = (issues: ChampionshipIssue[]) => [...new Set(issues.flatMap((i) => i.round_id ?? []))];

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
              {#each found(check) as line (line)}<span class="found" class:alone={check.id === "issue"}>{line}</span>{/each}
            </div>
            {#if check.id === "ruleset"}
              <button class="btn" type="button" onclick={() => (nav.openPack = RULESETS_SCREEN)}>{t("championship.prep.change")}</button>
            {:else if check.id === "weekend"}
              <button class="btn" type="button" onclick={() => ontab("settings")}>{t("championship.prep.change")}</button>
            {:else if check.id === "field"}
              <button class="btn" type="button" onclick={() => ontab("entries")}>{t("championship.prep.seeField")}</button>
            {:else if check.id === "calendar"}
              <button class="btn" type="button" onclick={() => ontab("calendar")}>{t("championship.prep.seeCalendar")}</button>
            {:else if check.id === "real_weather"}
              <button class="btn" type="button" disabled={realReader.running} onclick={() => retryRealWeathers()}>{t("championship.prep.readAll")}</button>
            {:else if check.id === "issue"}
              {@const ids = roundsOf(check.issues)}
              {#if ids.length === 1}
                <button class="btn" type="button" onclick={() => (nav.openPack = ids[0])}>{t("championship.prep.openRound")}</button>
              {:else if ids.length > 1}
                <button class="btn" type="button" onclick={() => ontab("calendar")}>{t("championship.prep.seeCalendar")}</button>
              {/if}
            {/if}
          </li>
        {/each}
      </ul>
    </div>
  </section>

  <aside class="blk start">
    <div class="blk-h"><span class="blk-t">{t("championship.season.activate")}</span></div>
    <div class="blk-b body">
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
