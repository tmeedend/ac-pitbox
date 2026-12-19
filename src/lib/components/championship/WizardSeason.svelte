<script lang="ts">
  // The wizard's Season step (CHAMP§14.1bis): the frieze of the discipline's
  // seasons, the chips of the chosen era, and the chosen ruleset's sheet.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Calendar from "@lucide/svelte/icons/calendar";
  import { t } from "$lib/i18n/index.svelte";
  import type { Ruleset } from "$lib/championship/championship";
  import {
    JUDGED_KEYS,
    UNJUDGED_KEYS,
    bonusOf,
    categoryName,
    eraTextKey,
    optionalText,
    realCalendarLabel,
    retainedText,
    rulesetName,
    seasonNoteKey,
    shortRulesetName,
    shortVariantName,
    teamScoringText,
    type JudgedRule,
  } from "$lib/championship/labels";
  import { bandPick, friezeLayout, seasonAt, seasonBands, type SeasonBand } from "$lib/championship/wizard";

  let {
    rulesets,
    mine,
    rulesetId,
    onpick,
  }: {
    /** The discipline's rulesets, or the user's own. */
    rulesets: Ruleset[];
    /** The user's own rulesets: no frieze. */
    mine: boolean;
    rulesetId: string;
    onpick: (id: string) => void;
  } = $props();

  let fullSheet = $state(false);
  let showSources = $state(false);

  const ruleset = $derived(rulesets.find((r) => r.id === rulesetId) ?? null);
  const isReal = (id: string) => !!rulesets.find((r) => r.id === id)?.real;
  // The frieze (CHAMP§14.1bis): one row of bands in compressed time, the
  // eras then today's rulesets, each with its short name, its years and its
  // real seasons written under it, on a single line of labels.
  const bands = $derived(seasonBands(rulesets));
  const layout = $derived(friezeLayout(bands));
  const chosenBand = $derived(
    bands.find((b) => b.whole === rulesetId || b.today.includes(rulesetId) || b.seasons.some((s) => s.id === rulesetId)) ??
      null,
  );
  const isToday = $derived(!mine && !!chosenBand?.today.length);
  const discipline = $derived(rulesets[0]?.discipline ?? "");
  // An era's texts are shipped keys, written era by era: none, no box.
  const eraKey = (b: SeasonBand) => `eras.${discipline}.${b.key}`;
  function bandName(b: SeasonBand): string | null {
    if (b.today.length) return t("championship.wizard.today.name");
    return optionalText(`${eraKey(b)}.title`) ?? shortVariantName(discipline, b.key);
  }
  function bandYears(b: SeasonBand): string {
    if (b.today.length) return t("championship.wizard.today.noYear");
    return b.from === b.to ? String(b.from) : `${b.from}–${b.to}`;
  }
  const realCount = (b: SeasonBand) => b.seasons.filter((x) => isReal(x.id)).length;
  const era = $derived.by(() => {
    if (!chosenBand) return null;
    const k = eraKey(chosenBand);
    const story = optionalText(`${k}.story`);
    if (!story) return null;
    return {
      title: bandName(chosenBand),
      story,
      cars: optionalText(`${k}.cars`),
      different: optionalText(`${k}.different`),
    };
  });
  const judged = $derived(ruleset ? (Object.keys(JUDGED_KEYS) as JudgedRule[]).filter((k) => ruleset!.judged[k]) : []);
</script>

