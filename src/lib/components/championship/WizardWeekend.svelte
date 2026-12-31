<script lang="ts">
  // The wizard's weekend step (CHAMP§14.1bis): each session against its real
  // length, the share driven, and what follows it.
  import { i18n, t } from "$lib/i18n/index.svelte";
  import type { Ruleset, Session } from "$lib/championship/championship";
  import { counted, durationText, SESSION_KEYS } from "$lib/championship/labels";
  import {
    sessionMinutes,
    timeMultiplier,
    type PlannedSession,
    type PracticeChoice,
    type QualifyingChoice,
    type Share,
  } from "$lib/championship/wizard";
  import Seg from "$lib/components/ui/Seg.svelte";
  import Slider from "$lib/components/ui/Slider.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";

  let {
    ruleset,
    format,
    planned,
    atReal,
    shareItems,
    shareValue,
    perRound,
    rounds,
    sprintRounds,
    onshare,
    share,
    custom = $bindable(),
    practice = $bindable(),
    qualifying = $bindable(),
    timeFollows = $bindable(),
    wearFollows = $bindable(),
  }: {
    ruleset: Ruleset | null;
    /** The season's weekend, the sessions left out included. */
    format: Session[];
    /** The weekend as it will be driven, and the same at its real length. */
    planned: PlannedSession[];
    atReal: PlannedSession[];
    shareItems: { value: string; label: string }[];
    shareValue: number;
    /** Minutes driven in a round, on average. */
    perRound: number;
    rounds: number;
    sprintRounds: number;
    onshare: (share: Share) => void;
    share: Share;
    custom: number;
    practice: PracticeChoice;
    qualifying: QualifyingChoice;
    timeFollows: boolean;
    wearFollows: boolean;
  } = $props();

  const longest = $derived(Math.max(1, ...atReal.map(sessionMinutes)));
  const hasPractice = $derived(format.some((x) => x.kind === "practice"));
  const hasQualifying = $derived(format.some((x) => x.kind === "qualifying" || x.kind === "qualifying_by_exit"));
</script>

{#if !ruleset?.real?.weekend.length}<p class="quiet">{t("championship.wizard.noRealWeekend")}</p>{/if}
<div class="sessions">
  {#each planned as p, i (i)}
    {@const whole = atReal[i] ?? p}
    <div class="srow">
      <span class="sk">{p.stage ? `Q${p.stage}` : t(SESSION_KEYS[p.kind])}</span>
      <span class="track">
        <i class="whole" style:width="{(sessionMinutes(whole) / longest) * 100}%"></i>
        <i class="part" style:width="{(sessionMinutes(p) / longest) * 100}%"></i>
      </span>
      <span class="sv mono">
        {#if p.kind === "one_lap_qualifying"}{t("championship.wizard.oneLap")}
        {:else if p.km !== null}≈ {durationText(sessionMinutes(p))} · {t("championship.wizard.km", { n: p.km.toLocaleString(i18n.locale) })}
        {:else if p.laps !== null}{t("championship.wizard.laps", { n: p.laps })}
        {:else}{durationText(p.minutes ?? 0)}{/if}
      </span>
    </div>
  {/each}
</div>
{#if ruleset?.real?.weekend.length && ruleset?.sources.length}
  <details>
    <summary class="source">{t("disciplines.sheet.sources")}</summary>
    <p class="source">{t("championship.wizard.source", { source: ruleset.sources.map((s) => s.replace(/^https?:\/\/(www\.)?/, "").split("/")[0]).filter((v, i, a) => a.indexOf(v) === i).join(", ") })}</p>
  </details>
{/if}
<div class="lbl">{t("championship.wizard.shareTitle")}</div>
<Seg items={shareItems} value={share} onselect={(v) => onshare(v as Share)} />
{#if hasPractice}
  <div class="lbl">{t("championship.wizard.practice.title")}</div>
  <Seg
    items={(["real", "short", "none"] as const).map((k) => ({ value: k, label: t(`championship.wizard.practice.${k}`) }))}
    value={practice}
    onselect={(v) => (practice = v as PracticeChoice)}
  />
{/if}
{#if hasQualifying}
  <div class="lbl">{t("championship.wizard.qualifying.title")}</div>
  <Seg
    items={(["real", "short"] as const).map((k) => ({ value: k, label: t(`championship.wizard.qualifying.${k}`) }))}
    value={qualifying}
    onselect={(v) => (qualifying = v as QualifyingChoice)}
  />
{/if}
<p class="quiet">
  {t("championship.wizard.perSeason", {
    time: durationText(perRound),
    season: durationText(perRound * rounds),
  })}
</p>
{#if sprintRounds}<p class="quiet">{counted("sprintWeekends", sprintRounds)}</p>{/if}
{#if share === "custom"}
  <Slider label={t("championship.wizard.share.custom")} value={custom} min={10} max={100} step={5} display="{custom} %" oninput={(v) => (custom = v)} />
{/if}
<div class="follows">
  <span class="lbl">{t("championship.wizard.timeFollows", { n: timeMultiplier(shareValue) })}</span>
  <Switch on={timeFollows} label={t("championship.wizard.timeFollows", { n: timeMultiplier(shareValue) })} onclick={() => (timeFollows = !timeFollows)} />
  <span class="lbl">{t("championship.wizard.wearFollows")}</span>
  <Switch on={timeFollows && wearFollows} disabled={!timeFollows} label={t("championship.wizard.wearFollows")} onclick={() => (wearFollows = !wearFollows)} />
</div>

<style>
  .quiet,
  .source {
    color: var(--muted);
    margin: 0;
  }
  summary.source {
    cursor: pointer;
  }
  .source {
    color: var(--muted);
    margin: 0;
  }
  .sessions {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .srow {
    display: grid;
    grid-template-columns: 170px minmax(0, 1fr) 170px;
    align-items: center;
    gap: 10px;
  }
  .track {
    position: relative;
    height: 12px;
  }
  .track i {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    border-radius: 3px;
  }
  .whole {
    border: 1px dashed var(--faint);
  }
  .part {
    background: var(--rosso);
    transition: width 0.2s;
  }
  .sv {
    color: var(--txt2);
    text-align: right;
  }
  .follows {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px 12px;
    align-items: center;
  }
</style>
