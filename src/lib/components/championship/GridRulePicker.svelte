<script lang="ts">
  // A race's grid rule (CHAMP§8.1): the qualifying (the default, and the
  // game's own grid), the standings, reversed, the previous race's order or
  // its first N reversed, fixed or drawn between two bounds (DISC§10.2), a
  // draw, each car's second best qualifying lap (DISC§14.3), a knockout
  // (DISC§9.4) — and, in a
  // round, the result of one given earlier session, its first N reversed
  // (DISC§14.2), a heat or the final of the heats (DISC§14.4) — a heat
  // against a second group, a share of the heats' best, the repechage, the
  // final of two prefinals (DISC§18) —, the grid of an earlier heat reversed
  // or the round's points reversed (DISC§16.1).
  import { t } from "$lib/i18n/index.svelte";
  import type { GridRule } from "$lib/championship/championship";
  import { GRID_KEYS, GRID_TYPES, ROUND_GRID_TYPES } from "$lib/championship/labels";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let {
    rule,
    inheritLabel = null,
    sessions = [],
    onchange,
  }: {
    /** `null`: the season's rule, inherited. */
    rule: GridRule | null;
    /** Offered as the first choice when the rule can be inherited. */
    inheritLabel?: string | null;
    /** The earlier sessions of the round a grid may be the result of, by
     * rank; none at the season's level. */
    sessions?: { rank: number; label: string; race: boolean }[];
    onchange: (rule: GridRule | null) => void;
  } = $props();

  /** A heat's grid reversed reads an earlier race only (DISC§16.1). */
  const races = $derived(sessions.filter((s) => s.race));
  const offered = $derived(rule?.type === "reverse_grid_of" ? races : sessions);

  function pick(raw: string) {
    if (raw === "") return onchange(null);
    const type = raw as GridRule["type"];
    if (type === "reverse_top_of_previous_race") onchange({ type, n: 8 });
    else if (type === "reverse_drawn_top_of_previous_race") onchange({ type, min: 4, max: 6 });
    else if (type === "two_stage_qualifying" || type === "qualifying_after_top") onchange({ type, top: 16 });
    else if (type === "knockout") onchange({ type, last: 10 });
    else if (type === "fixed") onchange({ type, entry_ids: [] });
    else if (type === "session_result") onchange({ type, session: sessions.at(-1)?.rank ?? 0 });
    else if (type === "reverse_grid_of") onchange({ type, session: races.at(-1)?.rank ?? 0 });
    else if (type === "reverse_top_of_session") onchange({ type, session: sessions.at(-1)?.rank ?? 0, n: 10 });
    else if (type === "heat") onchange({ type, heat: 1, of: 2 });
    else if (type === "heats_final") onchange({ type, qualified: 20 });
    else if (type === "repechage") onchange({ type, qualified: 10 });
    else if (type === "prefinals_final") onchange({ type, qualified: 10, repechage: 4 });
    else onchange({ type } as GridRule);
  }

  /** A second group still among the `of` groups, else none. */
  const againstWithin = (against: number | null | undefined, of: number) => (against && against <= of ? against : null);
</script>

<div class="rule">
  <select class="input" value={rule?.type ?? ""} onchange={(e) => pick(e.currentTarget.value)}>
    {#if inheritLabel}<option value="">{inheritLabel}</option>{/if}
    {#each GRID_TYPES as type (type)}
      <option value={type}>{t(GRID_KEYS[type])}</option>
    {/each}
    {#each ROUND_GRID_TYPES as type (type)}
      {@const readsRaces = type === "reverse_grid_of" || type === "reverse_round_points"}
      {#if (readsRaces ? races.length : sessions.length) || rule?.type === type}<option value={type}
          >{t(GRID_KEYS[type])}</option
        >{/if}
    {/each}
  </select>
  {#if rule?.type === "session_result" || rule?.type === "reverse_top_of_session" || rule?.type === "reverse_grid_of"}
    {@const r = rule}
    <select class="input" value={String(r.session)} onchange={(e) => onchange({ ...r, session: Number(e.currentTarget.value) })}>
      {#each offered as s (s.rank)}<option value={String(s.rank)}>{s.label}</option>{/each}
    </select>
  {/if}
  {#if rule?.type === "two_stage_qualifying" || rule?.type === "qualifying_after_top"}
    {@const type = rule.type}
    <NumberStepper
      value={rule.top}
      min={1}
      max={40}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ type, top: n })}
    />
  {/if}
  {#if rule?.type === "knockout"}
    <NumberStepper
      value={rule.last}
      min={1}
      max={40}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ type: "knockout", last: n })}
    />
  {/if}
  {#if rule?.type === "reverse_top_of_previous_race"}
    <NumberStepper
      value={rule.n}
      min={1}
      max={40}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ type: "reverse_top_of_previous_race", n })}
    />
  {/if}
  {#if rule?.type === "reverse_top_of_session"}
    {@const r = rule}
    <NumberStepper value={r.n} min={1} max={40} variant="compact" width={60} onchange={(n: number) => onchange({ ...r, n })} />
  {/if}
  {#if rule?.type === "heat"}
    {@const r = rule}
    <NumberStepper
      value={r.heat}
      min={1}
      max={r.of}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ ...r, heat: n })}
    />
    <span class="to">{t("championship.grid.heatOf")}</span>
    <NumberStepper
      value={r.of}
      min={2}
      max={6}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ ...r, of: n, heat: Math.min(r.heat, n), against: againstWithin(r.against, n) })}
    />
    <span class="to">{t("championship.grid.heatAgainst")}</span>
    <NumberStepper
      value={r.against ?? 0}
      min={0}
      max={r.of}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ ...r, against: n > 0 && n !== r.heat ? n : null })}
    />
  {/if}
  {#if rule?.type === "heats_final" || rule?.type === "repechage" || rule?.type === "prefinals_final"}
    {@const r = rule}
    <NumberStepper
      value={r.qualified}
      min={1}
      max={40}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ ...r, qualified: n })}
    />
  {/if}
  {#if rule?.type === "heats_final"}
    {@const r = rule}
    <span class="to">{t("championship.grid.heatPart")}</span>
    <NumberStepper
      value={r.part?.heat ?? 0}
      min={0}
      max={r.part?.of ?? 2}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ ...r, part: n > 0 ? { heat: n, of: r.part?.of ?? 2 } : null })}
    />
    {#if r.part}
      {@const part = r.part}
      <span class="to">{t("championship.grid.heatOf")}</span>
      <NumberStepper
        value={part.of}
        min={2}
        max={6}
        variant="compact"
        width={60}
        onchange={(n: number) => onchange({ ...r, part: { of: n, heat: Math.min(part.heat, n) } })}
      />
    {/if}
  {/if}
  {#if (rule?.type === "heats_final" && !rule.part) || rule?.type === "prefinals_final"}
    {@const r = rule}
    <span class="to">{t("championship.grid.withRepechage")}</span>
    <NumberStepper
      value={r.repechage ?? 0}
      min={0}
      max={20}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ ...r, repechage: n })}
    />
  {/if}
  {#if rule?.type === "reverse_drawn_top_of_previous_race"}
    {@const r = rule}
    <NumberStepper
      value={r.min}
      min={1}
      max={40}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ ...r, min: n, max: Math.max(n, r.max) })}
    />
    <span class="to">–</span>
    <NumberStepper
      value={r.max}
      min={1}
      max={40}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ ...r, max: n, min: Math.min(n, r.min) })}
    />
  {/if}
</div>

<style>
  .rule {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .to {
    color: var(--muted);
  }
</style>
