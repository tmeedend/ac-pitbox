<script lang="ts">
  // The season tab (CHAMP§5.3, CHAMP§14.2): what the championship is and what
  // every round starts from. Two kinds of card, told apart by their title: the
  // championship itself (who it is, how it scores), and the "default …" cards —
  // weekend, weather, conditions — which a round inherits until it sets its own.
  // The opponents are the season's too: an entry inherits them until it sets
  // its own (Entries tab).
  //
  // Two columns of the same height. The right one is the tall one (points,
  // opponents, weather); the left one — the championship, the weekend — is
  // stretched to match by its description field, the only one that can grow
  // without looking empty.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, Template } from "$lib/championship/championship";
  import { templateLaunches } from "$lib/championship/championship";
  import { applySeasonFormat, regenerateDates, setSeasonCondition } from "$lib/championship/edit";
  import DateInput from "$lib/components/ui/DateInput.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import { edit } from "$lib/championship/open.svelte";
  import { TEMPLATE_KEYS, TEMPLATES } from "$lib/championship/labels";
  import { AGGRESSION_MAX, AGGRESSION_MIN, AI_LEVEL_MAX, AI_LEVEL_MIN } from "$lib/launch/launch";
  import CenterSpread from "$lib/components/launch/CenterSpread.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import ConditionsEditor from "./ConditionsEditor.svelte";
  import WeatherChoiceEditor from "./WeatherChoiceEditor.svelte";
  import GridRulePicker from "./GridRulePicker.svelte";
  import RulesetDialog from "./RulesetDialog.svelte";
  import ChampionshipMusic from "./ChampionshipMusic.svelte";

  let { view }: { view: ChampionshipView } = $props();
  const c = $derived(view.championship);

  let rulesets = $state(false);

  /** CHAMP§5.6: two weeks between rounds unless the season says otherwise. */
  const DEFAULT_CADENCE = 14;
  const cadence = $derived(c.settings.cadence_days ?? DEFAULT_CADENCE);
  /** Every date is rewritten: asked twice, the hand-set ones included. */
  let confirmRegenerate = $state(false);
  function regenerate() {
    confirmRegenerate = false;
    void edit((x) =>
      regenerateDates(x, x.settings.first_date ?? view.calendar_start, x.settings.cadence_days ?? DEFAULT_CADENCE),
    );
  }

  async function applyTemplate(template: Template) {
    const specs = await templateLaunches(template);
    await edit((x) => applySeasonFormat(x, specs));
  }
</script>

