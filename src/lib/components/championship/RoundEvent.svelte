<script lang="ts">
  // What a round is (CHAMP§14.3): its name, date, track, layout, special event
  // and points. A round with a result keeps its place and its track
  // (CHAMP§3.2): those fields then show without changing.
  import { t } from "$lib/i18n/index.svelte";
  import type { ModCard } from "$lib/library/library";
  import type { ChampionshipView, Round, TeammateQualifying } from "$lib/championship/championship";
  import { roundTag, setRoundDate, setRoundTrack } from "$lib/championship/edit";
  import { eventName, weekdayLabel } from "$lib/championship/labels";
  import { edit } from "$lib/championship/open.svelte";
  import { trackChoices } from "$lib/championship/trackChoice";
  import DateInput from "$lib/components/ui/DateInput.svelte";
  import SuggestInput from "$lib/components/ui/SuggestInput.svelte";
  import Frozen from "./Frozen.svelte";
  import RoundBlock from "./RoundBlock.svelte";

  let {
    view,
    round,
    tracks,
    trackLabel,
    realRuns,
    frozen,
  }: {
    view: ChampionshipView;
    round: Round;
    /** What the round's track can be swapped for (CHAMP§5.2). */
    tracks: ModCard[];
    /** The round's track as the list names it, or said missing. */
    trackLabel: string;
    /** Real weather runs: the date must be one of the archive's. */
    realRuns: boolean;
    /** Why its place and track no longer change; `null`: they do. */
    frozen: string | null;
  } = $props();

  const c = $derived(view.championship);
  const track = $derived(view.tracks[round.track_id]);

  const FACTORS = [0.5, 1, 1.3, 1.6, 2, 3];
  /** DISC§4.2: the usual factors, and the round's own when the AI connector set another. */
  const factorChoices = (own: number | null | undefined) =>
    own == null || FACTORS.includes(own) ? FACTORS : [...FACTORS, own].sort((x, y) => x - y);

  // The track field: the round's track, or what is being typed to find another.
  const trackOptions = $derived(trackChoices(tracks));
  let trackQuery = $state<string | null>(null);
  function typeTrack(text: string) {
    const picked = trackOptions.find((o) => o.label === text);
    if (!picked) {
      trackQuery = text;
      return;
    }
    trackQuery = null;
    if (picked.id === round.track_id) return;
    const layouts = tracks.find((m) => m.id_interne === picked.id)?.layouts ?? [];
    void change((r) => setRoundTrack(r, picked.id, layouts));
  }
  /** Leaving the field without picking puts the round's track back. */
  function leaveTrack(e: FocusEvent) {
    const into = e.relatedTarget;
    if (into instanceof Node && (e.currentTarget as HTMLElement).contains(into)) return;
    trackQuery = null;
  }

  /** Changes this round alone. */
  function change(f: (r: Round) => void) {
    const id = round.id;
    return edit((x) => {
      const r = x.rounds.find((y) => y.id === id);
      if (r) f(r);
    });
  }

  /** Every round has a date (CHAMP§5.6); one written as free text before is
   * kept and shown beside it, never cleared behind the driver's back. */
  const isoDate = $derived(round.date ?? "");
  const rawDate = $derived(round.date_note ?? null);
  /** What the last change of date did: the round moved, or the day was taken
   * (CHAMP§5.7). Said once, under the field. */
  let dateNotice = $state<string | null>(null);
  function changeDate(d: string | null) {
    const roundId = round.id;
    // A date is never emptied: every round has one.
    if (!d || d === isoDate) return;
    if (c.rounds.some((r) => r.id !== roundId && r.date === d)) {
      dateNotice = t("championship.round.dateTaken");
      return;
    }
    let moved: { from: number; to: number } | null = null;
    void edit((x) => {
      const outcome = setRoundDate(x, roundId, d);
      if (!outcome.taken && outcome.from !== outcome.to) moved = { from: outcome.from, to: outcome.to };
    });
    const m = moved as { from: number; to: number } | null;
    dateNotice = m ? t("championship.round.dateMoved", { from: roundTag(m.from), to: roundTag(m.to) }) : null;
  }
  const yesterday = new Date(Date.now() - 86_400_000).toISOString().slice(0, 10);

  const layoutName = $derived(
    track && track.layouts.filter((l) => l.id).length > 1 ? track.layouts.find((l) => l.id === round.track_layout)?.name : null,
  );
  const rows = $derived.by(() => {
    const event = view.ruleset.events.find((e) => e.id === round.event);
    const out: [string, string][] = [
      [t("championship.calendar.track"), [track?.name ?? trackLabel, layoutName].filter(Boolean).join(" · ")],
      [t("championship.round.date"), weekdayLabel(round, 0, true) ?? rawDate ?? "—"],
      [
        t("championship.round.pointsFactor"),
        round.points_factor == null
          ? t("championship.round.pointsUsual")
          : t("championship.round.pointsTimes", { n: round.points_factor }),
      ],
    ];
    if (event) out.push([t("championship.event.title"), eventName(event)]);
    return out;
  });
