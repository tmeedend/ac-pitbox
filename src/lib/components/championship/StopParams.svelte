<script lang="ts">
  // The parameters of the mandatory stop (DISC§6.1): its window, how many,
  // what the minimum measures and for whom, and the real regulations'
  // sanctions.
  import { t } from "$lib/i18n/index.svelte";
  import {
    CUP_STOP_SANCTIONS,
    type JudgedParams,
    type Ruleset,
    type StopSanction,
    type StopSanctions,
  } from "$lib/championship/championship";
  import { categoryName } from "$lib/championship/labels";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";

  let {
    ruleset,
    params,
    setParam,
    setParams,
  }: {
    ruleset: Ruleset;
    params: JudgedParams;
    setParam: <K extends keyof JudgedParams>(key: K, value: JudgedParams[K]) => void;
    /** Several at once: the window's two bounds change together. */
    setParams: (patch: Partial<JudgedParams>) => void;
  } = $props();

  /** The window in minutes of race, or in percent of its distance (DISC§6.1):
   * the percent needs both bounds. */
  const byDistance = $derived(params.stop_from_percent != null && params.stop_to_percent != null);
  function setWindow(distance: boolean) {
    setParams(distance ? { stop_from_percent: 15, stop_to_percent: 70 } : { stop_from_percent: null, stop_to_percent: null });
  }

  const BY_TIME = [
    { k: "stop_from_minute", l: "championship.ruleset.stopFrom", v: 20, min: 0, max: 600 },
    { k: "stop_to_minute", l: "championship.ruleset.stopTo", v: 30, min: 0, max: 600 },
  ] as const;
  const BY_DISTANCE = [
    { k: "stop_from_percent", l: "championship.stop.fromPercent", v: 15, min: 0, max: 100 },
    { k: "stop_to_percent", l: "championship.stop.toPercent", v: 70, min: 0, max: 100 },
  ] as const;
  const NUMBERS = [
    { k: "stop_min_seconds", l: "championship.ruleset.stopMinSeconds", v: 60, min: 0, max: 600 },
    { k: "stop_count", l: "championship.stop.count", v: 1, min: 1, max: 3 },
    { k: "stop_min_tyres", l: "championship.stop.minTyres", v: 0, min: 0, max: 4 },
  ] as const;
  const SLOTS = [
    { k: "outside", l: "championship.stop.outside" },
    { k: "short_within_second", l: "championship.stop.shortWithinSecond" },
    { k: "short", l: "championship.stop.short" },
  ] as const;
  const TYPES = ["none", "seconds", "seconds_plus_missing", "stop_and_go", "stop_and_go_of_missing"] as const;
  const TYPE_KEYS: Record<StopSanction["type"], string> = {
    none: "championship.stop.none",
    seconds: "championship.stop.seconds",
    seconds_plus_missing: "championship.stop.secondsPlusMissing",
    stop_and_go: "championship.stop.stopAndGo",
    stop_and_go_of_missing: "championship.stop.stopAndGoOfMissing",
  };

  const sanctions = $derived(params.stop_sanctions ?? CUP_STOP_SANCTIONS);

  function setSanction(slot: keyof StopSanctions, s: StopSanction) {
    setParam("stop_sanctions", { ...sanctions, [slot]: s });
  }

  function ofType(type: StopSanction["type"], seconds: number): StopSanction {
    return type === "none" || type === "stop_and_go_of_missing" ? { type } : { type, seconds };
  }
</script>

<div class="params">
  <label class="num">
    <span class="lbl">{t("championship.stop.window")}</span>
    <select
      class="input"
      value={byDistance ? "distance" : "time"}
      onchange={(e) => setWindow(e.currentTarget.value === "distance")}
    >
      <option value="time">{t("championship.stop.byTime")}</option>
      <option value="distance">{t("championship.stop.byDistance")}</option>
    </select>
  </label>
  {#each [...(byDistance ? BY_DISTANCE : BY_TIME), ...NUMBERS] as f (f.k)}
    <div class="num">
      <span class="lbl">{t(f.l)}</span>
      <NumberStepper value={params[f.k] ?? f.v} min={f.min} max={f.max} onchange={(n: number) => setParam(f.k, n)} />
    </div>
  {/each}
  <label class="num">
    <span class="lbl">{t("championship.stop.measure")}</span>
    <select
      class="input"
      value={params.stop_measure ?? "stationary"}
      onchange={(e) => setParam("stop_measure", e.currentTarget.value as "stationary" | "pit_lane")}
    >
      <option value="stationary">{t("championship.stop.stationary")}</option>
      <option value="pit_lane">{t("championship.stop.pitLane")}</option>
    </select>
  </label>
  <span class="num change">
    <span class="lbl">{t("championship.stop.driverChange")}</span>
    <Switch
      on={params.stop_driver_change ?? false}
      label={t("championship.stop.driverChange")}
      onclick={() => setParam("stop_driver_change", !(params.stop_driver_change ?? false))}
    />
  </span>
  {#if ruleset.categories.length}
    <label class="num">
      <span class="lbl">{t("championship.stop.minFor")}</span>
      <select
        class="input"
        value={params.stop_min_category ?? ""}
        onchange={(e) => setParam("stop_min_category", e.currentTarget.value || null)}
      >
        <option value="">{t("championship.stop.everyone")}</option>
        {#each ruleset.categories as c (c.id)}
          <option value={c.id}>{categoryName(c)}</option>
        {/each}
      </select>
    </label>
  {/if}
</div>
<div class="params">
  {#each SLOTS as slot (slot.k)}
    {@const s = sanctions[slot.k]}
    <label class="num">
      <span class="lbl">{t(slot.l)}</span>
      <select
        class="input"
        value={s.type}
        onchange={(e) =>
          setSanction(slot.k, ofType(e.currentTarget.value as StopSanction["type"], "seconds" in s ? s.seconds : 10))}
      >
        {#each TYPES as type (type)}
          <option value={type}>{t(TYPE_KEYS[type])}</option>
        {/each}
      </select>
      {#if "seconds" in s}
        <NumberStepper
          value={s.seconds}
          min={0}
          max={600}
          onchange={(n: number) => setSanction(slot.k, ofType(s.type, n))}
        />
      {/if}
    </label>
  {/each}
</div>

<style>
  .params {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
  }
  .num {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
</style>
