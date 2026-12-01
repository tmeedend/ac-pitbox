<script lang="ts">
  // "Corrections to review" in the notification stack (§6.6): an update, a
  // reimport or a rule change made a mod say something else than when the
  // user corrected it. The mods are named, each opening its fiche, where the
  // answers are. Read again on every library change.
  //
  // Closing hides it until the list changes: a correction still to review is
  // shown again at the next start, and on the fiche meanwhile.
  import Toast from "./Toast.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { libraryVersion } from "$lib/library/libraryVersion.svelte";
  import { corrections, refreshCorrections } from "$lib/detail/correctionsState.svelte";
  import { openInSection } from "$lib/shell/nav.svelte";

  $effect(() => {
    void libraryVersion();
    void refreshCorrections();
  });

  /** How many mods are named before "and N more". */
  const SHOWN = 5;

  const mods = $derived.by(() => {
    const seen = new Map<string, { id: string; name: string; kind: "Car" | "Track" }>();
    for (const r of corrections.list) seen.set(r.mod_id, { id: r.mod_id, name: r.name, kind: r.kind });
    return [...seen.values()];
  });
  const key = $derived(corrections.list.map((r) => `${r.mod_id}:${r.field}`).join("|"));
  let closed = $state<string | null>(null);
</script>

{#if mods.length && closed !== key}
  <Toast tone="warn" title={t("corrections.toastTitle", { count: corrections.list.length })} onclose={() => (closed = key)}>
    {#each mods.slice(0, SHOWN) as m (m.id)}
      <button class="mod" type="button" onclick={() => void openInSection(m.kind === "Car" ? "cars" : "tracks", m.id)}>
        {m.name}
      </button>
    {/each}
    {#if mods.length > SHOWN}<div class="more">{t("corrections.more", { count: mods.length - SHOWN })}</div>{/if}
  </Toast>
{/if}

<style>
  .mod {
    display: block;
    padding: 2px 0;
    background: none;
    border: none;
    color: var(--txt2);
    font-size: 12px;
    text-align: left;
    text-decoration: underline;
    cursor: pointer;
  }
  .mod:hover {
    color: var(--txt);
  }
  .more {
    font-size: 11px;
    color: var(--muted);
  }
</style>
