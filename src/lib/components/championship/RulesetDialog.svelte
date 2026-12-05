<script lang="ts">
  // The rulesets (CHAMP§9.1): the built-in ones read as they are, the user's
  // own editable. A built-in one is never changed — it is copied, then the
  // copy is edited, so a correction of the shipped table still reaches the
  // seasons that use it.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { deleteRuleset, listRulesets, saveRuleset, type Ruleset } from "$lib/championship/championship";
  import { rulesetName } from "$lib/championship/labels";
  import Modal from "$lib/components/ui/Modal.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let { current, onpick, onclose }: { current: string; onpick: (id: string) => void; onclose: () => void } = $props();

  let rulesets = $state<Ruleset[]>([]);
  let selected = $state<string>("");
  let error = $state<string | null>(null);
  let pointsText = $state("");
  let sprintText = $state("");

  onMount(async () => {
    await load();
    selected = current;
  });

  async function load() {
    try {
      rulesets = await listRulesets();
    } catch (e) {
      error = errorText(e);
    }
  }

  const chosen = $derived(rulesets.find((r) => r.id === selected) ?? null);
  const nameOf = rulesetName;

  $effect(() => {
    pointsText = chosen?.points.join(", ") ?? "";
    sprintText = chosen?.sprint_points.join(", ") ?? "";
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

  async function persist(r: Ruleset) {
    try {
      const saved = await saveRuleset(r);
      await load();
      selected = saved.id;
    } catch (e) {
      error = errorText(e);
    }
  }

  function copy() {
    if (!chosen) return;
    void persist({ ...$state.snapshot(chosen), id: "", name: t("championship.ruleset.copyOf", { name: nameOf(chosen) }), builtin: false });
  }

  function update(change: (r: Ruleset) => void) {
    if (!chosen || chosen.builtin) return;
    const r = structuredClone($state.snapshot(chosen));
    change(r);
    void persist(r);
  }

  async function remove() {
    if (!chosen || chosen.builtin) return;
    try {
      await deleteRuleset(chosen.id);
      await load();
      selected = current;
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<Modal title={t("championship.ruleset.title")} {onclose} width="620px">
  {#if error}<p class="errbox">{error}</p>{/if}
  <div class="pick">
    <select class="input" bind:value={selected}>
      {#each rulesets as r (r.id)}
        <option value={r.id}>{nameOf(r)}</option>
      {/each}
    </select>
    <button class="btn" type="button" disabled={!chosen} onclick={copy}>{t("championship.ruleset.copy")}</button>
    {#if chosen && !chosen.builtin}
      <button class="btn btn-ghost" type="button" onclick={() => void remove()}>{t("championship.ruleset.delete")}</button>
    {/if}
  </div>
  {#if chosen}
    {@const locked = chosen.builtin}
    {#if locked}<p class="note">{t("championship.ruleset.builtinNote")}</p>{/if}
    <div class="form">
      {#if !locked}
        <label class="row">
          <span class="lbl">{t("championship.ruleset.name")}</span>
          <input class="input" value={chosen.name} onchange={(e) => update((r) => (r.name = e.currentTarget.value))} />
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
              value={chosen[key]}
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
            value={chosen.team.best_per_session ?? 0}
            min={0}
            max={10}
            emptyValue={0}
            disabled={locked}
            onchange={(n: number) => update((r) => (r.team.best_per_session = n > 0 ? n : null))}
          />
        </div>
      </div>
    </div>
  {/if}
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.close")}</button>
    <button class="btn btn-primary" type="button" disabled={!chosen} onclick={() => chosen && onpick(chosen.id)}>
      {t("championship.ruleset.use")}
    </button>
  {/snippet}
</Modal>

<style>
  .pick {
    display: flex;
    gap: 8px;
    margin-bottom: 12px;
  }
  .pick select {
    flex: 1;
  }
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
