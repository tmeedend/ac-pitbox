<script lang="ts">
  // A round's weekend (CHAMP§6): the season's by default, its own once
  // changed. Each launch lists its sessions in Quick Drive's order — practice,
  // qualifying, one race — with their lengths and a race's grid rule.
  //
  // Splitting is an option, never the default (CHAMP§2): the gesture that
  // adds a launch says what is gained and what is lost, since AC builds the
  // grid and carries the rubber only within one start.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, Round, SessionKind, Template } from "$lib/championship/championship";
  import { allTemplateLaunches, templateLaunches, type LaunchSpec } from "$lib/championship/championship";
  import {
    addRaceLaunch,
    gridOf,
    isRace,
    nextKinds,
    resetRoundFormat,
    setRoundFormat,
    templateOf,
  } from "$lib/championship/edit";
  import { edit } from "$lib/championship/open.svelte";
  import { GRID_KEYS, SESSION_KEYS, TEMPLATE_KEYS, TEMPLATES } from "$lib/championship/labels";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import GridRulePicker from "./GridRulePicker.svelte";

  let { view, round }: { view: ChampionshipView; round: Round } = $props();

  const c = $derived(view.championship);
  const cond = $derived(c.settings.conditions);

  /** Changes this round, found again by id in the copy being saved. */
  function change(f: (r: Round) => void) {
    return edit((x) => {
      const r = x.rounds.find((y) => y.id === round.id);
      if (r) f(r);
    });
  }

  function inherited(kind: SessionKind): number {
    if (kind === "practice") return round.overrides.practice_min ?? cond.practice_min;
    if (kind === "qualifying" || kind === "qualifying_by_exit") return round.overrides.qualifying_min ?? cond.qualifying_min;
    return round.overrides.race_laps ?? cond.race_laps;
  }

  let templates = $state<Partial<Record<Template, LaunchSpec[]>>>({});
  $effect(() => {
    allTemplateLaunches(TEMPLATES)
      .then((t) => (templates = t))
      .catch((e) => console.warn("weekend templates not read", e));
  });
  /** The template the round's weekend is, shown in the picker. */
  const currentTemplate = $derived(templateOf(round.launches, templates));

  async function applyTemplate(template: Template) {
    const specs = await templateLaunches(template);
    await change((r) => setRoundFormat(r, specs));
  }

  async function addSecondRace() {
    const ok = await confirm(t("championship.format.splitBody"), {
      title: t("championship.format.splitTitle"),
      kind: "info",
    });
    if (ok) await change(addRaceLaunch);
  }
</script>

<section class="blk">
  <div class="blk-h">
    <span class="blk-t">{t("championship.format.title")}</span>
    <span class="blk-n">
      {round.format_overridden ? t("championship.origin.override") : t("championship.origin.season")}
    </span>
  </div>
  <div class="blk-b body">
    <div class="bar">
      <select class="input" value={currentTemplate ?? ""} onchange={(e) => void applyTemplate(e.currentTarget.value as Template)}>
        <option value="" disabled>{t("championship.season.applyTemplate")}</option>
        {#each TEMPLATES as tpl (tpl)}
          <option value={tpl}>{t(TEMPLATE_KEYS[tpl])}</option>
        {/each}
      </select>
      {#if round.format_overridden}
        <button class="btn btn-ghost" type="button" onclick={() => void change((r) => resetRoundFormat(c, r))}>
          {t("championship.format.backToSeason")}
        </button>
      {/if}
      <button class="btn" type="button" onclick={() => void addSecondRace()}>{t("championship.format.addRace")}</button>
    </div>

    {#each round.launches as l, li (li)}
      <div class="launch">
        <div class="lh">
          <span class="lbl">{t("championship.round.launchN", { n: li + 1 })}</span>
          {#if round.launches.length > 1}
            <button
              class="btn btn-ghost small"
              type="button"
              onclick={() => void change((r) => {
                r.launches.splice(li, 1);
                r.format_overridden = true;
              })}>{t("championship.format.removeLaunch")}</button
            >
          {/if}
        </div>
        {#each l.sessions as s, si (si)}
          <div class="sess">
            <span class="kind">{t(SESSION_KEYS[s.kind])}</span>
            <NumberStepper
              value={s.duration ?? inherited(s.kind)}
              min={1}
              max={isRace(s.kind) ? 999 : 600}
              variant="compact"
              width={70}
              onchange={(n: number) => void change((r) => {
                r.launches[li].sessions[si].duration = n;
                r.format_overridden = true;
              })}
            />
            <span class="unit mono">{isRace(s.kind) ? t("championship.format.laps") : t("championship.format.minutes")}</span>
            {#if s.duration != null}
              <button class="link" type="button" onclick={() => void change((r) => (r.launches[li].sessions[si].duration = null))}>
                {t("championship.origin.reset")}
              </button>
            {/if}
            {#if isRace(s.kind)}
              {@const g = gridOf(c, s.grid)}
              <GridRulePicker
                rule={s.grid}
                inheritLabel={t("championship.format.gridInherited", { rule: t(GRID_KEYS[c.settings.grid.type]) })}
                onchange={(rule) => void change((r) => {
                  r.launches[li].sessions[si].grid = rule;
                  r.format_overridden = true;
                })}
              />
              {#if g.inherited}<span class="origin mono">{t("championship.origin.season")}</span>{/if}
            {/if}
            <button
              class="link"
              type="button"
              title={t("championship.format.removeSession")}
              onclick={() => void change((r) => {
                r.launches[li].sessions.splice(si, 1);
                r.format_overridden = true;
              })}>✕</button
            >
          </div>
        {/each}
        {#if nextKinds(l).length}
          <select
            class="input add"
            value=""
            onchange={(e) => {
              const kind = e.currentTarget.value as SessionKind;
              void change((r) => {
                r.launches[li].sessions.push({ kind, duration: null, grid: null });
                r.format_overridden = true;
              });
            }}
          >
            <option value="" disabled>+ {t("championship.format.addSession")}</option>
            {#each nextKinds(l) as k (k)}<option value={k}>{t(SESSION_KEYS[k])}</option>{/each}
          </select>
        {/if}
      </div>
    {/each}
  </div>
</section>

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .bar {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .launch {
    border-left: 2px solid var(--line);
    padding-left: 12px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .lh {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .lh .lbl {
    margin: 0;
  }
  .sess {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .kind {
    width: 150px;
    font-size: 12px;
    color: var(--txt2);
  }
  .unit {
    font-size: 10px;
    color: var(--muted);
  }
  .origin {
    font-size: 9px;
    letter-spacing: 0.8px;
    text-transform: uppercase;
    color: var(--muted);
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    font-size: 11px;
    color: var(--muted);
    cursor: pointer;
    text-decoration: underline;
  }
  .small {
    padding: 2px 6px;
    font-size: 11px;
  }
  .add {
    align-self: flex-start;
    width: auto;
  }
</style>
