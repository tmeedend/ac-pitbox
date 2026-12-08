<script lang="ts">
  // A ruleset's events (DISC§4.5): a scale of their own for some races of the
  // season, which a round chooses, and the points given on the way.
  import { t } from "$lib/i18n/index.svelte";
  import type { Ruleset } from "$lib/championship/championship";
  import { newId } from "$lib/championship/edit";
  import { eventName } from "$lib/championship/labels";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import SharesEditor from "./SharesEditor.svelte";

  let {
    ruleset,
    update,
    scale,
  }: { ruleset: Ruleset; update: (change: (r: Ruleset) => void) => void; scale: (text: string) => number[] } = $props();
</script>

<div class="blk-sub">{t("championship.event.events")}</div>
{#each ruleset.events as ev, i (ev.id)}
  <div class="event">
    <div class="line">
      <input
        class="input"
        value={ev.name ?? ""}
        placeholder={eventName({ ...ev, name: undefined })}
        onchange={(e) => update((r) => (r.events[i].name = e.currentTarget.value.trim() || undefined))}
      />
      <span class="lbl">{t("championship.event.raceMinutes")}</span>
      <NumberStepper
        value={ev.race_minutes ?? 0}
        min={0}
        max={1440}
        variant="compact"
        width={72}
        emptyValue={0}
        onchange={(n: number) => update((r) => (r.events[i].race_minutes = n || null))}
      />
      <button class="link" type="button" title={t("common.remove")} onclick={() => update((r) => r.events.splice(i, 1))}
        >✕</button
      >
    </div>
    <label class="row">
      <span class="lbl">{t("championship.ruleset.points")}</span>
      <input
        class="input mono"
        value={ev.points.join(", ")}
        placeholder={ruleset.points.join(", ")}
        onchange={(e) => update((r) => (r.events[i].points = scale(e.currentTarget.value)))}
      />
    </label>
    <SharesEditor
      steps={ev.intermediate}
      edit={(change) => update((r) => change(r.events[i].intermediate))}
      {scale}
      addLabel={t("championship.event.addIntermediate")}
    />
  </div>
{/each}
<button
  class="btn add"
  type="button"
  onclick={() =>
    update((r) => r.events.push({ id: newId("ev"), race_minutes: null, points: [], intermediate: [] }))}
>
  + {t("championship.event.add")}
</button>

<style>
  .event {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-left: 10px;
    border-left: 2px solid var(--line);
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .row {
    display: flex;
    flex-direction: column;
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
