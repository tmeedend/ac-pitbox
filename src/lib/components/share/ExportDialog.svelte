<script lang="ts">
  // Exporting something as a `.pitbox` (PITBOX§7), the same dialog from every
  // screen: the options of the thing itself (`options`), then the mods it
  // needs, each of which can travel with it — unchecked by default, and only
  // once the sharer says he may hand them on (PITBOX§5.9). With nothing to
  // ask, it goes straight to the file dialog.
  import { onMount, untrack, type Snippet } from "svelte";
  import { save } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { fmtSize } from "$lib/format";
  import {
    PITBOX_FILTERS,
    pitboxFileName,
    shareCandidates,
    shareExport,
    type Candidate,
    type Carry,
    type ExportRequest,
  } from "$lib/share/share";
  import Modal from "$lib/components/ui/Modal.svelte";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";

  interface Props {
    request: ExportRequest;
    /** The name the file is proposed under. */
    name: string;
    options?: Snippet;
    onclose: () => void;
  }
  let { request, name, options, onclose }: Props = $props();

  const WHY: Record<Exclude<Carry, "yes">, string> = {
    protected: "share.carry.protected",
    no_files: "share.carry.noFiles",
    not_here: "share.carry.notHere",
  };

  let candidates = $state<Candidate[] | null>(null);
  let carried = $state<string[]>([]);
  let rights = $state(false);
  let busy = $state(false);
  let error = $state<string | null>(null);

  onMount(() => {
    shareCandidates(untrack(() => request))
      .then((list) => {
        candidates = list;
        if (!options && list.length === 0) void run();
      })
      .catch((e) => (error = errorText(e)));
  });

  function toggle(id: string) {
    carried = carried.includes(id) ? carried.filter((x) => x !== id) : [...carried, id];
  }

  const ready = $derived(!busy && (carried.length === 0 || rights));

  async function run() {
    const path = await save({ title: t("share.exportTitle"), defaultPath: pitboxFileName(name), filters: PITBOX_FILTERS });
    if (!path) {
      if (!options && candidates?.length === 0) onclose();
      return;
    }
    busy = true;
    error = null;
    try {
      await shareExport(request, carried, path);
      onclose();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

{#if error || options || (candidates && candidates.length > 0)}
  <Modal title={t("share.exportTitle")} onclose={busy ? undefined : onclose} width="480px">
    {#if error}<p class="errbox">{error}</p>{/if}
    {@render options?.()}
    {#if candidates === null && !error}
      <LoadingState />
    {:else if candidates && candidates.length > 0}
      <p class="lbl-sub">{t("share.carryTitle")}</p>
      <ul class="mods">
        {#each candidates as c (c.id)}
          <li>
            <label class:off={c.carry !== "yes"}>
              <input
                type="checkbox"
                checked={carried.includes(c.id)}
                disabled={c.carry !== "yes" || busy}
                onchange={() => toggle(c.id)}
              />
              <span class="name">{c.name}</span>
              <span class="meta mono">
                {c.carry === "yes" ? fmtSize(c.bytes) : t(WHY[c.carry])}
              </span>
            </label>
          </li>
        {/each}
      </ul>
      {#if carried.length > 0}
        <label class="rights">
          <input type="checkbox" checked={rights} disabled={busy} onchange={() => (rights = !rights)} />
          <span>{t("share.rights")}</span>
        </label>
      {/if}
    {/if}
    {#snippet footer()}
      <button class="btn" type="button" disabled={busy} onclick={onclose}>{t("common.cancel")}</button>
      <button class="btn btn-primary" type="button" disabled={!ready || candidates === null} onclick={() => void run()}>
        {busy ? t("share.exporting") : t("share.export")}
      </button>
    {/snippet}
  </Modal>
{/if}

<style>
  .mods {
    list-style: none;
    margin: 6px 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .mods label,
  .rights {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .mods .name {
    flex: 1;
  }
  .off {
    color: var(--muted);
  }
  .meta {
    color: var(--muted);
    font-size: 12px;
  }
  .rights {
    margin-top: 14px;
  }
</style>
