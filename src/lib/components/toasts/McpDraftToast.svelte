<script lang="ts">
  // A championship proposed by an AI assistant (MCP§5), in the notification
  // stack: the draft is written, the user decides what becomes of it. Sent by
  // the connector's façade whenever a draft is created or rewritten, whatever
  // screen is open. A saved grid or session proposed (MCP§9) is said the same
  // way; it is found in the session screen's lists. So is a weather plan,
  // found in the plan picker.
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import Toast from "./Toast.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { refreshChampionships } from "$lib/championship/state.svelte";
  import { openInSection, requestSection } from "$lib/shell/nav.svelte";
  import { bumpLibraryVersion } from "$lib/library/libraryVersion.svelte";
  import type { DraftArrived } from "$lib/mcp/connector";

  const ARRIVED = {
    grid: "mcp.gridArrived",
    session: "mcp.sessionArrived",
    plan: "mcp.planArrived",
    classification: "mcp.classificationArrived",
  } as const;

  let arrivals = $state<DraftArrived[]>([]);
  const last = $derived(arrivals.at(-1) ?? null);
  /** Grids, sessions and weather plans proposed (MCP§9): said, found in
   * the session screen. */
  let saved = $state<{ what: "grid" | "session" | "plan" | "classification"; name: string; client: string }[]>([]);

  /** Descriptions translated since the toast was last closed: an assistant
   * sends them batch after batch, one notification counts them all. */
  let translated = $state(0);

  onMount(() => {
    const stopTranslated = listen<{ count: number }>("mcp://translated", (e) => {
      translated += e.payload.count;
      bumpLibraryVersion();
    });
    const stop = listen<DraftArrived>("mcp://draft", (e) => {
      arrivals = [...arrivals.filter((a) => a.id !== e.payload.id), e.payload];
      void refreshChampionships();
    });
    const stopSaved = listen<{ what: "grid" | "session" | "plan" | "classification"; name: string; client: string }>("mcp://saved", (e) => {
      saved = [...saved.filter((s) => s.what !== e.payload.what || s.name !== e.payload.name), e.payload];
    });
    return () => {
      void stop.then((unlisten) => unlisten());
      void stopSaved.then((unlisten) => unlisten());
      void stopTranslated.then((unlisten) => unlisten());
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

{#if saved.length}
  {@const latest = saved.at(-1)!}
  <!-- Passed only when there is a button: a toast with actions is one "Clear
       all" leaves alone (`Toast.svelte`). -->
  {#snippet openRules()}
    <button
      class="btn-ghost"
      type="button"
      onclick={() => {
        saved = [];
        void requestSection("rules");
      }}>{t("mcp.open")}</button
    >
  {/snippet}
  <Toast
    title={t(ARRIVED[latest.what], { client: latest.client })}
    onclose={() => (saved = [])}
    actions={latest.what === "classification" ? openRules : undefined}
  >
    {#if latest.what !== "classification"}
      <p class="more">{saved.map((s) => s.name).join(", ")}</p>
    {/if}
  </Toast>
{/if}

{#if translated}
  <Toast title={t("mcp.translationsArrived", { count: translated })} onclose={() => (translated = 0)} />
{/if}

<style>
  .more {
    font-size: 12px;
    color: var(--txt2);
  }
</style>
