<script lang="ts">
  // The form of a ruleset (CHAMP§9.1): its name, its scales, what earns points
  // on top. Read only for a built-in one — it is copied, never changed, so a
  // correction of the shipped table still reaches the seasons that use it.
  import { t } from "$lib/i18n/index.svelte";
  import type { Ruleset } from "$lib/championship/championship";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let { ruleset, onchange }: { ruleset: Ruleset; onchange: (r: Ruleset) => void } = $props();

  const locked = $derived(ruleset.builtin);
  let pointsText = $state("");
  let sprintText = $state("");

  $effect(() => {
    pointsText = ruleset.points.join(", ");
    sprintText = ruleset.sprint_points.join(", ");
  });

  /** A scale as typed: numbers, kept in order, trailing zeros included
   * (CHAMP§9.2 — never normalised). */
  function scale(text: string): number[] {
    return text
      .split(/[\s,;·]+/)
      .filter(Boolean)
      .map((n) => Math.max(0, Math.round(Number(n))))
      .filter((n) => Number.isFinite(n));
  }

  function update(change: (r: Ruleset) => void) {
    if (locked) return;
    const r = structuredClone($state.snapshot(ruleset));
    change(r);
    onchange(r);
  }
</script>

{#if locked}<p class="note">{t("championship.ruleset.builtinNote")}</p>{/if}
<div class="form">
  {#if !locked}
    <label class="row">
      <span class="lbl">{t("championship.ruleset.name")}</span>
      <input class="input" value={ruleset.name} onchange={(e) => update((r) => (r.name = e.currentTarget.value))} />
    </label>
  {/if}
  <label class="row">
    <span class="lbl">{t("championship.ruleset.points")}</span>
    <input
      class="input mono"
      disabled={locked}
      bind:value={pointsText}
      onchange={() => update((r) => (r.points = scale(pointsText)))}
    />
  </label>
  <label class="row">
    <span class="lbl">{t("championship.ruleset.sprintPoints")}</span>
    <input
      class="input mono"
      disabled={locked}
      bind:value={sprintText}
      placeholder={t("championship.ruleset.sprintSame")}
      onchange={() => update((r) => (r.sprint_points = scale(sprintText)))}
    />
  </label>
  <div class="nums">
    {#each [{ k: "pole_points", l: t("championship.ruleset.pole") }, { k: "fastest_lap_points", l: t("championship.ruleset.fastestLap") }, { k: "participation_points", l: t("championship.ruleset.participation") }, { k: "dropped_results", l: t("championship.ruleset.dropped") }] as f (f.k)}
      {@const key = f.k as "pole_points" | "fastest_lap_points" | "participation_points" | "dropped_results"}
      <div class="num">
        <span class="lbl">{f.l}</span>
        <NumberStepper
          value={ruleset[key]}
          min={0}
          max={50}
          disabled={locked}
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
        disabled={locked}
        onchange={(n: number) => update((r) => (r.team.best_per_session = n > 0 ? n : null))}
      />
    </div>
  </div>
</div>

<style>
  .note {
    font-size: 11px;
    color: var(--muted);
    margin: 0 0 10px;
  }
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
</style>
