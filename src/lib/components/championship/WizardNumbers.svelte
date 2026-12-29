<script lang="ts">
  // The field's numbers in the creation wizard (CHAMP§14.1bis): one per class,
  // or one per driver category with the size of a team, and their bars.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { t } from "$lib/i18n/index.svelte";
  import { carClassName, categoryName, optionalText } from "$lib/championship/labels";
  import { webSearchUrl } from "$lib/online/outside";
  import { teamChunks } from "$lib/championship/wizard";
  import type { CarClass, RealClassField, Ruleset } from "$lib/championship/championship";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  interface Props {
    ruleset: Ruleset | null;
    /** The classes of a per-class field; empty for a single one. */
    classRows: CarClass[];
    classes: Record<string, RealClassField>;
    /** The category whose cars are in teams; null: every car. */
    teamed: string | null;
    inTeams: boolean;
    playerCategory: string | null;
    playerClass: string | undefined;
    /** Each installed car's class. */
    classOf: Record<string, string>;
    classColor: (id: string) => string;
    counts: Record<string, number>;
    perTeam: number;
  }
  let {
    ruleset,
    classRows,
    classes,
    teamed,
    inTeams,
    playerCategory,
    playerClass,
    classOf,
    classColor,
    counts = $bindable(),
    perTeam = $bindable(),
  }: Props = $props();

  const total = $derived(Object.values(counts).reduce((a, b) => a + b, 0));
  // Each class's bars, grouped by team (CHAMP§14.1bis).
  const classBars = $derived(
    Object.fromEntries(
      classRows.map((k) => {
        const c = classes[k.id];
        const ids = Array.from({ length: Math.min(counts[k.id], c.teams * c.cars_per_team) }, (_, i) => String(i));
        const chunks = !inTeams ? [] : teamChunks(ids, null, c.cars_per_team || 1).map((x) => x.length);
        return [k.id, { chunks, alone: counts[k.id] - chunks.reduce((a, b) => a + b, 0), size: c.cars_per_team || 1 }];
      }),
    ),
  );
  const bars = $derived.by(() => {
    const teamedCount = teamed === null ? total : (counts[teamed] ?? 0);
    const ids = Array.from({ length: teamedCount }, (_, i) => String(i));
    const chunks = !inTeams ? [] : teamChunks(ids, null, perTeam).map((c) => c.length);
    return { chunks, alone: total - chunks.reduce((a, b) => a + b, 0) };
  });
  const installedIn = (classId: string) => Object.values(classOf).filter((k) => k === classId).length;
</script>

{#if classRows.length}
  <div class="classes">
    {#each classRows as c (c.id)}
      {@const about = optionalText(`championship.classAbout.${c.id}`)}
      {@const cb = classBars[c.id]}
      {@const has = installedIn(c.id)}
      <div class="crow">
        <div>
          <div class="cname"><i class="sw" style:background={classColor(c.id)}></i><b>{carClassName(c)}</b></div>
          {#if about}<div class="quiet small">{about}</div>{/if}
        </div>
        <div class="cbody">
          <div class="cline">
            <NumberStepper value={counts[c.id]} min={playerClass === c.id ? 1 : 0} max={60} onchange={(v) => (counts[c.id] = v)} />
            <div class="bars" aria-hidden="true">
              {#each cb.chunks as n, i (i)}<span class="tgroup">{#each Array(n) as _, j (j)}<i style:background={classColor(c.id)}></i>{/each}</span>{/each}
              {#if cb.alone > 0}<span class="tgroup">{#each Array(cb.alone) as _, j (j)}<i class="lone" style:background={classColor(c.id)}></i>{/each}</span>{/if}
            </div>
          </div>
          {#if has}
            <div class="quiet small">
              {t("championship.wizard.classInstalled", { count: has })} · {t("championship.wizard.classShape", { teams: cb.chunks.length, size: cb.size, alone: cb.alone })}
            </div>
          {:else}
            <div class="nocar small">
              {t("championship.wizard.noClassCar", { name: carClassName(c) })}
              <button class="link" type="button" onclick={() => void openUrl(webSearchUrl(carClassName(c))).catch((e) => console.error("openUrl", e))}>
                {t("championship.wizard.searchClass", { name: carClassName(c) })}
              </button>
            </div>
          {/if}
        </div>
      </div>
    {/each}
    <p class="quiet small">{t("championship.wizard.barsLegend")}</p>
  </div>
{/if}
<div class="counts">
  {#each classRows.length ? [] : Object.keys(counts) as k (k)}
    {@const cat = ruleset?.categories.find((x) => x.id === k)}
    <label class="count">
      <span class="lbl">{cat ? categoryName(cat) : k ? categoryName({ id: k }) : t("championship.wizard.carsLabel")}</span>
      <NumberStepper value={counts[k]} min={k === playerCategory || !cat ? 1 : 0} max={40} onchange={(v) => (counts[k] = v)} />
    </label>
  {/each}
  {#if inTeams && !classRows.length}
    <label class="count">
      <span class="lbl">{t("championship.wizard.perTeam")}</span>
      <NumberStepper value={perTeam} min={1} max={6} onchange={(v) => (perTeam = v)} />
    </label>
  {/if}
</div>
{#if !classRows.length}<div class="bars" aria-hidden="true">
  {#each bars.chunks as n, i (i)}<span class="tgroup">{#each Array(n) as _, j (j)}<i></i>{/each}</span>{/each}
  {#if bars.alone}<span class="tgroup alone">{#each Array(bars.alone) as _, j (j)}<i></i>{/each}</span>{/if}
</div>{/if}

<style>
  .counts {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
  }
  .count {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .bars {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .tgroup {
    display: flex;
    gap: 2px;
  }
  .tgroup i {
    width: 8px;
    height: 22px;
    border-radius: 2px;
    background: var(--txt2);
  }
  .tgroup.alone i {
    background: var(--muted);
  }
  .classes {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .crow {
    display: grid;
    grid-template-columns: 200px minmax(0, 1fr);
    gap: 14px;
    padding: 8px 0;
    border-bottom: 1px solid var(--line);
  }
  .cname {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .cbody {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .cline {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .quiet {
    color: var(--muted);
    margin: 0;
  }
  .small {
    font-size: 12px;
  }
  .sw {
    width: 10px;
    height: 10px;
    border-radius: 2px;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    color: var(--blue);
    cursor: pointer;
    text-align: left;
  }
  .nocar {
    color: var(--yellow);
  }
  .tgroup i.lone {
    opacity: 0.5;
  }
</style>
