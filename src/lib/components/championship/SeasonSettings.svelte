<script lang="ts">
  // The season's settings (CHAMP§5.3), folded above the calendar: what every
  // round inherits — the weekend, the conditions, the grid rule, the AI — and
  // the ruleset. Each possibility is there, folded behind a sensible default
  // (CHAMP§1).
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, Template } from "$lib/championship/championship";
  import { templateLaunches } from "$lib/championship/championship";
  import { applySeasonFormat, setSeasonCondition } from "$lib/championship/edit";
  import { edit } from "$lib/championship/open.svelte";
  import { SESSION_KEYS, TEMPLATE_KEYS, TEMPLATES } from "$lib/championship/labels";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import ConditionsEditor from "./ConditionsEditor.svelte";
  import WeatherChoiceEditor from "./WeatherChoiceEditor.svelte";
  import GridRulePicker from "./GridRulePicker.svelte";
  import RulesetDialog from "./RulesetDialog.svelte";
  import ChampionshipMusic from "./ChampionshipMusic.svelte";

  let { view }: { view: ChampionshipView } = $props();
  const c = $derived(view.championship);

  let open = $state(false);
  let rulesets = $state(false);

  const formatLabel = $derived(
    c.settings.format
      .map((l) => l.sessions.map((s) => t(SESSION_KEYS[s.kind])).join(" + "))
      .join(" │ "),
  );

  async function applyTemplate(template: Template) {
    const specs = await templateLaunches(template);
    await edit((x) => applySeasonFormat(x, specs));
  }
</script>

<section class="blk">
  <button class="blk-h toggle" type="button" onclick={() => (open = !open)} aria-expanded={open}>
    <span class="blk-t">{t("championship.season.settings")}</span>
    <span class="blk-n">{formatLabel}</span>
  </button>
  {#if open}
    <div class="blk-b body">
      <div class="row">
        <label class="cell grow">
          <span class="lbl">{t("championship.season.name")}</span>
          <input class="input" value={c.name} onchange={(e) => void edit((x) => (x.name = e.currentTarget.value))} />
        </label>
        <label class="cell grow">
          <span class="lbl">{t("championship.season.author")}</span>
          <input class="input" value={c.author} onchange={(e) => void edit((x) => (x.author = e.currentTarget.value))} />
        </label>
      </div>
      <label class="cell">
        <span class="lbl">{t("championship.season.description")}</span>
        <textarea
          class="input"
          rows="2"
          value={c.description}
          onchange={(e) => void edit((x) => (x.description = e.currentTarget.value))}
        ></textarea>
      </label>

      <div class="row">
        <div class="cell">
          <span class="lbl">{t("championship.season.ruleset")}</span>
          <button class="btn" type="button" onclick={() => (rulesets = true)}>
            {view.ruleset.builtin ? t(view.ruleset.name) : view.ruleset.name}
          </button>
        </div>
        <label class="cell">
          <span class="lbl">{t("championship.season.weekend")}</span>
          <select class="input" value="" onchange={(e) => void applyTemplate(e.currentTarget.value as Template)}>
            <option value="" disabled>{t("championship.season.applyTemplate")}</option>
            {#each TEMPLATES as tpl (tpl)}
              <option value={tpl}>{t(TEMPLATE_KEYS[tpl])}</option>
            {/each}
          </select>
        </label>
        <div class="cell">
          <span class="lbl">{t("championship.season.grid")}</span>
          <GridRulePicker
            rule={c.settings.grid}
            onchange={(rule) => void edit((x) => (x.settings.grid = rule ?? { type: "qualifying" }))}
          />
        </div>
      </div>

      <div class="row">
        <div class="cell switch">
          <Switch
            on={c.settings.reverse_second_race_only}
            label={t("championship.season.reverseSecondOnly")}
            onclick={() => void edit((x) => (x.settings.reverse_second_race_only = !x.settings.reverse_second_race_only))}
          />
          <span>{t("championship.season.reverseSecondOnly")}</span>
        </div>
        <div class="cell switch">
          <Switch
            on={c.settings.carry_grid_penalties}
            label={t("championship.season.carryGridPenalties")}
            onclick={() => void edit((x) => (x.settings.carry_grid_penalties = !x.settings.carry_grid_penalties))}
          />
          <span>{t("championship.season.carryGridPenalties")}</span>
        </div>
        <div class="cell switch">
          <Switch
            on={c.settings.penalties}
            label={t("championship.season.gamePenalties")}
            onclick={() => void edit((x) => (x.settings.penalties = !x.settings.penalties))}
          />
          <span>{t("championship.season.gamePenalties")}</span>
        </div>
      </div>

      <div class="lbl section">{t("championship.cond.weather")}</div>
      <WeatherChoiceEditor
        value={c.settings.conditions.weather}
        onchange={(w) => void edit((x) => setSeasonCondition(x.settings.conditions, "weather", w))}
      >
        {#snippet real()}<p class="note">{t("championship.cond.realEachRound")}</p>{/snippet}
      </WeatherChoiceEditor>

      <div class="lbl section">{t("championship.season.conditions")}</div>
      <ConditionsEditor
        season={c.settings.conditions}
        onchange={(key, value) => void edit((x) => setSeasonCondition(x.settings.conditions, key, value))}
      />

      <div class="lbl section">{t("championship.season.ai")}</div>
      <div class="row">
        {#each [{ k: "ai_level", l: t("championship.season.aiLevel"), max: 100 }, { k: "ai_spread", l: t("championship.season.aiSpread"), max: 30 }, { k: "aggression", l: t("championship.season.aggression"), max: 100 }, { k: "aggression_spread", l: t("championship.season.aggressionSpread"), max: 50 }] as f (f.k)}
          {@const key = f.k as "ai_level" | "ai_spread" | "aggression" | "aggression_spread"}
          <div class="cell">
            <span class="lbl">{f.l}</span>
            <NumberStepper
              value={c.settings[key]}
              min={0}
              max={f.max}
              onchange={(n: number) => void edit((x) => (x.settings[key] = n))}
            />
          </div>
        {/each}
      </div>
      <ChampionshipMusic championship={c} />
    </div>
  {/if}
</section>

{#if rulesets}
  <RulesetDialog
    current={c.ruleset_id}
    onclose={() => (rulesets = false)}
    onpick={(id) => {
      rulesets = false;
      void edit((x) => (x.ruleset_id = id));
    }}
  />
{/if}

<style>
  .note {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
  .toggle {
    width: 100%;
    background: none;
    border: none;
    border-bottom: 1px solid var(--line);
    cursor: pointer;
    text-align: left;
    color: inherit;
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 14px 18px;
    align-items: flex-end;
  }
  .cell {
    display: flex;
    flex-direction: column;
    min-width: 140px;
  }
  .grow {
    flex: 1;
  }
  .switch {
    flex-direction: row;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--txt2);
  }
  textarea {
    resize: vertical;
    font: inherit;
  }
</style>
