<script lang="ts">
  // The two-tier band of METEO§2.2: the plan's slots on top, the launch's
  // sessions below, on one minutes axis. It is the only way to see where the
  // weather turns relative to where qualifying ends and the race begins — no
  // controller knows sessions, so the switch is placed by time.
  //
  // A generated plan has no slots to show before the launch (METEO§5.6): the
  // top tier then carries its intent instead.
  import { t } from "$lib/i18n/index.svelte";
  import { conditionLabelKey, conditionTone } from "$lib/weather/plans";
  import type { SessionSpan, WeatherSlot } from "$lib/weather/weather";

  let {
    slots,
    intentLabel = null,
    timeline,
  }: {
    /** `null` for a generated plan. */
    slots: WeatherSlot[] | null;
    /** What replaces the slots of a generated plan. */
    intentLabel?: string | null;
    timeline: SessionSpan[];
  } = $props();

  /** A race of unknown length still takes room on the axis: an hour, as the
   * generator counts it (METEO§5.4) — drawn dashed, never as a duration. */
  const UNKNOWN_RACE_MIN = 60;

  const sessionEnd = $derived(
    timeline.reduce(
      (end, s) => Math.max(end, s.start_min + (s.estimated && s.duration_min <= 0 ? UNKNOWN_RACE_MIN : s.duration_min)),
      0,
    ),
  );
  const slotsTotal = $derived(slots?.reduce((sum, s) => sum + s.duration_min, 0) ?? 0);
  const scale = $derived(Math.max(sessionEnd, slotsTotal, 1));
  const pct = (minutes: number) => `${(minutes / scale) * 100}%`;

  function sessionLabel(s: SessionSpan): string {
    const minutes = Math.round(s.duration_min);
    if (s.kind === "free_practice") return t("weatherPlan.sessionPractice", { minutes });
    if (s.kind === "qualifying") return t("weatherPlan.sessionQualifying", { minutes });
    return s.duration_min > 0 ? t("weatherPlan.sessionRace", { minutes }) : t("weatherPlan.sessionRaceUnknown");
  }
</script>

<div class="band">
  <div class="tier">
    {#if slots}
      {#each slots as slot, i (i)}
        <div
          class="seg {conditionTone(slot.condition)}"
          style:width={pct(slot.duration_min)}
          title="{t(conditionLabelKey(slot.condition))} · {slot.duration_min} {t('weatherPlan.minutes')}"
        >
          <span class="txt">{t(conditionLabelKey(slot.condition))} · {slot.duration_min}</span>
        </div>
      {/each}
    {:else if intentLabel}
      <div class="seg intent" style:width="100%"><span class="txt">{intentLabel}</span></div>
    {/if}
  </div>
  {#if timeline.length > 0}
    <div class="tier sessions">
      {#each timeline as s, i (i)}
        {@const unknown = s.estimated && s.duration_min <= 0}
        <div
          class="sess"
          class:estimated={s.estimated}
          style:left={pct(s.start_min)}
          style:width={pct(unknown ? UNKNOWN_RACE_MIN : s.duration_min)}
          title={s.estimated && !unknown ? t("weatherPlan.estimateTitle") : ""}
        >
          <span class="txt">{sessionLabel(s)}</span>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .band {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .tier {
    position: relative;
    display: flex;
    height: 22px;
  }
  .seg,
  .sess {
    min-width: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    display: flex;
    align-items: center;
    padding: 0 5px;
  }
  .txt {
    font-size: 10px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--txt2);
  }
  /* Three tones only, from the palette: what the sky does, not which
     condition — the label says that. */
  .seg.dry {
    background: var(--panel2);
    border-top: 2px solid var(--yellow);
  }
  .seg.cloud {
    background: var(--panel2);
    border-top: 2px solid var(--muted);
  }
  .seg.wet {
    background: var(--panel2);
    border-top: 2px solid var(--blue);
  }
  .seg.intent {
    background: var(--panel2);
  }
  .sessions .sess {
    position: absolute;
    top: 0;
    bottom: 0;
    background: var(--bg);
  }
  /* An estimate is never drawn like a duration (METEO§2.2). */
  .sess.estimated {
    border-style: dashed;
  }
  .sess.estimated .txt {
    color: var(--muted);
  }
</style>
