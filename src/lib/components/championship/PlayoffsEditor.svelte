<script lang="ts">
  // A ruleset's final phase (DISC§4.9), written for the real calendar: who
  // qualifies after the regular season, the points they restart from, the
  // cuts that follow and the final among those still in.
  import { t } from "$lib/i18n/index.svelte";
  import type { PlayoffReset, Playoffs, Ruleset } from "$lib/championship/championship";
  import { NEW_PLAYOFFS } from "$lib/championship/edit";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";

  let {
    ruleset,
    update,
    scale,
  }: { ruleset: Ruleset; update: (change: (r: Ruleset) => void) => void; scale: (text: string) => number[] } = $props();

  /** Changes the final phase, which the switch has made present. */
  function edit(change: (p: Playoffs) => void) {
    update((r) => change(r.playoffs!));
  }
</script>

{#snippet number(label: string, value: number, max: number, onchange: (n: number) => void)}
  <div class="num">
    <span class="lbl">{label}</span>
    <NumberStepper {value} min={0} {max} {onchange} />
  </div>
{/snippet}

{#snippet resetFields(reset: PlayoffReset, set: (change: (r: PlayoffReset) => void) => void)}
  <div class="nums">
    {@render number(t("championship.playoffs.base"), reset.base, 10000, (n) => set((r) => (r.base = n)))}
    {@render number(t("championship.playoffs.perWin"), reset.per_win, 100, (n) => set((r) => (r.per_win = n)))}
    {@render number(t("championship.playoffs.perStageWin"), reset.per_stage_win, 100, (n) =>
      set((r) => (r.per_stage_win = n)),
    )}
  </div>
  <label class="row">
    <span class="lbl">{t("championship.playoffs.byPlace")}</span>
    <input
      class="input mono"
      value={reset.by_place.join(", ")}
      onchange={(e) => {
        const list = scale(e.currentTarget.value);
        set((r) => (r.by_place = list));
      }}
    />
  </label>
{/snippet}

<div class="blk-sub sub">
  <Switch
    on={ruleset.playoffs != null}
    label={t("disciplines.sheet.playoffs")}
    onclick={() => update((r) => (r.playoffs = r.playoffs ? null : structuredClone(NEW_PLAYOFFS)))}
  />
  {t("disciplines.sheet.playoffs")}
</div>
{#if ruleset.playoffs}
  {@const p = ruleset.playoffs}
  <div class="nums">
    {@render number(t("championship.playoffs.rounds"), p.rounds, 100, (n) => edit((q) => (q.rounds = n)))}
    {@render number(t("championship.playoffs.regularRounds"), p.regular_rounds, p.rounds, (n) =>
      edit((q) => (q.regular_rounds = n)),
    )}
    {@render number(t("championship.playoffs.qualified"), p.qualified, 100, (n) => edit((q) => (q.qualified = n)))}
    <div class="num">
      <span class="lbl">{t("championship.playoffs.within")}</span>
      <NumberStepper
        value={p.within_points ?? 0}
        min={0}
        max={10000}
        emptyValue={0}
        onchange={(n: number) => edit((q) => (q.within_points = n || null))}
      />
    </div>
    <div class="num">
      <span class="lbl">{t("championship.playoffs.wildcards")}</span>
      <NumberStepper
        value={p.wildcards?.count ?? 0}
        min={0}
        max={20}
        emptyValue={0}
        onchange={(n: number) =>
          edit((q) => (q.wildcards = n ? { count: n, from: q.wildcards?.from ?? 1, to: q.wildcards?.to ?? 20 } : null))}
      />
    </div>
    {#if p.wildcards}
      {@const w = p.wildcards}
      {@render number(t("championship.playoffs.wildcardsFrom"), w.from, w.to, (n) => edit((q) => (q.wildcards!.from = n)))}
      {@render number(t("championship.playoffs.wildcardsTo"), w.to, 100, (n) => edit((q) => (q.wildcards!.to = n)))}
    {/if}
  </div>
  <div class="sw">
    <Switch
      on={p.winners_first}
      label={t("championship.playoffs.winnersFirst")}
      onclick={() => edit((q) => (q.winners_first = !q.winners_first))}
    />
    {t("championship.playoffs.winnersFirst")}
  </div>
  <div class="lbl">{t("championship.playoffs.reset")}</div>
  {@render resetFields(p.reset, (change) => edit((q) => change(q.reset)))}

  {#each p.cuts as cut, i (i)}
    <div class="cut">
      <div class="line">
        <span class="lbl">{t("championship.playoffs.part", { n: i + 1 })}</span>
        <button class="link" type="button" title={t("common.remove")} onclick={() => edit((q) => q.cuts.splice(i, 1))}
          >✕</button
        >
      </div>
      <div class="nums">
        {@render number(t("championship.playoffs.races"), cut.races, 50, (n) => edit((q) => (q.cuts[i].races = n)))}
        {@render number(t("championship.playoffs.keep"), cut.keep, 100, (n) => edit((q) => (q.cuts[i].keep = n)))}
      </div>
      {@render resetFields(cut.reset, (change) => edit((q) => change(q.cuts[i].reset)))}
    </div>
  {/each}
  <button
    class="btn add"
    type="button"
    onclick={() =>
      edit((q) => q.cuts.push({ races: 3, keep: 0, reset: { base: 0, per_win: 0, per_stage_win: 0, by_place: [] } }))}
  >
    + {t("championship.playoffs.addPart")}
  </button>
  <div class="switches">
    <span class="sw">
      <Switch
        on={p.win_advances}
        label={t("championship.playoffs.winAdvances")}
        onclick={() => edit((q) => (q.win_advances = !q.win_advances))}
      />
      {t("championship.playoffs.winAdvances")}
    </span>
    <span class="sw">
      <Switch
        on={p.final_race}
        label={t("championship.playoffs.final")}
        onclick={() => edit((q) => (q.final_race = !q.final_race))}
      />
      {t("championship.playoffs.final")}
    </span>
  </div>
{/if}

<style>
  .sub {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
  }
  .nums {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    gap: 12px;
  }
  .num,
  .row {
    display: flex;
    flex-direction: column;
  }
  .switches {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .sw,
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .cut {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-left: 10px;
    border-left: 2px solid var(--line);
  }
  .add {
    align-self: flex-start;
  }
  .link {
    background: none;
    border: none;
    color: var(--muted);
    cursor: pointer;
  }
</style>
