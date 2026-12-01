<script lang="ts">
  // How long the weather runs when the launch has no known end (METEO§2.2):
  // a race with no lap to estimate it from, an open practice. Shown only
  // then, and only for a weather that changes over time — a past day, a plan
  // drawn at the launch. The session does not end there: the weather stops
  // changing, which the tooltip says rather than a line under the field.
  import { t } from "$lib/i18n/index.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  /** What the launch counts without an answer (`UNKNOWN_RACE_MIN`,
   * `FALLBACK_DURATION_MIN` on the Rust side): shown, so it can be changed. */
  const DEFAULT_MIN = 60;

  let { value, onchange }: { value: number | null | undefined; onchange: (minutes: number) => void } = $props();
</script>

<div class="len" title={t("weatherPlan.weatherLengthHint")}>
  <span class="lbl-key">{t("weatherPlan.weatherLength")}</span>
  <NumberStepper value={value ?? DEFAULT_MIN} min={5} max={600} step={5} variant="compact" width={70} {onchange} />
</div>

<style>
  .len {
    display: flex;
    align-items: center;
    gap: 10px;
  }
</style>
