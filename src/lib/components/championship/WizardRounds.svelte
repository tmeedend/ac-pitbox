<script lang="ts">
  // The wizard's rounds (CHAMP§14.1bis): how many, and the planned list, each
  // round on its installed track or in place of the real one.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { webSearchUrl } from "$lib/online/outside";
  import { t } from "$lib/i18n/index.svelte";
  import type { PlannedRound } from "$lib/championship/wizard";
  import Seg from "$lib/components/ui/Seg.svelte";

  type Length = "short" | "half" | "full";
  let {
    rounds,
    lengths,
    length,
    onlength,
    realCalendar,
    gridSize,
    tooFewPlaces,
  }: {
    rounds: PlannedRound[];
    lengths: Record<Length, number>;
    length: Length;
    onlength: (l: Length) => void;
    /** The season ships its real calendar. */
    realCalendar: boolean;
    gridSize: number;
    /** A round's places, when fewer than the grid. */
    tooFewPlaces: (r: PlannedRound) => number | null;
  } = $props();

  const placed = $derived(rounds.filter((r) => r.track).length);
</script>

{#if !realCalendar}<p class="quiet">{t("championship.wizard.noRealCalendar")}</p>{/if}
<Seg
  items={(["short", "half", "full"] as const).map((k) => ({ value: k, label: t(`championship.wizard.length.${k}`, { count: lengths[k] }) }))}
  value={length}
  onselect={(v) => onlength(v as Length)}
/>
{#if placed < lengths[length]}
  <p class="warnbox">{t("championship.wizard.tracksShort", { found: placed, rounds: lengths[length] })}</p>
{/if}
{#if rounds.some((r) => tooFewPlaces(r) !== null)}
  <p class="warnbox">{t("championship.wizard.gridTooBig", { cars: gridSize })}</p>
{/if}
<ol class="rounds">
  {#each rounds as r, i (i)}
    <li>
      <span class="mono">R{i + 1}</span>
      <span class="rt">{r.track?.display_name ?? r.track?.id_interne ?? "—"}{#if r.layout} · {r.layout}{/if}</span>
      {#if r.status === "missing" && r.real}
        <span class="pill warn">{t("championship.wizard.noTrackFor", { track: r.real.track })}</span>
      {:else if r.status === "replacement" && r.real}
        <span class="pill warn">{t("championship.wizard.inPlaceOf", { track: r.real.track })}</span>
      {:else}
        <span class="pill ok">{t("championship.wizard.installed")}</span>
      {/if}
      {#if tooFewPlaces(r) !== null}
        <span class="pill warn">{t("championship.wizard.roundPlaces", { places: tooFewPlaces(r) ?? 0 })}</span>
      {/if}
      {#if r.real && r.status !== "installed"}
        <!-- No hand-kept link: a web search, as for missing content (CHAMP§5.2). -->
        <button class="btn" type="button" onclick={() => void openUrl(webSearchUrl(r.real!.track)).catch((e) => console.error("openUrl", e))}>{t("championship.missing.search")}</button>
      {/if}
      {#if r.real}<span class="mono date">{r.real.date}</span>{/if}
    </li>
  {/each}
</ol>

<style>
  .quiet {
    color: var(--muted);
    margin: 0;
  }
  .rounds {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .rounds li {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .rt {
    flex: 1;
    min-width: 0;
  }
  .pill.warn {
    color: var(--yellow);
  }
  .pill.ok {
    color: var(--green);
  }
  .date {
    color: var(--muted);
  }
</style>
