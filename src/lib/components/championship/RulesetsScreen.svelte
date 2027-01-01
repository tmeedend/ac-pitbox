<script lang="ts">
  // The rulesets (DISC§7.1), stacked on top of the championship: on the left
  // the disciplines — Grand Prix by era and season, the others by format, and
  // the seasons of a format discipline (Group C) folded under it —,
  // then the user's own rulesets; on
  // the right the sheet of the one picked. A built-in season is read as it
  // is — copied, never changed, so a correction of the shipped data still
  // reaches the championships that use it.
  import { onMount, untrack } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { askConfirm } from "$lib/shell/dialog.svelte";
  import { PITBOX_FILTERS } from "$lib/share/share";
  import ExportDialog from "$lib/components/share/ExportDialog.svelte";
  import { importPitboxFile, pendingPitbox } from "$lib/share/pending.svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { nav } from "$lib/shell/nav.svelte";
  import { goBackOr } from "$lib/shell/navHistory";
  import { deleteRuleset, listRulesets, saveRuleset, type Ruleset } from "$lib/championship/championship";
  import {
    ADVISED_FORMAT_KEYS,
    ADVISED_GRID_KEYS,
    JUDGED_KEYS,
    SAFETY_CAR_LAPPED_KEYS,
    type JudgedRule,
    UNJUDGED_KEYS,
    FORMAT_DISCIPLINES,
    carClassName,
    DISCIPLINE_ABOUT_KEYS,
    REACH_KEYS,
    eraTextKey,
    eventName,
    playoffLines,
    realFieldText,
    realWeekendText,
    retainedText,
    teamScoringText,
    realCalendarLabel,
    rulesetName,
    seasonNoteKey,
  } from "$lib/championship/labels";
  import { applyAdvice, edit, opened } from "$lib/championship/open.svelte";
  import { emptyRuleset } from "$lib/championship/edit";
  import Modal from "$lib/components/ui/Modal.svelte";
  import RulesetEditor from "./RulesetEditor.svelte";
  import CategoryBadge from "./CategoryBadge.svelte";
  import Frozen from "./Frozen.svelte";
  import { isMulticlass } from "$lib/championship/classes";

  const view = $derived(opened.view);
  const c = $derived(view?.championship ?? null);

  let rulesets = $state<Ruleset[]>([]);
  let selected = $state("");
  let error = $state<string | null>(null);
  /** The eras unfolded on the left; the selected season's one opens itself. */
  let unfolded = $state<string[]>([]);

  onMount(async () => {
    await load();
    // DISC§7.1: the season of the first round's year, else the one in use.
    // Of the discipline in use: Grand Prix and Group C share the years 1982–1992.
    const year = c?.rounds.find((r) => r.date)?.date?.slice(0, 4);
    // British and German touring seasons share years too: same variant first.
    const used = rulesets.find((r) => r.id === c?.ruleset_id);
    const discipline = used?.discipline ?? "grand_prix";
    const ofYear = rulesets.filter((r) => r.builtin && r.discipline === discipline && r.season === Number(year));
    pick((ofYear.find((r) => r.variant === used?.variant) ?? ofYear[0])?.id ?? c?.ruleset_id ?? "");
  });

  async function load() {
    try {
      rulesets = await listRulesets();
    } catch (e) {
      error = errorText(e);
    }
  }

  // A ruleset in a `.pitbox` (PITBOX§5.2): exported alone; imported through
  // the shell's dialog, after which the list is read again.
  $effect(() => {
    if (pendingPitbox.imports > 0) untrack(() => void load());
  });

  let exporting = $state(false);

  async function importFile() {
    const picked = await open({
      multiple: false,
      title: t("share.importTitle"),
      filters: PITBOX_FILTERS,
    });
    if (typeof picked === "string") importPitboxFile(picked);
  }

  function pick(id: string) {
    selected = id;
    const r = rulesets.find((r) => r.id === id);
    const fold = r?.era ?? (r?.builtin && r.season ? r.variant : null);
    if (fold && !unfolded.includes(fold)) unfolded = [...unfolded, fold];
  }

  /** The built-in seasons by era, in the data's order (Grand Prix only for
   * now, DISC§9). */
  const eras = $derived.by(() => {
    const out: { era: string; seasons: Ruleset[] }[] = [];
    for (const r of rulesets) {
      if (!r.builtin || !r.era) continue;
      const last = out[out.length - 1];
      if (last?.era === r.era) last.seasons.push(r);
      else out.push({ era: r.era, seasons: [r] });
    }
    return out;
  });
  /** The built-in formats, by discipline (DISC§10), and the seasons some
   * have beside them, folded under the formats, one fold per variant. */
  const formats = $derived(
    Object.entries(FORMAT_DISCIPLINES).map(([discipline, root]) => {
      const all = rulesets.filter((r) => r.builtin && r.discipline === discipline);
      return {
        discipline,
        root,
        name: t(`${root}name`),
        rulesets: all.filter((r) => !r.season),
        seasons: all.filter((r) => r.season),
        folds: [...new Set(all.filter((r) => r.season).map((r) => r.variant))].map((variant) => ({
          variant: variant ?? "",
          seasons: all.filter((r) => r.season && r.variant === variant),
        })),
      };
    }),
  );
  const own = $derived(rulesets.filter((r) => !r.builtin));
  const chosen = $derived(rulesets.find((r) => r.id === selected) ?? null);
  const inUse = $derived(chosen != null && chosen.id === c?.ruleset_id);
  const frozen = $derived(view?.locks.season ?? false);
  const judged = $derived(
    chosen ? (Object.keys(JUDGED_KEYS) as JudgedRule[]).filter((k) => k !== "rolling_start" && chosen.judged[k]) : [],
  );

  function eraLabel(era: string): string {
    return era.replace("-", "–");
  }

  function toggle(era: string) {
    unfolded = unfolded.includes(era) ? unfolded.filter((e) => e !== era) : [...unfolded, era];
  }

  function close() {
    void goBackOr(() => (nav.openPack = null));
  }

  /** DISC§3: taking a ruleset offers its advice; refused, the season keeps
   * its own settings. */
  async function use() {
    if (!chosen) return;
    const id = chosen.id;
    const take =
      chosen.recommended != null &&
      (await askConfirm(t("championship.advice.applyPrompt", { name: rulesetName(chosen) }), {
        title: t("championship.advice.title"),
        okLabel: t("championship.advice.apply"),
        cancelLabel: t("championship.advice.keep"),
      }));
    if (take) await applyAdvice(id);
    else await edit((x) => (x.ruleset_id = id));
    close();
  }

  async function persist(r: Ruleset) {
    try {
      const saved = await saveRuleset(r);
      await load();
      pick(saved.id);
    } catch (e) {
      error = errorText(e);
    }
  }

  /** A user's copy of a ruleset, to change (DISC§2). */
  function copyOf(source: Ruleset): Ruleset {
    return {
      ...$state.snapshot(source),
      id: "",
      name: t("championship.ruleset.copyOf", { name: rulesetName(source) }),
      builtin: false,
    };
  }

  function copy() {
    if (chosen) void persist(copyOf(chosen));
  }

  // « New ruleset » (DISC§7.1): from nothing, or from a shipped season —
  // « Copy » is the shortcut of the second.
  let creating = $state(false);
  let startFrom = $state("");
  function openNew() {
    startFrom = chosen?.builtin ? chosen.id : "";
    creating = true;
  }
  function create() {
    const source = rulesets.find((r) => r.id === startFrom);
    creating = false;
    void persist(source ? copyOf(source) : emptyRuleset(t("championship.ruleset.newName")));
  }

  async function remove() {
    if (!chosen || chosen.builtin) return;
    try {
      await deleteRuleset(chosen.id);
      await load();
      pick(c?.ruleset_id ?? "");
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

{#if exporting && chosen}
  <ExportDialog
    request={{ kind: "ruleset", id: chosen.id }}
    name={rulesetName(chosen)}
    onclose={() => (exporting = false)}
  />
{/if}

{#if creating}
  <Modal title={t("championship.ruleset.new")} onclose={() => (creating = false)} width="420px">
    <label class="from">
      <span class="lbl">{t("championship.ruleset.startFrom")}</span>
      <select class="input" bind:value={startFrom}>
        <option value="">{t("championship.ruleset.startEmpty")}</option>
        {#each eras as e (e.era)}
          <optgroup label={eraLabel(e.era)}>
            {#each e.seasons as r (r.id)}<option value={r.id}>{rulesetName(r)}</option>{/each}
          </optgroup>
        {/each}
        {#each formats as f (f.discipline)}
          <optgroup label={f.name}>
            {#each [...f.rulesets, ...f.seasons] as r (r.id)}<option value={r.id}>{rulesetName(r)}</option>{/each}
          </optgroup>
        {/each}
      </select>
    </label>
    {#snippet footer()}
      <button class="btn" type="button" onclick={() => (creating = false)}>{t("common.cancel")}</button>
      <button class="btn btn-primary" type="button" onclick={create}>{t("championship.ruleset.create")}</button>
    {/snippet}
  </Modal>
{/if}

{#if c}
  <div class="screen">
    <header class="head">
      <h1 class="lbl-screen">
        <button class="crumb" type="button" onclick={() => (nav.openPack = null)}>{c.name}</button>
        <span class="sep">·</span>{t("championship.ruleset.title")}
      </h1>
      <div class="actions">
        <button class="btn" type="button" onclick={() => void importFile()}>{t("share.import")}</button>
        <button class="btn" type="button" onclick={close}>{t("common.back")}</button>
      </div>
    </header>

    {#if error}<p class="errbox">{error}</p>{/if}

    <div class="panes">
      <nav class="blk list">
        <div class="blk-h"><span class="blk-t">{t("disciplines.grandPrix.name")}</span></div>
        <div class="blk-b">
          {#each eras as e (e.era)}
            <button class="era" type="button" onclick={() => toggle(e.era)}>
              <span class="mono">{unfolded.includes(e.era) ? "▾" : "▸"}</span>
              {eraLabel(e.era)}
            </button>
            {#if unfolded.includes(e.era)}
              <div class="seasons">
                {#each e.seasons as r (r.id)}
                  <button
                    class="item mono"
                    class:on={r.id === selected}
                    class:used={r.id === c.ruleset_id}
                    type="button"
                    onclick={() => pick(r.id)}>{r.season}</button
                  >
                {/each}
              </div>
            {/if}
          {/each}
        </div>
        {#each formats as f (f.discipline)}
          <div class="blk-h"><span class="blk-t">{f.name}</span></div>
          <div class="blk-b">
            {#each f.rulesets as r (r.id)}
              <button
                class="item"
                class:on={r.id === selected}
                class:used={r.id === c.ruleset_id}
                type="button"
                onclick={() => pick(r.id)}>{rulesetName(r)}</button
              >
            {/each}
            {#each f.folds as fold (fold.variant)}
              <button class="era" type="button" onclick={() => toggle(fold.variant)}>
                <span class="mono">{unfolded.includes(fold.variant) ? "▾" : "▸"}</span>
                {t(`${f.root}variant.${fold.variant}`)}
              </button>
              {#if unfolded.includes(fold.variant)}
                <div class="seasons">
                  {#each fold.seasons as r (r.id)}
                    <button
                      class="item mono"
                      class:on={r.id === selected}
                      class:used={r.id === c.ruleset_id}
                      type="button"
                      onclick={() => pick(r.id)}>{r.season}</button
                    >
                  {/each}
                </div>
              {/if}
            {/each}
          </div>
        {/each}
        <div class="blk-h"><span class="blk-t">{t("disciplines.sheet.mine")}</span></div>
        <div class="blk-b">
          <button class="item own add" type="button" onclick={openNew}>+ {t("championship.ruleset.new")}</button>
            {#each own as r (r.id)}
              <button
                class="item own"
                class:on={r.id === selected}
                class:used={r.id === c.ruleset_id}
                type="button"
                onclick={() => pick(r.id)}>{r.name}</button
              >
            {/each}
        </div>
      </nav>

      {#if chosen}
        <section class="blk sheet">
          <div class="blk-h">
            <span class="blk-t">{rulesetName(chosen)}</span>
            {#if realCalendarLabel(chosen)}<span class="pill">{realCalendarLabel(chosen)}</span>{/if}
            {#if inUse}<span class="blk-n">{t("disciplines.sheet.inUse")}</span>{/if}
          </div>
          <div class="blk-b body">
            <div class="acts">
              <!-- A launched season keeps its ruleset (CHAMP§3.2): the sheets
                   still read, none is taken. -->
              <Frozen reason={frozen && !inUse ? t("championship.frozen.season") : null}>
                <button class="btn btn-primary" type="button" disabled={inUse || frozen} onclick={() => void use()}
                  >{t("championship.ruleset.use")}</button
                >
              </Frozen>
              <button class="btn" type="button" onclick={copy}>{t("championship.ruleset.copy")}</button>
              {#if !chosen.builtin}
                <button class="btn" type="button" onclick={() => (exporting = true)}>{t("share.export")}</button>
                <button class="btn btn-ghost" type="button" disabled={inUse} onclick={() => void remove()}
                  >{t("championship.ruleset.delete")}</button
                >
              {/if}
            </div>

            {#if chosen.builtin}
              {@const era = eraTextKey(chosen)}
              {@const note = seasonNoteKey(chosen)}
              {@const about = chosen.discipline ? DISCIPLINE_ABOUT_KEYS[chosen.discipline] : undefined}
              {#if about}<p class="text">{t(about)}</p>{/if}
              {#if era}<p class="text">{t(era)}</p>{/if}
              {#if note}<p class="text">{t(note)}</p>{/if}

              <div class="blk-sub">{t("disciplines.sheet.points")}</div>
              <dl>
                <!-- A scale relative to the field's size lists no points. -->
                {#if chosen.points.length}
                  <dt>{t("championship.ruleset.points")}</dt>
                  <dd class="mono">{chosen.points.join(" · ")}</dd>
                {/if}
                <!-- DISC§4.2: past the listed places, the last one again, or the field's size. -->
                {#if chosen.reach && chosen.reach !== "listed"}
                  <dt>{t("disciplines.sheet.reach")}</dt>
                  <dd>{t(REACH_KEYS[chosen.reach])}</dd>
                {/if}
                {#each chosen.stages ?? [] as stage, i (i)}
                  <dt>{t("disciplines.sheet.stage", { n: i + 1, share: Math.round(stage.at_share * 100) })}</dt>
                  <dd class="mono">{stage.points.join(" · ")}</dd>
                {/each}
                {#if chosen.sprint_points.length}
                  <dt>{t("championship.ruleset.sprintPoints")}</dt>
                  <dd class="mono">{chosen.sprint_points.join(" · ")}</dd>
                {/if}
                {#if chosen.qualifying_scale?.length}
                  <dt>{t("championship.ruleset.qualifyingScale")}</dt>
                  <dd class="mono">{chosen.qualifying_scale.join(" · ")}</dd>
                {/if}
                {#each chosen.points_by_race as scale, i (i)}
                  {#if scale.length}
                    <dt>{t("championship.ruleset.racePoints", { n: i + 1 })}</dt>
                    <dd class="mono">{scale.join(" · ")}</dd>
                  {/if}
                {/each}
                {#each [{ v: chosen.win_points, k: "championship.ruleset.winPoints" }, { v: chosen.pole_points, k: "championship.ruleset.pole" }, { v: chosen.qualifying_points, k: "championship.ruleset.qualifyingPoints" }, { v: chosen.round_fastest_lap_points, k: "championship.ruleset.roundFastestLap" }, { v: chosen.most_laps_led_points, k: "championship.ruleset.mostLapsLed" }, { v: chosen.lap_led_points, k: "championship.ruleset.lapLed" }].filter((b) => b.v) as b (b.k)}
                  <dt>{t(b.k)}</dt>
                  <dd class="mono">{b.v}</dd>
                {/each}
                {#if chosen.fastest_lap_points}
                  <dt>{t("championship.ruleset.fastestLap")}</dt>
                  <dd>
                    {chosen.fastest_lap_within
                      ? t("disciplines.sheet.fastestLapWithin", {
                          n: chosen.fastest_lap_points,
                          within: chosen.fastest_lap_within,
                        })
                      : chosen.fastest_lap_points}
                  </dd>
                {/if}
                <!-- DISC§14.2: the bonuses of each race, and what the fastest lap asks. -->
                {#each chosen.race_bonuses ?? [] as b, i (i)}
                  <dt>{t("championship.ruleset.raceN", { n: i + 1 })}</dt>
                  <dd>{t("disciplines.sheet.raceBonus", { pole: b.pole, fastestLap: b.fastest_lap })}</dd>
                {/each}
                {#if chosen.race_bonuses?.length && chosen.fastest_lap_within}
                  <dt>{t("championship.ruleset.fastestLap")}</dt>
                  <dd>{t("disciplines.sheet.fastestLapTop", { within: chosen.fastest_lap_within })}</dd>
                {/if}
                {#if chosen.fastest_lap_min_laps_percent}
                  <dt>{t("championship.ruleset.fastestLap")}</dt>
                  <dd>{t("disciplines.sheet.fastestLapLaps", { percent: chosen.fastest_lap_min_laps_percent })}</dd>
                {/if}
                <dt>{t("disciplines.sheet.retained")}</dt>
                <dd>{retainedText(chosen.retained)}</dd>
                {#each Object.entries(chosen.retained_by_table ?? {}) as [table, r] (table)}
                  {@const k = chosen.categories.find((x) => x.id === table)}
                  <dt>{t("disciplines.sheet.retainedOf")} <CategoryBadge category={k} />{#if !k}{table}{/if}</dt>
                  <dd>{retainedText(r)}</dd>
                {/each}
                <dt>{t("disciplines.sheet.teams")}</dt>
                <dd>{teamScoringText(chosen)}</dd>
                {#if chosen.real}
                  {@const real = chosen.real}
                  {#if real.weekend.length}
                    <dt>{t("championship.real.weekend")}</dt>
                    <dd>{realWeekendText(real)}</dd>
                  {/if}
                  {#if real.field}
                    <dt>{t("championship.real.field")}</dt>
                    <dd>{realFieldText(real.field, chosen)}</dd>
                  {/if}
                  {#if real.calendar.length}
                    <dt>{t("championship.real.calendar")}</dt>
                    <dd>{t("championship.real.rounds", { count: real.calendar.length })}</dd>
                  {/if}
                {/if}
                {#if chosen.success_ballast}
                  {@const b = chosen.success_ballast}
                  <dt>{t("disciplines.sheet.successBallast")}</dt>
                  <dd>
                    <span class="mono">{b.by_place.join(" · ")} kg</span>
                    {#if b.out_of_points_kg}· {t("disciplines.sheet.ballastOutOfPoints", { n: b.out_of_points_kg })}{/if}
                    {#if b.max_kg}· {t("disciplines.sheet.ballastMax", { n: b.max_kg })}{/if}
                    {#if b.guest_takes_make_leader}· {t("disciplines.sheet.ballastGuest")}{/if}
                  </dd>
                {/if}
                {#if chosen.back_of_grid}
                  {@const k = chosen.categories.find((x) => x.id === chosen.back_of_grid)}
                  <dt>{t("disciplines.sheet.backOfGrid")}</dt>
                  <dd><CategoryBadge category={k} />{#if !k}{chosen.back_of_grid}{/if}</dd>
                {/if}
                {#if chosen.last_round_factor > 1}
                  <dt>{t("disciplines.sheet.lastRound")}</dt>
                  <dd class="mono">×{chosen.last_round_factor}</dd>
                {/if}
              </dl>

              {#if chosen.playoffs}
                <div class="blk-sub">{t("disciplines.sheet.playoffs")}</div>
                <ul>
                  {#each playoffLines(chosen.playoffs) as line, i (i)}<li>{line}</li>{/each}
                </ul>
              {/if}

              {#if chosen.events.length}
                <div class="blk-sub">{t("championship.event.events")}</div>
                <dl>
                  {#each chosen.events as ev (ev.id)}
                    <dt>{eventName(ev)}</dt>
                    <dd class="mono">
                      {(ev.points.length ? ev.points : chosen.points).join(" · ")}
                      {#if ev.points_factor}<span> ×{ev.points_factor}</span>{/if}
                      {#if ev.qualifying_scale?.length}
                        <div>{t("championship.ruleset.qualifyingScale")} {ev.qualifying_scale.join(" · ")}</div>
                      {/if}
                      {#each ev.intermediate as step, j (j)}
                        <div>{t("championship.event.onTheWay", { share: Math.round(step.at_share * 100) })} {step.points.join(" · ")}</div>
                      {/each}
                    </dd>
                  {/each}
                </dl>
              {/if}

              {#if isMulticlass(chosen)}
                <div class="blk-sub">{t("championship.classes.title")}</div>
                <dl>
                  {#if chosen.car_classes.length}
                    <dt>{t("championship.classes.carClasses")}</dt>
                    <dd>{chosen.car_classes.map(carClassName).join(" · ")}</dd>
                  {/if}
                  {#if chosen.categories.length}
                    <dt>{t("championship.classes.categories")}</dt>
                    <dd class="cats">{#each chosen.categories as k (k.id)}<CategoryBadge category={k} />{/each}</dd>
                  {/if}
                  <dt>{t("championship.classes.overall")}</dt>
                  <dd>{t(chosen.overall_classification ? "championship.cond.on" : "championship.cond.off")}</dd>
                </dl>
              {/if}

              {#if chosen.recommended}
                {@const r = chosen.recommended}
                <div class="blk-sub">{t("disciplines.sheet.recommended")}</div>
                <dl>
                  <dt>{t("championship.season.weekend")}</dt>
                  <dd>{t(ADVISED_FORMAT_KEYS[r.format] ?? r.format)}</dd>
                  <dt>{t("championship.season.grid")}</dt>
                  <dd>{t(ADVISED_GRID_KEYS[r.grid] ?? r.grid)}</dd>
                  {#if r.rule_107}
                    <dt>{t("disciplines.sheet.rule107", { percent: r.qualifying_percent ?? 107 })}</dt>
                    <dd>{t("championship.cond.on")}</dd>
                  {/if}
                  {#if r.race_km || r.race_max_hours || r.race_minutes}
                    <dt>{t("disciplines.sheet.raceLength")}</dt>
                    <dd class="mono">
                      {[
                        r.race_km ? `${r.race_km} km` : null,
                        r.race_max_hours ? `≤ ${r.race_max_hours} h` : null,
                        r.race_minutes ? t("disciplines.sheet.minutes", { n: r.race_minutes }) : null,
                      ]
                        .filter(Boolean)
                        .join(" · ")}
                    </dd>
                  {/if}
                  {#if r.sprint_km}
                    <dt>{t("disciplines.sheet.sprintLength")}</dt>
                    <dd class="mono">{r.sprint_km} km</dd>
                  {/if}
                  <dt>{t("launch.tyreBlankets")}</dt>
                  <dd>{t(r.tyre_blankets ? "championship.cond.on" : "championship.cond.off")}</dd>
                </dl>
              {/if}

              {#if chosen.car_families.length || chosen.suggested_cars.length}
                <div class="blk-sub">{t("disciplines.sheet.cars")}</div>
                {#if chosen.car_families.length}
                  <p class="text">{chosen.car_families.map((f) => t(`families.${f}`)).join(" · ")}</p>
                {/if}
                {#if chosen.suggested_cars.length}
                  <ul class="sources">
                    {#each chosen.suggested_cars as car (car.name)}
                      <li>
                        {#if car.url}
                          <button class="link" type="button" onclick={() => openUrl(car.url).catch((e) => console.warn("openUrl", e))}
                            >{car.name}</button
                          >
                        {:else}{car.name}{/if}
                      </li>
                    {/each}
                  </ul>
                {/if}
              {/if}

              <div class="blk-sub">{t("disciplines.sheet.start")}</div>
              <p class="text">
                {t(chosen.judged.rolling_start ? "disciplines.sheet.startRolling" : "disciplines.sheet.startStanding")}
              </p>

              {#if judged.length}
                <div class="blk-sub">{t("disciplines.sheet.judged")}</div>
                <ul>
                  {#each judged as k (k)}
                    <li>
                      {t(JUDGED_KEYS[k])}
                      {#if k === "mandatory_stop"}
                        {@const p = chosen.judged.params}
                        <span class="detail">
                          {p.stop_from_percent != null && p.stop_to_percent != null
                            ? t("disciplines.sheet.stopWindowPercent", { from: p.stop_from_percent, to: p.stop_to_percent })
                            : t(p.stop_min_seconds === 0 ? "disciplines.sheet.stopWindowOnly" : "disciplines.sheet.stopWindow", {
                                from: p.stop_from_minute ?? 20,
                                to: p.stop_to_minute ?? 30,
                                seconds: p.stop_min_seconds ?? 60,
                              })}{#if p.stop_min_tyres}{t("disciplines.sheet.stopTyres", { n: p.stop_min_tyres })}{/if}
                        </span>
                      {/if}
                      {#if k === "safety_car"}
                        {@const p = chosen.judged.params}
                        <span class="detail">
                          {t(p.safety_car_pits_closed ? "disciplines.sheet.safetyCarPitsClosed" : "disciplines.sheet.safetyCarPitsOpen")}
                          · {t(SAFETY_CAR_LAPPED_KEYS[p.safety_car_lapped ?? "stay"])}
                          {#if p.virtual_safety_car}· {p.virtual_safety_car_kmh
                              ? t("disciplines.sheet.fullCourseYellow", { kmh: p.virtual_safety_car_kmh })
                              : t("disciplines.sheet.virtualSafetyCar")}{/if}
                          {#if p.virtual_safety_car && p.virtual_safety_car_pits_closed}· {t(
                              "disciplines.sheet.virtualPitsClosed",
                            )}{/if}
                        </span>
                      {/if}
                      {#if k === "fuel_allocation"}
                        {#each chosen.fuel ?? [] as f (f.class)}
                          {@const car = chosen.car_classes.find((x) => x.id === f.class)}
                          <span class="detail fuel mono">
                            {[
                              car ? carClassName(car) : f.class,
                              f.per_1000_km != null ? t("disciplines.sheet.fuelPer1000", { n: f.per_1000_km }) : null,
                              f.per_24h != null ? t("disciplines.sheet.fuelPer24h", { n: f.per_24h }) : null,
                              f.per_race != null ? t("disciplines.sheet.fuelPerRace", { n: f.per_race }) : null,
                              f.max_refuels_per_1000_km != null
                                ? t("disciplines.sheet.refuels", { n: f.max_refuels_per_1000_km })
                                : null,
                            ]
                              .filter(Boolean)
                              .join(" · ")}
                          </span>
                        {/each}
                      {/if}
                    </li>
                  {/each}
                </ul>
              {/if}
              {#if chosen.unjudged.length}
                <div class="blk-sub">{t("disciplines.sheet.unjudged")}</div>
                <ul>
                  {#each chosen.unjudged as u (u)}<li>{t(UNJUDGED_KEYS[u] ?? u)}</li>{/each}
                </ul>
              {/if}

              {#if chosen.sources.length}
                <div class="blk-sub">{t("disciplines.sheet.sources")}</div>
                <ul class="sources">
                  {#each chosen.sources as s (s)}
                    <li>
                      <button class="link mono" type="button" onclick={() => openUrl(s).catch((e) => console.warn("openUrl", e))}
                        >{s}</button
                      >
                    </li>
                  {/each}
                </ul>
              {/if}
            {:else}
              <RulesetEditor ruleset={chosen} onchange={(r) => void persist(r)} />
            {/if}
          </div>
        </section>
      {/if}
    </div>
  </div>
{/if}

<style>
  .screen {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: var(--champ-width);
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .actions,
  .acts {
    display: flex;
    gap: 6px;
  }
  .from {
    display: flex;
    flex-direction: column;
  }
  .add {
    color: var(--muted);
  }
  .crumb {
    background: none;
    border: none;
    padding: 0;
    font: inherit;
    color: var(--muted);
    cursor: pointer;
  }
  .crumb:hover {
    color: var(--txt);
  }
  .sep {
    color: var(--faint);
    margin: 0 8px;
  }
  .panes {
    display: grid;
    grid-template-columns: 240px minmax(0, 1fr);
    gap: 14px;
    align-items: start;
  }
  .list,
  .sheet {
    margin-bottom: 0;
  }
  .era,
  .item {
    display: block;
    width: 100%;
    text-align: left;
    background: none;
    border: none;
    padding: 4px 6px;
    font: inherit;
    font-size: 12px;
    color: var(--txt2);
    cursor: pointer;
    border-radius: 3px;
  }
  .era:hover,
  .item:hover {
    color: var(--txt);
  }
  .seasons {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    padding: 2px 0 6px 14px;
  }
  .item.on {
    background: var(--line);
    color: var(--txt);
  }
  /* The ruleset the championship uses, wherever the selection is. */
  .item.used {
    color: var(--rosso);
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  /* The body already spaces its parts: a subtitle sits away from what comes
     before it and close to what it titles. */
  .body .blk-sub {
    margin: 12px 0 0;
  }
  .text {
    margin: 0;
    font-size: 12px;
    color: var(--txt2);
    line-height: 1.5;
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 4px 16px;
    margin: 0;
    font-size: 12px;
  }
  dt {
    color: var(--muted);
  }
  .cats {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  dd {
    margin: 0;
    color: var(--txt);
  }
  ul {
    margin: 0;
    padding-left: 18px;
    font-size: 12px;
    color: var(--txt2);
  }
  .detail {
    color: var(--muted);
  }
  .fuel {
    display: block;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    font-size: 11px;
    color: var(--txt2);
    text-decoration: underline;
    cursor: pointer;
    text-align: left;
    word-break: break-all;
  }
</style>
