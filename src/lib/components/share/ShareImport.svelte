<script lang="ts">
  // Importing a `.pitbox` (PITBOX§7), dropped anywhere or chosen by a button:
  // the library archive goes to its own dialog (EXPORT§7.3); a file of items
  // shows what it holds and what it needs, then what became of each item.
  // Nothing is written before « Import », and an import never replaces
  // anything (PITBOX§6), so the dialog needs no choice but that one.
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { FEATURE_CHAMPIONSHIPS } from "$lib/features";
  import { refreshChampionships } from "$lib/championship/state.svelte";
  import { pendingPitbox } from "$lib/share/pending.svelte";
  import {
    importPitbox,
    openPitbox,
    requiredMods,
    type ItemKind,
    type Landed,
    type Opened,
    type Outcome,
  } from "$lib/share/share";
  import Modal from "$lib/components/ui/Modal.svelte";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import ImportDialog from "$lib/components/workshop/ImportDialog.svelte";

  const KIND_KEYS: Record<ItemKind, string> = {
    championship: "share.kind.championship",
    ruleset: "share.kind.ruleset",
    weather_plan: "share.kind.weatherPlan",
    unknown: "share.kind.unknown",
  };
  const OUTCOME_KEYS: Record<Outcome, string> = {
    added: "share.outcome.added",
    already_here: "share.outcome.alreadyHere",
    copied: "share.outcome.copied",
  };

  let opened = $state<Opened | null>(null);
  let error = $state<string | null>(null);
  let running = $state(false);
  let landed = $state<Landed[] | null>(null);

  $effect(() => {
    const path = pendingPitbox.path;
    opened = null;
    error = null;
    landed = null;
    if (!path) return;
    openPitbox(path)
      .then((o) => {
        if (pendingPitbox.path === path) opened = o;
      })
      .catch((e) => (error = errorText(e)));
  });

  const items = $derived(opened?.container === "items" ? opened : null);
  /** Championships are held back in a shipped build: a file of them does
   * not land in a base where nothing would show it. */
  const hidden = $derived(
    !FEATURE_CHAMPIONSHIPS && (items?.manifest.items ?? []).some((i) => i.kind !== "weather_plan"),
  );
  const refusal = $derived(items?.refusal ? errorText(items.refusal) : hidden ? t("share.unavailable") : null);
  const needs = $derived(items ? requiredMods(items.manifest) : { cars: 0, tracks: 0 });

  function close() {
    pendingPitbox.path = null;
  }

  async function run() {
    const path = pendingPitbox.path;
    if (!path) return;
    running = true;
    error = null;
    try {
      landed = await importPitbox(path);
      pendingPitbox.imports++;
      await refreshChampionships();
    } catch (e) {
      error = errorText(e);
    } finally {
      running = false;
    }
  }
</script>

{#if pendingPitbox.path && opened?.container === "library"}
  <ImportDialog path={pendingPitbox.path} onclose={close} />
{:else if pendingPitbox.path}
  <Modal title={t("share.importTitle")} onclose={running ? undefined : close}>
    {#if error}<p class="errbox">{error}</p>{/if}
    {#if landed}
      <ul class="items">
        {#each landed as l (l.kind + l.id)}
          <li>
            <span class="name">{l.name}</span>
            <span class="meta mono">{t(KIND_KEYS[l.kind])} · {t(OUTCOME_KEYS[l.outcome])}</span>
          </li>
        {/each}
      </ul>
    {:else if refusal}
      <p class="errbox">{refusal}</p>
    {:else if items}
      <ul class="items">
        {#each items.manifest.items as i (i.kind + i.id)}
          <li>
            <span class="name">{i.name}</span>
            <span class="meta mono">{t(KIND_KEYS[i.kind])}</span>
          </li>
        {/each}
      </ul>
      {#if needs.cars + needs.tracks > 0}
        <p class="quiet">{t("share.requires", { cars: needs.cars, tracks: needs.tracks })}</p>
      {/if}
    {:else if !error}
      <LoadingState />
    {/if}
    {#snippet footer()}
      {#if landed || refusal || error}
        <button class="btn" type="button" onclick={close}>{t("common.close")}</button>
      {:else}
        <button class="btn" type="button" disabled={running} onclick={close}>{t("common.cancel")}</button>
        <button class="btn btn-primary" type="button" disabled={!items || running} onclick={() => void run()}>
          {running ? t("share.importing") : t("share.import")}
        </button>
      {/if}
    {/snippet}
  </Modal>
{/if}

<style>
  .items {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .items li {
    display: flex;
    justify-content: space-between;
    gap: 12px;
  }
  .meta {
    color: var(--muted);
    font-size: 12px;
  }
  .quiet {
    color: var(--muted);
    margin: 12px 0 0;
  }
</style>
