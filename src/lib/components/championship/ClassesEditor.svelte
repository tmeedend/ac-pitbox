<script lang="ts">
  // A ruleset's classes (DISC§4.4, CHAMP§7.3): the car classes, the driver
  // categories and their AI bands, and whether the overall table is kept.
  import { t } from "$lib/i18n/index.svelte";
  import type { Ruleset } from "$lib/championship/championship";
  import { DEFAULT_CATEGORIES, isMulticlass, words } from "$lib/championship/classes";
  import { categoryName } from "$lib/championship/labels";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";

  let { ruleset, update }: { ruleset: Ruleset; update: (change: (r: Ruleset) => void) => void } = $props();
  const on = $derived(isMulticlass(ruleset));
</script>

<div class="blk-sub sub">
  <Switch
    {on}
    label={t("championship.classes.title")}
    onclick={() =>
      update((r) => {
        r.car_classes = [];
        r.categories = on ? [] : structuredClone(DEFAULT_CATEGORIES);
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
        onchange={(ev) => update((r) => (r.car_classes[i].id = ev.currentTarget.value.trim()))}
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
      <button class="link" type="button" title={t("common.remove")} onclick={() => update((r) => r.car_classes.splice(i, 1))}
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
      <button class="link" type="button" title={t("common.remove")} onclick={() => update((r) => r.categories.splice(i, 1))}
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
  .id {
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
