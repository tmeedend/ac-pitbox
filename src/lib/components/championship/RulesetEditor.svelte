<script lang="ts">
  // The form of the user's own ruleset (CHAMP§9.1, DISC§7.1): the same
  // sections as a season's sheet, all editable — its name, its scales and
  // what earns points on top, the settings it advises, and the rules Pit Box
  // judges with their parameters. A built-in season has its sheet instead.
  import { t } from "$lib/i18n/index.svelte";
  import type { JudgedParams, Ruleset, SafetyCarLapped, ScaleReach } from "$lib/championship/championship";
  import { NEW_ADVICE } from "$lib/championship/edit";
  import {
    ADVISED_FORMAT_KEYS,
    ADVISED_GRID_KEYS,
    JUDGED_KEYS,
    REACH_KEYS,
    SAFETY_CAR_LAPPED_KEYS,
    type JudgedRule,
  } from "$lib/championship/labels";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import ClassesEditor from "./ClassesEditor.svelte";
  import EventsEditor from "./EventsEditor.svelte";
  import PlayoffsEditor from "./PlayoffsEditor.svelte";
  import RaceBonusesEditor from "./RaceBonusesEditor.svelte";
  import SharesEditor from "./SharesEditor.svelte";
  import StopParams from "./StopParams.svelte";

  let { ruleset, onchange }: { ruleset: Ruleset; onchange: (r: Ruleset) => void } = $props();

  let pointsText = $state("");
  let sprintText = $state("");
  /** The scales of race 1 and race 2 of a round of several (DISC§10.2). */
  let raceTexts = $state(["", ""]);
  let ballastText = $state("");

  $effect(() => {
    pointsText = ruleset.points.join(", ");
    sprintText = ruleset.sprint_points.join(", ");
    raceTexts = [0, 1].map((i) => (ruleset.points_by_race?.[i] ?? []).join(", "));
    ballastText = (ruleset.success_ballast?.by_place ?? []).join(", ");
  });

  /** The scales by race as typed, the trailing empty ones dropped. */
  function byRace(): number[][] {
    const out = raceTexts.map(scale);
    while (out.length && !out[out.length - 1].length) out.pop();
    return out;
  }

  /** A scale as typed: numbers, kept in order, trailing zeros included
   * (CHAMP§9.2 — never normalised), a half point allowed (DISC§4.5). */
  function scale(text: string): number[] {
    return text
      .split(/[\s,;·]+/)
      .filter(Boolean)
      .map((n) => Math.max(0, Number(n)))
      .filter((n) => Number.isFinite(n));
  }

  // The fuel allowance needs a table of litres no editor writes yet: only a
  // copy of a season that has one shows the switch (DISC§12.3).
  const RULES = $derived(
    (Object.keys(JUDGED_KEYS) as JudgedRule[]).filter((k) => k !== "fuel_allocation" || ruleset.fuel?.length),
  );
  /** The driving times (DISC§6.2), in minutes; 0: no limit. */
  const DRIVING = [
    { k: "max_stint_minutes", l: "championship.crew.maxStint" },
    { k: "max_continuous_minutes", l: "championship.crew.maxContinuous" },
    { k: "min_driver_minutes", l: "championship.crew.minDriver" },
    { k: "max_driver_minutes", l: "championship.crew.maxDriver" },
  ] as const;
  /** The usual sanction of a jump start for the ruleset's season (DISC§6). */
  const usualDriveThrough = $derived(ruleset.season != null && ruleset.season < 2020);
  const params = $derived(ruleset.judged.params ?? {});
  /** Once a race has its own pole and fastest lap (DISC§14.2), the ruleset's
   * single ones count no more: not offered. */
  const perRace = $derived(
    new Set<string>(ruleset.race_bonuses?.length ? ["pole_points", "fastest_lap_points"] : []),
  );

  function setParam<K extends keyof JudgedParams>(key: K, value: JudgedParams[K]) {
    update((r) => (r.judged.params = { ...r.judged.params, [key]: value }));
  }

  function setParams(patch: Partial<JudgedParams>) {
    update((r) => (r.judged.params = { ...r.judged.params, ...patch }));
  }

  function update(change: (r: Ruleset) => void) {
    const r = structuredClone($state.snapshot(ruleset));
    change(r);
    onchange(r);
  }
</script>