<div class="season">
  <div class="top">
    <div class="col">
      <section class="blk card grows">
        <div class="blk-h"><span class="blk-t">{t("championship.season.about")}</span></div>
        <div class="blk-b body grows">
          <div class="row">
            <label class="cell grow">
              <span class="lbl">{t("championship.season.name")}</span>
              <input class="input" value={c.name} onchange={(e) => void edit((x) => (x.name = e.currentTarget.value))} />
            </label>
            <label class="cell grow">
              <span class="lbl">{t("championship.season.author")}</span>
              <input
                class="input"
                value={c.author}
                onchange={(e) => void edit((x) => (x.author = e.currentTarget.value))}
              />
            </label>
          </div>
          <label class="cell grows">
            <span class="lbl">{t("championship.season.description")}</span>
            <textarea
              class="input"
              value={c.description}
              onchange={(e) => void edit((x) => (x.description = e.currentTarget.value))}
            ></textarea>
          </label>
          <!-- Where the season comes from (MCP§5): written by the AI connector,
               edited like the description, hidden when empty. -->
          {#if c.notes}
            <label class="cell grows">
              <span class="lbl">{t("championship.season.notes")}</span>
              <textarea
                class="input"
                value={c.notes}
                onchange={(e) => void edit((x) => (x.notes = e.currentTarget.value))}
              ></textarea>
            </label>
          {/if}
        </div>
      </section>

      <!-- The calendar's dates (CHAMP§5.6): where the first round falls and
           how far apart the next ones are. A round added takes the next slot;
           « Regenerate » spreads the current order again. -->
      <section class="blk card">
        <div class="blk-h"><span class="blk-t">{t("championship.season.calendar")}</span></div>
        <div class="blk-b body">
          <div class="row">
            <label class="cell">
              <span class="lbl">{t("championship.season.firstDate")}</span>
              <DateInput
                value={c.settings.first_date ?? view.calendar_start}
                onchange={(d) => void edit((x) => (x.settings.first_date = d))}
              />
            </label>
            <div class="cell">
              <span class="lbl">{t("championship.season.cadence")}</span>
              <NumberStepper
                value={cadence}
                min={1}
                max={90}
                onchange={(n: number) => void edit((x) => (x.settings.cadence_days = n))}
              />
            </div>
            <div class="cell">
              {#if confirmRegenerate}
                <span class="lbl">{t("championship.season.regenerateConfirm")}</span>
                <span class="acts">
                  <button class="btn btn-primary" type="button" onclick={regenerate}>{t("championship.season.regenerate")}</button>
                  <button class="btn" type="button" onclick={() => (confirmRegenerate = false)}>{t("common.cancel")}</button>
                </span>
              {:else}
                <button class="btn" type="button" disabled={c.rounds.length === 0} onclick={() => (confirmRegenerate = true)}>
                  {t("championship.season.regenerate")}
                </button>
              {/if}
            </div>
          </div>
        </div>
      </section>

      <section class="blk card">
        <div class="blk-h"><span class="blk-t">{t("championship.season.weekendDefault")}</span></div>
        <div class="blk-b body">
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
          <div class="cell switch">
            <Switch
              on={c.settings.reverse_second_race_only}
              label={t("championship.season.reverseSecondOnly")}
              onclick={() => void edit((x) => (x.settings.reverse_second_race_only = !x.settings.reverse_second_race_only))}
            />
            <span>{t("championship.season.reverseSecondOnly")}</span>
          </div>
        </div>
      </section>
    </div>

    <div class="col">
      <section class="blk card">
        <div class="blk-h"><span class="blk-t">{t("championship.season.scoring")}</span></div>
        <div class="blk-b body">
          <div class="cell">
            <span class="lbl">{t("championship.season.ruleset")}</span>
            <button class="btn" type="button" onclick={() => (rulesets = true)}>
              {view.ruleset.builtin ? t(view.ruleset.name) : view.ruleset.name}
            </button>
          </div>
          <div class="cell switch">
            <Switch
              on={c.settings.penalties}
              label={t("championship.season.gamePenalties")}
              onclick={() => void edit((x) => (x.settings.penalties = !x.settings.penalties))}
            />
            <span>{t("championship.season.gamePenalties")}</span>
          </div>
          <div class="cell switch">
            <Switch
              on={c.settings.carry_grid_penalties}
              label={t("championship.season.carryGridPenalties")}
              onclick={() => void edit((x) => (x.settings.carry_grid_penalties = !x.settings.carry_grid_penalties))}
            />
            <span>{t("championship.season.carryGridPenalties")}</span>
          </div>
        </div>
      </section>

      <section class="blk card">
        <div class="blk-h"><span class="blk-t">{t("championship.season.ai")}</span></div>
        <div class="blk-b sliders">
          <CenterSpread
            label={t("launch.aiRangeLabel")}
            center={c.settings.ai_level}
            spread={c.settings.ai_spread}
            min={AI_LEVEL_MIN}
            max={AI_LEVEL_MAX}
            onchange={(level, spread) =>
              void edit((x) => {
                x.settings.ai_level = level;
                x.settings.ai_spread = spread;
              })}
          />
          <CenterSpread
            label={t("launch.aggressionLabel")}
            center={c.settings.aggression}
            spread={c.settings.aggression_spread}
            min={AGGRESSION_MIN}
            max={AGGRESSION_MAX}
            onchange={(level, spread) =>
              void edit((x) => {
                x.settings.aggression = level;
                x.settings.aggression_spread = spread;
              })}
          />
        </div>
      </section>

      <section class="blk card">
        <div class="blk-h"><span class="blk-t">{t("championship.season.weatherDefault")}</span></div>
        <div class="blk-b">
          <WeatherChoiceEditor
            value={c.settings.conditions.weather}
            onchange={(w) => void edit((x) => setSeasonCondition(x.settings.conditions, "weather", w))}
          >
            {#snippet real()}<p class="note">{t("championship.cond.realEachRound")}</p>{/snippet}
          </WeatherChoiceEditor>
        </div>
      </section>
    </div>
  </div>

  <section class="blk card">
    <div class="blk-h"><span class="blk-t">{t("championship.season.conditionsDefault")}</span></div>
    <div class="blk-b">
      <ConditionsEditor
        season={c.settings.conditions}
        onchange={(key, value) => void edit((x) => setSeasonCondition(x.settings.conditions, key, value))}
      />
    </div>
  </section>

  <ChampionshipMusic championship={c} />
</div>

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
  .season {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  /* Two columns while the room allows them, one below: the width really
     available decides, not the window's (CLAUDE.md). The grid stretches both
     columns to the taller one. */
  .top {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 440px), 1fr));
    gap: 14px;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-width: 0;
  }
  .card {
    margin-bottom: 0;
  }
  /* The part of the left column that takes what the right one has over. */
  .grows {
    flex: 1;
    min-height: 0;
  }
  .note {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .acts {
    display: flex;
    gap: 6px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 14px 18px;
    align-items: flex-end;
  }
  .sliders {
    display: flex;
    flex-wrap: wrap;
    gap: 16px 28px;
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
  /* Tall enough to write a paragraph in when the columns are stacked; when
     they are side by side it stretches to the right column's height, hence no
     handle to drag. */
  textarea {
    flex: 1;
    min-height: 120px;
    resize: none;
    font: inherit;
  }
</style>
