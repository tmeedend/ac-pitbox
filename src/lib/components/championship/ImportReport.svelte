<script lang="ts">
  // What a `.champ` import found (CHAMP§11.8): the rounds whose track is
  // missing, the cars absent, the two files' disagreements, the
  // nationalities not resolved. Nothing was corrected: the draft is there,
  // to be settled before it goes active.
  import { t } from "$lib/i18n/index.svelte";
  import type { Imported } from "$lib/championship/championship";
  import { roundTag } from "$lib/championship/edit";
  import Modal from "$lib/components/ui/Modal.svelte";

  let { imported, onclose, onopen }: { imported: Imported; onclose: () => void; onopen: () => void } = $props();

  const r = $derived(imported.report);
  const clean = $derived(
    r.tracks_missing.length === 0 &&
      r.cars_missing.length === 0 &&
      r.discrepancies.length === 0 &&
      r.nationalities_unresolved.length === 0 &&
      r.weather_unknown.length === 0 &&
      !r.round_counts &&
      !r.no_sidecar,
  );
</script>

<Modal title={t("championship.import.title", { name: imported.name })} {onclose} width="560px">
  <p class="lead">{t("championship.import.draft")}</p>
  {#if clean}
    <p class="ok">{t("championship.import.clean")}</p>
  {/if}
  {#if r.no_sidecar}
    <p class="warnbox">{t("championship.import.noSidecar")}</p>
  {/if}
  {#if r.round_counts}
    <p class="warnbox">
      {t("championship.import.roundCounts", { champ: r.round_counts[0], sidecar: r.round_counts[1] })}
    </p>
  {/if}
  {#if r.tracks_missing.length}
    <div class="lbl section">{t("championship.import.tracksMissing", { count: r.tracks_missing.length })}</div>
    <ul>
      {#each r.tracks_missing as m (m.round)}<li><span class="mono">{roundTag(m.round)}</span> {m.value}</li>{/each}
    </ul>
  {/if}
  {#if r.cars_missing.length}
    <div class="lbl section">{t("championship.import.carsMissing", { count: r.cars_missing.length })}</div>
    <ul>
      {#each r.cars_missing as car (car)}<li class="mono">{car}</li>{/each}
    </ul>
  {/if}
  {#if r.discrepancies.length}
    <div class="lbl section">{t("championship.import.discrepancies", { count: r.discrepancies.length })}</div>
    <ul>
      {#each r.discrepancies as d, i (i)}
        <li>
          <span class="mono">{roundTag(d.round)}</span>
          {t("championship.import.discrepancy", { champ: d.champ, sidecar: d.sidecar })}
        </li>
      {/each}
    </ul>
  {/if}
  {#if r.weather_unknown.length}
    <div class="lbl section">{t("championship.import.weatherUnknown", { count: r.weather_unknown.length })}</div>
  {/if}
  {#if r.nationalities_unresolved.length}
    <div class="lbl section">
      {t("championship.import.nationalities", { count: r.nationalities_unresolved.length })}
    </div>
    <p class="mono quiet">{r.nationalities_unresolved.join(" · ")}</p>
  {/if}
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.close")}</button>
    <button class="btn btn-primary" type="button" onclick={onopen}>{t("championship.import.open")}</button>
  {/snippet}
</Modal>

<style>
  .lead {
    margin: 0 0 10px;
    color: var(--txt2);
    font-size: 12px;
  }
  .ok {
    color: var(--green);
    font-size: 12px;
  }
  ul {
    margin: 0 0 6px;
    padding-left: 18px;
    font-size: 12px;
    color: var(--txt2);
  }
  .quiet {
    color: var(--muted);
    font-size: 11px;
  }
  .warnbox {
    margin: 0 0 8px;
  }
</style>
