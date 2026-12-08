<script lang="ts">
  // Points given to the order of a race at shares of it: an event's points on
  // the way (DISC§4.5), a ruleset's stages (DISC§4.8).
  import { t } from "$lib/i18n/index.svelte";
  import type { Intermediate } from "$lib/championship/championship";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let {
    steps,
    edit,
    scale,
    addLabel,
  }: {
    steps: Intermediate[];
    /** Changes the list where it lives in the ruleset. */
    edit: (change: (steps: Intermediate[]) => void) => void;
    scale: (text: string) => number[];
    addLabel: string;
  } = $props();
</script>

{#each steps as step, j (j)}
  <div class="line">
    <span class="lbl">{t("championship.event.atShare")}</span>
    <NumberStepper
      value={Math.round(step.at_share * 100)}
      min={1}
      max={99}
      variant="compact"
      width={64}
      onchange={(n: number) => edit((s) => (s[j].at_share = n / 100))}
    />
    <input
      class="input mono grow"
      value={step.points.join(", ")}
      onchange={(e) => {
        const points = scale(e.currentTarget.value);
        edit((s) => (s[j].points = points));
      }}
    />
    <button class="link" type="button" title={t("common.remove")} onclick={() => edit((s) => s.splice(j, 1))}>✕</button>
  </div>
{/each}
<button class="btn add" type="button" onclick={() => edit((s) => s.push({ at_share: 0.5, points: [] }))}>
  + {addLabel}
</button>

<style>
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .grow {
    flex: 1;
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
