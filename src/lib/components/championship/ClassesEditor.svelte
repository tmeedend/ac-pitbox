<script lang="ts">
  // A ruleset's classes (DISC§4.4, CHAMP§7.3): the car classes, the driver
  // categories and their AI bands, and whether the overall table is kept.
  import { t } from "$lib/i18n/index.svelte";
  import type { Ruleset } from "$lib/championship/championship";
  import { DEFAULT_CATEGORIES, isMulticlass, words } from "$lib/championship/classes";
  import { renameTable } from "$lib/championship/edit";
  import { categoryName } from "$lib/championship/labels";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";

  let { ruleset, update }: { ruleset: Ruleset; update: (change: (r: Ruleset) => void) => void } = $props();
  const on = $derived(isMulticlass(ruleset));
  /** The tables that may keep their own retained results (DISC§4.1). */
  const tables = $derived([
    ...ruleset.car_classes.filter((k) => k.id).map((k) => ({ id: k.id, name: k.id })),
    ...ruleset.categories.map((k) => ({ id: k.id, name: categoryName(k) })),
  ]);

  /** A table's own retained results: its `n` best of a real season of
   * `of` rounds; none, those of the season. */
  function retain(id: string, n: number, of: number) {
    update((r) => {
      const all = { ...r.retained_by_table };
      if (n > 0) all[id] = { kind: "best", n, of: Math.max(of, n) };
      else delete all[id];
      r.retained_by_table = all;
    });
  }
</script>

<div class="blk-sub sub">
  <Switch
    {on}
    label={t("championship.classes.title")}
    onclick={() =>
      update((r) => {
        r.car_classes = [];
        r.categories = on ? [] : structuredClone(DEFAULT_CATEGORIES);
        r.retained_by_table = {};
        r.back_of_grid = null;
      })}
  />
  {t("championship.classes.title")}
</div>

{#if on}
  <div class="lbl">{t("championship.classes.carClasses")}</div>
  {#each ruleset.car_classes as k, i (i)}
    <div class="line">
      <input
        class="input mono id"
        value={k.id}
        placeholder={t("championship.classes.id")}
        onchange={(ev) => {
          const id = ev.currentTarget.value.trim();
          update((r) => {
            renameTable(r, r.car_classes[i].id, id || null);
            r.car_classes[i].id = id;
          });
        }}
      />
      <input
        class="input"
        value={k.tags.join(", ")}
        placeholder={t("championship.classes.tags")}
        title={t("championship.classes.tags")}
        onchange={(ev) => update((r) => (r.car_classes[i].tags = words(ev.currentTarget.value)))}
      />
      <input
        class="input"
        value={k.families.join(", ")}
        placeholder={t("championship.classes.families")}
        title={t("championship.classes.families")}
        onchange={(ev) => update((r) => (r.car_classes[i].families = words(ev.currentTarget.value)))}
      />
      <button class="link" type="button" title={t("common.remove")} onclick={() => update((r) => renameTable(r, r.car_classes.splice(i, 1)[0].id, null))}
        >✕</button
      >
    </div>
  {/each}
  <button class="btn add" type="button" onclick={() => update((r) => r.car_classes.push({ id: "", tags: [], families: [] }))}>
    + {t("championship.classes.addCarClass")}
  </button>

  <div class="lbl">{t("championship.classes.categories")}</div>
  {#each ruleset.categories as k, i (i)}
    <div class="line">
      <input
        class="input"
        value={categoryName(k)}
        onchange={(ev) => update((r) => (r.categories[i].name = ev.currentTarget.value.trim() || undefined))}
      />
      <span class="band" title={t("championship.classes.band")}>
        <NumberStepper
          value={k.ai_level[0]}
          min={40}
          max={100}
          variant="compact"
          width={64}
          onchange={(n: number) => update((r) => (r.categories[i].ai_level[0] = n))}
        />
        –
        <NumberStepper
          value={k.ai_level[1]}
          min={40}
          max={100}
          variant="compact"
          width={64}
          onchange={(n: number) => update((r) => (r.categories[i].ai_level[1] = n))}
        />
      </span>
      <button class="link" type="button" title={t("common.remove")} onclick={() => update((r) => renameTable(r, r.categories.splice(i, 1)[0].id, null))}
        >✕</button
      >
    </div>
  {/each}
  <button
    class="btn add"
    type="button"
    onclick={() => update((r) => r.categories.push({ id: `cat${r.categories.length + 1}`, ai_level: [80, 85] }))}
  >
    + {t("championship.classes.addCategory")}
  </button>

  <div class="sub">
    <Switch
      on={ruleset.overall_classification}
      label={t("championship.classes.overall")}
      onclick={() => update((r) => (r.overall_classification = !r.overall_classification))}
    />
    {t("championship.classes.overall")}
  </div>

  <label class="line">
    <span class="lbl">{t("disciplines.sheet.backOfGrid")}</span>
    <select
      class="input"
      value={ruleset.back_of_grid ?? ""}
      onchange={(ev) => {
        const id = ev.currentTarget.value;
        update((r) => (r.back_of_grid = id || null));
      }}
    >
      <option value="">{t("championship.classes.noCategory")}</option>
      {#each ruleset.categories as k (k.id)}<option value={k.id}>{categoryName(k)}</option>{/each}
    </select>
  </label>

  <div class="lbl">{t("championship.classes.retained")}</div>
  {#each tables as table (table.id)}
    {@const own = ruleset.retained_by_table?.[table.id]}
    {@const best = own?.kind === "best" ? own : null}
    <div class="line">
      <span class="name">{table.name}</span>
      <span class="lbl">{t("championship.classes.retainedBest")}</span>
      <NumberStepper
        value={best?.n ?? 0}
        min={0}
        max={50}
        variant="compact"
        width={64}
        emptyValue={0}
        onchange={(n: number) => retain(table.id, n, best?.of ?? n)}
      />
      {#if best}
        <span class="lbl">{t("championship.classes.retainedOf")}</span>
        <NumberStepper
          value={best.of}
          min={best.n}
          max={50}
          variant="compact"
          width={64}
          onchange={(n: number) => retain(table.id, best.n, n)}
        />
      {/if}
    </div>
  {/each}
{/if}

<style>
  .sub {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .id,
  .name {
    width: 90px;
  }
  .band {
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--muted);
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