{#if bands.length && !mine}
  <div class="legend">
    <span><i class="dot"></i>{t("championship.wizard.legend.season")}</span>
    <span class="realmark"><Calendar size={12} />{t("championship.wizard.legend.real")}</span>
    <span><i class="whole"></i>{t("championship.wizard.legend.whole")}</span>
    {#if bands.some((b) => b.today.length)}<span><i class="todaymark"></i>{t("championship.wizard.legend.today")}</span>{/if}
  </div>
  <div class="frieze">
    {#each bands as b, i (b.whole ?? b.key)}
      {@const slot = layout.slots[i]}
      {@const name = bandName(b)}
      {@const years = bandYears(b)}
      {@const n = realCount(b)}
      <button
        class="band"
        class:on={chosenBand === b}
        class:whole={!!b.whole}
        class:today={b.today.length > 0}
        type="button"
        style:left="{slot.left}%"
        style:width="{slot.width}%"
        aria-label={[name, years].filter(Boolean).join(" · ")}
        onclick={() => {
          const id = bandPick(b, isReal);
          if (id) onpick(id);
        }}
      >
        {#each b.seasons as x (x.id)}
          <span class="mark" class:on={x.id === rulesetId} style:left="{seasonAt(b, x.year)}%">
            {#if isReal(x.id)}<Calendar size={11} />{:else}<i></i>{/if}
          </span>
        {/each}
      </button>
      <div class="under" style:left="{slot.left}%" style:width="{slot.width}%">
        {#if name}<span class="bname" title={name}>{name}</span>{/if}
        <span class="mono" title={years}>{years}</span>
        {#if b.today.length}
          <span>{b.today.length === 1 ? t("championship.wizard.today.one") : t("championship.wizard.today.count", { count: b.today.length })}</span>
        {:else if n}
          <span class="realn">{t("championship.wizard.realCount", { count: n })}</span>
        {/if}
      </div>
    {/each}
    {#each layout.breaks as x (x.left)}
      <div class="brk" style:left="{x.left}%" style:width="{x.width}%">
        <span class="dots" aria-hidden="true">· · ·</span>
        <span class="mono">{t("championship.wizard.breakYears", { count: x.years })}</span>
      </div>
    {/each}
  </div>
  {#if era}
    <div class="era">
      {#if era.title}<div class="lbl-sub">{era.title}</div>{/if}
      <p>{era.story}</p>
      {#if era.cars}<p><span class="lbl-key">{t("championship.wizard.eraCars")}</span> {era.cars}</p>{/if}
      {#if era.different}<p><span class="lbl-key">{t("championship.wizard.eraDifferent")}</span> {era.different}</p>{/if}
    </div>
  {/if}
{/if}
{#if mine || chosenBand?.seasons.length || chosenBand?.today.length}
  <!-- A period with real seasons in it keeps a chip of its own, before them. -->
  {@const ids = chosenBand?.today.length
    ? chosenBand.today
    : [...(chosenBand?.whole ? [chosenBand.whole] : []), ...(chosenBand?.seasons.map((x) => x.id) ?? [])]}
  <div class="chips">
    {#each mine ? rulesets : ids.map((id) => rulesets.find((r) => r.id === id)!) as r (r.id)}
      <button class="chip" class:on={r.id === rulesetId} type="button" onclick={() => onpick(r.id)}>
        {#if r.real}<Calendar size={12} />{/if}
        {r.season ?? (r.years && !mine ? `${r.years[0]}–${r.years[1]}` : mine ? rulesetName(r) : shortRulesetName(r))}
      </button>
    {/each}
  </div>
{/if}
{#if ruleset}
  {@const era = eraTextKey(ruleset)}
  {@const note = seasonNoteKey(ruleset)}
  <div class="sheet">
    <div class="sname">
      {rulesetName(ruleset)}
      {#if realCalendarLabel(ruleset)}<span class="pill">{realCalendarLabel(ruleset)}</span>{/if}
    </div>
    {#if isToday}<p>{t("championship.wizard.today.inspired")}</p>{/if}
    {#if era}<p>{t(era)}</p>{/if}
    {#if note}<p>{t(note)}</p>{/if}
    {#if ruleset.season != null && !ruleset.real?.calendar.length}<p class="quiet">{t("championship.wizard.sheetNoRealCalendar")}</p>{/if}
    {#if isToday}<p class="quiet">{t("championship.wizard.today.noCalendar")}</p>{/if}
    <dl>
      <dt>{t("disciplines.sheet.points")}</dt>
      <dd class="mono">{ruleset.points.join(" · ")}</dd>
      {#if bonusOf(ruleset, "pole") || bonusOf(ruleset, "fastest_lap")}
        <dt>{t("championship.wizard.bonuses")}</dt>
        <dd>{t("disciplines.sheet.raceBonus", { pole: bonusOf(ruleset, "pole"), fastestLap: bonusOf(ruleset, "fastest_lap") })}</dd>
      {/if}
      {#if ruleset.categories.length}
        <dt>{t("championship.wizard.categories")}</dt>
        <dd>{ruleset.categories.map(categoryName).join(" · ")}</dd>
      {/if}
      <dt>{t("disciplines.sheet.teams")}</dt>
      <dd>{teamScoringText(ruleset)}</dd>
      {#if judged.length}
        <dt>{t("disciplines.sheet.judged")}</dt>
        <dd>{judged.map((k) => t(JUDGED_KEYS[k])).join(" · ")}</dd>
      {/if}
      {#if fullSheet}
        <dt>{t("disciplines.sheet.retained")}</dt>
        <dd>{retainedText(ruleset.retained)}</dd>
        {#if ruleset.unjudged.length}
          <dt>{t("disciplines.sheet.unjudged")}</dt>
          <dd>{ruleset.unjudged.map((u) => t(UNJUDGED_KEYS[u] ?? u)).join(" · ")}</dd>
        {/if}
        {#if ruleset.sources.length}
          <dt>{t("disciplines.sheet.sources")}</dt>
          <dd class="sources">
            {#if showSources}
              {#each ruleset.sources as src (src)}<button class="link" type="button" onclick={() => void openUrl(src)}>{src}</button>{/each}
            {:else}
              <button class="link" type="button" onclick={() => (showSources = true)}>{t("championship.wizard.showSources", { count: ruleset.sources.length })}</button>
            {/if}
          </dd>
        {/if}
      {/if}
    </dl>
    {#if !fullSheet}
      <button class="link" type="button" onclick={() => (fullSheet = true)}>{t("championship.wizard.fullSheet")}</button>
    {/if}
  </div>
{/if}

<style>
  /* One row: the bands, then one line of labels under them (CHAMP§14.1bis). */
  .frieze {
    position: relative;
    height: 72px;
    margin: 4px 0 6px;
  }
  .band {
    position: absolute;
    top: 0;
    height: 22px;
    border: 1px solid var(--line);
    border-radius: 11px;
    background: var(--raised);
    cursor: pointer;
    padding: 0;
  }
  .band.whole {
    background: var(--line);
  }
  .band.today {
    border-style: dashed;
    background: transparent;
  }
  .band.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .brk {
    position: absolute;
    top: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    color: var(--faint);
    font-size: 11px;
    white-space: nowrap;
    pointer-events: none;
  }
  .brk .dots {
    height: 22px;
    line-height: 22px;
    letter-spacing: 2px;
  }
  .brk .mono {
    margin-top: 4px;
  }
  .mark {
    position: absolute;
    top: 50%;
    transform: translate(-50%, -50%);
    display: grid;
    place-items: center;
    color: var(--rosso-bright);
  }
  .mark i {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--muted);
  }
  .mark.on i {
    width: 8px;
    height: 8px;
    background: var(--rosso);
  }
  .mark.on {
    filter: drop-shadow(0 0 2px var(--rosso));
  }
  /* A label never leaves its band's width: labels never run into each other. */
  .under {
    position: absolute;
    top: 26px;
    display: flex;
    flex-direction: column;
    padding-right: 6px;
    box-sizing: border-box;
    font-size: 11px;
    color: var(--muted);
    white-space: nowrap;
    line-height: 1.3;
  }
  .under > span {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .bname {
    color: var(--txt2);
  }
  .realn {
    color: var(--rosso-bright);
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    color: var(--faint);
    font-size: 11px;
  }
  .legend span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .legend .dot {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--muted);
  }
  .legend .realmark {
    color: var(--rosso-bright);
  }
  .legend .whole {
    width: 18px;
    height: 8px;
    border-radius: 4px;
    background: var(--line);
  }
  .legend .todaymark {
    width: 18px;
    height: 8px;
    border-radius: 4px;
    border: 1px dashed var(--line);
  }
  .era {
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 10px 12px;
    background: var(--panel);
  }
  .era p {
    margin: 6px 0 0;
    color: var(--txt2);
  }
  .quiet {
    color: var(--muted);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--card);
    color: var(--txt);
    cursor: pointer;
  }
  .chip.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .sheet {
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 10px 12px;
    background: var(--panel);
  }
  .sheet p {
    color: var(--txt2);
    margin: 6px 0;
  }
  .sname {
    font-weight: 600;
  }
  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 4px 12px;
    margin: 8px 0;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
  }
  .sources {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    color: var(--blue);
    cursor: pointer;
    text-align: left;
  }
</style>