</script>

<RoundBlock title={t("championship.round.event")} {rows}>
  <div class="blk-b row">
    <label class="cell">
      <span class="lbl">{t("championship.round.name")}</span>
      <input
        class="input"
        value={round.name ?? ""}
        placeholder={track?.name ?? round.track_id}
        onchange={(e) => void change((r) => (r.name = e.currentTarget.value.trim() || null))}
      />
    </label>
    <label class="cell">
      <span class="lbl">{t("championship.round.date")}</span>
      <Frozen reason={frozen}>
        <DateInput
          value={isoDate}
          min={realRuns ? "1940-01-01" : undefined}
          max={realRuns ? yesterday : undefined}
          disabled={!!frozen}
          onchange={changeDate}
        />
      </Frozen>
      {#if dateNotice}<span class="raw">{dateNotice}</span>{/if}
      {#if rawDate}<span class="raw">{t("championship.round.importedDate", { date: rawDate })}</span>{/if}
    </label>
    <div class="cell" onfocusout={leaveTrack}>
      <span class="lbl">{t("championship.calendar.track")}</span>
      <!-- A round with a result keeps the track its results were set on. -->
      <Frozen reason={frozen}>
        <SuggestInput
          bind:value={() => trackQuery ?? trackLabel, typeTrack}
          suggestions={trackOptions.map((o) => o.label)}
          ariaLabel={t("championship.calendar.track")}
          disabled={!!frozen}
        />
      </Frozen>
    </div>
    {#if track && track.layouts.filter((l) => l.id).length > 1}
      <label class="cell">
        <span class="lbl">{t("championship.calendar.layout")}</span>
        <Frozen reason={frozen}>
          <select
            class="input"
            value={round.track_layout ?? ""}
            disabled={!!frozen}
            onchange={(e) => void change((r) => (r.track_layout = e.currentTarget.value || null))}
          >
            {#each track.layouts as l (l.id)}<option value={l.id}>{l.name || l.id}</option>{/each}
          </select>
        </Frozen>
      </label>
    {/if}
    {#if view.ruleset.events.length}
      <label class="cell">
        <span class="lbl">{t("championship.event.title")}</span>
        <select
          class="input"
          value={round.event ?? ""}
          onchange={(e) => void change((r) => (r.event = e.currentTarget.value || null))}
        >
          <option value="">{t("championship.event.usual")}</option>
          {#each view.ruleset.events as ev (ev.id)}<option value={ev.id}>{eventName(ev)}</option>{/each}
        </select>
      </label>
    {/if}
    <!-- DISC§14.2, DISC§4.2: a round may count its points several times, or half. -->
    <label class="cell">
      <span class="lbl">{t("championship.round.pointsFactor")}</span>
      <select
        class="input"
        value={String(round.points_factor ?? "")}
        onchange={(e) => void change((r) => (r.points_factor = e.currentTarget.value ? Number(e.currentTarget.value) : null))}
      >
        <option value="">{t("championship.round.pointsUsual")}</option>
        {#each factorChoices(round.points_factor) as n (n)}<option value={String(n)}>{t("championship.round.pointsTimes", { n })}</option>{/each}
      </select>
    </label>
    {#if view.ruleset.qualifying_by_driver}
      <label class="cell">
        <span class="lbl">{t("championship.crew.teammateQualifying")}</span>
        <select
          class="input"
          value={round.teammate_qualifying ?? ""}
          onchange={(e) =>
            void change((r) => (r.teammate_qualifying = (e.currentTarget.value || null) as TeammateQualifying | null))}
        >
          <option value="">{t("championship.crew.seasons")}</option>
          <option value="simulated">{t("championship.crew.simulated")}</option>
          <option value="driven">{t("championship.crew.driven")}</option>
        </select>
      </label>
    {/if}
  </div>
</RoundBlock>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 14px 18px;
  }
  .cell {
    display: flex;
    flex-direction: column;
    min-width: 160px;
  }
  .raw {
    margin-top: 4px;
    font-size: 11px;
    color: var(--muted);
  }
</style>