<div class="form">
  <label class="row">
    <span class="lbl">{t("championship.ruleset.name")}</span>
    <input class="input" value={ruleset.name} onchange={(e) => update((r) => (r.name = e.currentTarget.value))} />
  </label>
  <label class="row">
    <span class="lbl">{t("championship.ruleset.points")}</span>
    <input
      class="input mono"
      bind:value={pointsText}
      onchange={() => update((r) => (r.points = scale(pointsText)))}
    />
  </label>
  <label class="row">
    <span class="lbl">{t("disciplines.sheet.reach")}</span>
    <select
      class="input"
      value={ruleset.reach ?? "listed"}
      onchange={(e) => update((r) => (r.reach = e.currentTarget.value as ScaleReach))}
    >
      {#each Object.entries(REACH_KEYS) as [v, k] (v)}<option value={v}>{t(k)}</option>{/each}
    </select>
  </label>
  <label class="row">
    <span class="lbl">{t("championship.ruleset.sprintPoints")}</span>
    <input
      class="input mono"
      bind:value={sprintText}
      placeholder={t("championship.ruleset.sprintSame")}
      onchange={() => update((r) => (r.sprint_points = scale(sprintText)))}
    />
  </label>
  {#each raceTexts as _, i (i)}
    <label class="row">
      <span class="lbl">{t("championship.ruleset.racePoints", { n: i + 1 })}</span>
      <input
        class="input mono"
        bind:value={raceTexts[i]}
        placeholder={t("championship.ruleset.raceSame")}
        onchange={() => update((r) => (r.points_by_race = byRace()))}
      />
    </label>
  {/each}
  <div class="nums">
    {#each [{ k: "win_points", l: t("championship.ruleset.winPoints") }, { k: "pole_points", l: t("championship.ruleset.pole") }, { k: "qualifying_points", l: t("championship.ruleset.qualifyingPoints") }, { k: "fastest_lap_points", l: t("championship.ruleset.fastestLap") }, { k: "round_fastest_lap_points", l: t("championship.ruleset.roundFastestLap") }, { k: "most_laps_led_points", l: t("championship.ruleset.mostLapsLed") }, { k: "lap_led_points", l: t("championship.ruleset.lapLed") }, { k: "participation_points", l: t("championship.ruleset.participation") }, { k: "dropped_results", l: t("championship.ruleset.dropped") }].filter((f) => !perRace.has(f.k)) as f (f.k)}
      {@const key = f.k as
        | "win_points"
        | "pole_points"
        | "qualifying_points"
        | "fastest_lap_points"
        | "round_fastest_lap_points"
        | "most_laps_led_points"
        | "lap_led_points"
        | "participation_points"
        | "dropped_results"}
      <div class="num">
        <span class="lbl">{f.l}</span>
        <NumberStepper
          value={ruleset[key] ?? 0}
          min={0}
          max={50}
          onchange={(n: number) => update((r) => (r[key] = n))}
        />
      </div>
    {/each}
    <div class="num">
      <span class="lbl">{t("championship.ruleset.teamBest")}</span>
      <NumberStepper
        value={ruleset.team.best_per_session ?? 0}
        min={0}
        max={10}
        emptyValue={0}
        onchange={(n: number) => update((r) => (r.team.best_per_session = n > 0 ? n : null))}
      />
    </div>
  </div>
  <!-- DISC§17.2: the makes' table official, the drivers' unofficial. -->
  <div class="sw">
    <Switch
      on={ruleset.team.makes_title ?? false}
      label={t("championship.ruleset.makesTitle")}
      onclick={() => update((r) => (r.team.makes_title = !r.team.makes_title))}
    />
    {t("championship.ruleset.makesTitle")}
  </div>

  <RaceBonusesEditor {ruleset} {update} />

  <div class="blk-sub sub">
    <Switch
      on={ruleset.success_ballast != null}
      label={t("disciplines.sheet.successBallast")}
      onclick={() =>
        update(
          (r) =>
            (r.success_ballast = r.success_ballast
              ? null
              : { by_place: [], out_of_points_kg: 0, max_kg: null, guest_takes_make_leader: false }),
        )}
    />
    {t("disciplines.sheet.successBallast")}
  </div>
  {#if ruleset.success_ballast}
    {@const b = ruleset.success_ballast}
    <label class="row">
      <span class="lbl">{t("championship.ruleset.ballastByPlace")}</span>
      <input
        class="input mono"
        bind:value={ballastText}
        onchange={() => update((r) => (r.success_ballast!.by_place = scale(ballastText)))}
      />
    </label>
    <div class="nums">
      <div class="num">
        <span class="lbl">{t("championship.ruleset.ballastOutOfPoints")}</span>
        <NumberStepper
          value={b.out_of_points_kg}
          min={0}
          max={50}
          onchange={(n: number) => update((r) => (r.success_ballast!.out_of_points_kg = n))}
        />
      </div>
      <div class="num">
        <span class="lbl">{t("championship.ruleset.ballastMax")}</span>
        <NumberStepper
          value={b.max_kg ?? 0}
          min={0}
          max={200}
          emptyValue={0}
          onchange={(n: number) => update((r) => (r.success_ballast!.max_kg = n > 0 ? n : null))}
        />
      </div>
    </div>
    <div class="sw">
      <Switch
        on={b.guest_takes_make_leader}
        label={t("disciplines.sheet.ballastGuest")}
        onclick={() => update((r) => (r.success_ballast!.guest_takes_make_leader = !b.guest_takes_make_leader))}
      />
      {t("disciplines.sheet.ballastGuest")}
    </div>
  {/if}

  <div class="blk-sub">{t("championship.ruleset.stages")}</div>
  <SharesEditor
    steps={ruleset.stages ?? []}
    edit={(change) => update((r) => change((r.stages ??= [])))}
    {scale}
    addLabel={t("championship.ruleset.addStage")}
  />

  <EventsEditor {ruleset} {update} {scale} />

  <PlayoffsEditor {ruleset} {update} {scale} />

  <ClassesEditor {ruleset} {update} />

  <div class="blk-sub sub">
    <Switch
      on={ruleset.crew != null}
      label={t("championship.crew.crews")}
      onclick={() => update((r) => (r.crew = r.crew ? null : { min: 2, max: 3 }))}
    />
    {t("championship.crew.crews")}
  </div>
  {#if ruleset.crew}
    {@const size = ruleset.crew}
    <div class="nums">
      <div class="num">
        <span class="lbl">{t("championship.crew.min")}</span>
        <NumberStepper value={size.min} min={1} max={size.max} onchange={(n: number) => update((r) => (r.crew!.min = n))} />
      </div>
      <div class="num">
        <span class="lbl">{t("championship.crew.max")}</span>
        <NumberStepper value={size.max} min={size.min} max={4} onchange={(n: number) => update((r) => (r.crew!.max = n))} />
      </div>
    </div>
    <div class="sw">
      <Switch
        on={ruleset.qualifying_by_driver ?? false}
        label={t("championship.crew.byDriver")}
        onclick={() => update((r) => (r.qualifying_by_driver = !r.qualifying_by_driver))}
      />
      {t("championship.crew.byDriver")}
    </div>
  {/if}

  <div class="blk-sub sub">
    <Switch
      on={ruleset.recommended != null}
      label={t("disciplines.sheet.recommended")}
      onclick={() => update((r) => (r.recommended = r.recommended ? null : { ...NEW_ADVICE }))}
    />
    {t("disciplines.sheet.recommended")}
  </div>
  {#if ruleset.recommended}
    {@const a = ruleset.recommended}
    <div class="nums">
      <label class="num">
        <span class="lbl">{t("championship.season.weekend")}</span>
        <select
          class="input"
          value={a.format}
          onchange={(e) => update((r) => (r.recommended!.format = e.currentTarget.value))}
        >
          {#each Object.entries(ADVISED_FORMAT_KEYS) as [v, k] (v)}<option value={v}>{t(k)}</option>{/each}
        </select>
      </label>
      <label class="num">
        <span class="lbl">{t("championship.season.grid")}</span>
        <select class="input" value={a.grid} onchange={(e) => update((r) => (r.recommended!.grid = e.currentTarget.value))}>
          {#each Object.entries(ADVISED_GRID_KEYS) as [v, k] (v)}<option value={v}>{t(k)}</option>{/each}
        </select>
      </label>
      {#each [{ k: "race_km", l: t("championship.ruleset.raceKm"), max: 1000 }, { k: "race_max_hours", l: t("championship.ruleset.raceMaxHours"), max: 24 }, { k: "race_minutes", l: t("championship.ruleset.raceMinutes"), max: 600 }, { k: "sprint_km", l: t("championship.ruleset.sprintKm"), max: 500 }] as f (f.k)}
        {@const key = f.k as "race_km" | "race_max_hours" | "race_minutes" | "sprint_km"}
        <div class="num">
          <span class="lbl">{f.l}</span>
          <NumberStepper
            value={a[key] ?? 0}
            min={0}
            max={f.max}
            emptyValue={0}
            onchange={(n: number) => update((r) => (r.recommended![key] = n > 0 ? n : null))}
          />
        </div>
      {/each}
      {#if a.rule_107}
        <div class="num">
          <span class="lbl">{t("championship.ruleset.qualifyingPercent")}</span>
          <NumberStepper
            value={a.qualifying_percent ?? 107}
            min={101}
            max={130}
            onchange={(n: number) => update((r) => (r.recommended!.qualifying_percent = n))}
          />
        </div>
      {/if}
    </div>
    <div class="switches">
      <span class="sw">
        <Switch
          on={a.rule_107}
          label={t("disciplines.sheet.rule107", { percent: a.qualifying_percent ?? 107 })}
          onclick={() => update((r) => (r.recommended!.rule_107 = !r.recommended!.rule_107))}
        />
        {t("disciplines.sheet.rule107", { percent: a.qualifying_percent ?? 107 })}
      </span>
      <span class="sw">
        <Switch
          on={a.tyre_blankets}
          label={t("launch.tyreBlankets")}
          onclick={() => update((r) => (r.recommended!.tyre_blankets = !r.recommended!.tyre_blankets))}
        />
        {t("launch.tyreBlankets")}
      </span>
    </div>
  {/if}

  <div class="blk-sub sub">{t("disciplines.sheet.judged")}</div>
  <div class="rules">
    {#each RULES as k (k)}
      <div class="rule">
        <span class="sw">
          <Switch on={ruleset.judged[k]} label={t(JUDGED_KEYS[k])} onclick={() => update((r) => (r.judged[k] = !r.judged[k]))} />
          {t(JUDGED_KEYS[k])}
        </span>
        {#if ruleset.judged[k] && k === "track_limits"}
          <div class="params">
            <div class="num">
              <span class="lbl">{t("championship.ruleset.warnings")}</span>
              <NumberStepper
                value={params.track_limit_warnings ?? 3}
                min={0}
                max={20}
                onchange={(n: number) => setParam("track_limit_warnings", n)}
              />
            </div>
            <div class="num">
              <span class="lbl">{t("championship.ruleset.secondsEach")}</span>
              <NumberStepper
                value={params.track_limit_seconds ?? 5}
                min={1}
                max={60}
                onchange={(n: number) => setParam("track_limit_seconds", n)}
              />
            </div>
          </div>
        {:else if ruleset.judged[k] && k === "jump_start"}
          <div class="params">
            <label class="num">
              <span class="lbl">{t("championship.ruleset.sanction")}</span>
              <select
                class="input"
                value={(params.jump_start_drive_through ?? usualDriveThrough) ? "drive" : "time"}
                onchange={(e) => setParam("jump_start_drive_through", e.currentTarget.value === "drive")}
              >
                <option value="time">{t("championship.ruleset.jumpStartTime")}</option>
                <option value="drive">{t("championship.ruleset.driveThrough")}</option>
              </select>
            </label>
          </div>
        {:else if ruleset.judged[k] && k === "drs_one_second"}
          <div class="params">
            <div class="num">
              <span class="lbl">{t("championship.ruleset.drsGap")}</span>
              <NumberStepper
                value={(params.drs_gap_ms ?? 1000) / 1000}
                min={0.1}
                max={5}
                step={0.1}
                decimals={1}
                onchange={(n: number) => setParam("drs_gap_ms", Math.round(n * 1000))}
              />
            </div>
            <div class="num">
              <span class="lbl">{t("championship.ruleset.drsFromLap")}</span>
              <NumberStepper
                value={params.drs_from_lap ?? 3}
                min={1}
                max={20}
                onchange={(n: number) => setParam("drs_from_lap", n)}
              />
            </div>
          </div>
        {:else if ruleset.judged[k] && k === "safety_car"}
          <div class="params">
            <span class="sw">
              <Switch
                on={params.safety_car_pits_closed ?? false}
                label={t("championship.ruleset.pitsClosed")}
                onclick={() => setParam("safety_car_pits_closed", !(params.safety_car_pits_closed ?? false))}
              />
              {t("championship.ruleset.pitsClosed")}
            </span>
            <label class="num">
              <span class="lbl">{t("championship.ruleset.lapped")}</span>
              <select
                class="input"
                value={params.safety_car_lapped ?? "stay"}
                onchange={(e) => setParam("safety_car_lapped", e.currentTarget.value as SafetyCarLapped)}
              >
                {#each Object.entries(SAFETY_CAR_LAPPED_KEYS) as [v, key] (v)}
                  <option value={v}>{t(key)}</option>
                {/each}
              </select>
            </label>
          </div>
        {:else if ruleset.judged[k] && k === "mandatory_stop"}
          <div class="stop"><StopParams {ruleset} {params} {setParam} {setParams} /></div>
        {:else if ruleset.judged[k] && k === "driving_times"}
          <div class="params">
            {#each DRIVING as f (f.k)}
              <div class="num">
                <span class="lbl">{t(f.l)}</span>
                <NumberStepper
                  value={params[f.k] ?? 0}
                  min={0}
                  max={1440}
                  emptyValue={0}
                  onchange={(n: number) => setParam(f.k, n || null)}
                />
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .row {
    display: flex;
    flex-direction: column;
  }
  .nums {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    gap: 12px;
  }
  .num {
    display: flex;
    flex-direction: column;
  }
  .sub {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
  }
  .switches,
  .rules {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .sw {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .params {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    margin: 4px 0 0 44px;
  }
  .stop {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 4px 0 0 44px;
  }
</style>
