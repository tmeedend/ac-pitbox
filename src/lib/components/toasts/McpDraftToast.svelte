<script lang="ts">
  // A championship proposed by an AI assistant (MCP§5), in the notification
  // stack: the draft is written, the user decides what becomes of it. Sent by
  // the connector's façade whenever a draft is created or rewritten, whatever
  // screen is open. A saved grid proposed (MCP§9) is said the same way; it is
  // found in the session screen's list of grids.
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import Toast from "./Toast.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { refreshChampionships } from "$lib/championship/state.svelte";
  import { openInSection } from "$lib/shell/nav.svelte";
  import type { DraftArrived } from "$lib/mcp/connector";

  let arrivals = $state<DraftArrived[]>([]);
  const last = $derived(arrivals.at(-1) ?? null);
  /** Grids proposed (MCP§9): said, found on the session screen's grid list. */
  let grids = $state<{ name: string; client: string }[]>([]);

  onMount(() => {
    const stop = listen<DraftArrived>("mcp://draft", (e) => {
      arrivals = [...arrivals.filter((a) => a.id !== e.payload.id), e.payload];
      void refreshChampionships();
    });
    const stopGrids = listen<{ name: string; client: string }>("mcp://grid", (e) => {
      grids = [...grids.filter((g) => g.name !== e.payload.name), e.payload];
    });
    return () => {
      void stop.then((unlisten) => unlisten());
      void stopGrids.then((unlisten) => unlisten());
    };
  });

  async function open() {
    if (!last) return;
    const id = last.id;
    arrivals = [];
    await openInSection("championships", id);
  }
</script>

{#if last}
  <Toast title={t("mcp.draftArrived", { client: last.client })} onclose={() => (arrivals = [])}>
    {#if arrivals.length > 1}
      <p class="more">{t("mcp.draftsArrived", { count: arrivals.length })}</p>
    {/if}
    {#snippet actions()}
      <button class="btn-ghost" type="button" onclick={open}>{t("mcp.open")}</button>
    {/snippet}
  </Toast>
{/if}

{#if grids.length}
  <Toast title={t("mcp.gridArrived", { client: grids.at(-1)!.client })} onclose={() => (grids = [])}>
    <p class="more">{grids.map((g) => g.name).join(", ")}</p>
  </Toast>
{/if}

<style>
  .more {
    font-size: 12px;
    color: var(--txt2);
  }
</style>
