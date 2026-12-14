<script lang="ts">
  // The corrections an AI assistant filed for the user to answer (MCP§9, lot
  // 5.2), at the head of the Sorting tabs: one block per batch, each line with
  // its measured effect, accepted or ignored one by one - or all at once. A
  // batch that was acted on can be undone in one click.
  //
  // The line says WHAT changes and for how many mods; how it works is not on
  // screen (CLAUDE.md): the buttons and the counts are enough.
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { t } from "$lib/i18n/index.svelte";
  import { batchTotals, type ProposalLine } from "$lib/workshop/proposals";
  import {
    acceptLines,
    cancelBatch,
    closeBatch,
    ignoreLines,
    loadProposals,
    proposals,
  } from "$lib/workshop/proposals.svelte";

  onMount(() => {
    void loadProposals();
    // A batch filed while the screen is open (the notification's twin).
    const stop = listen<{ what: string }>("mcp://saved", (e) => {
      if (e.payload.what === "classification") void loadProposals();
    });
    return () => void stop.then((unlisten) => unlisten());
  });

  /** A shipped family is named by the interface; the user's own, by its id. */
  const familyName = (id: string) => {
    const n = t(`families.${id}`);
    return n === `families.${id}` ? id : n;
  };
  const effectText = (n: number) => (n === 1 ? t("rules.effectOne") : t("rules.effect", { count: n }));

  /** What a line does, in the data's own words. */
  function what(l: ProposalLine): string {
    switch (l.type) {
      case "brand_alias":
      case "country_alias":
        return `${l.from} → ${l.to}`;
      case "family_tag":
        return `#${l.tag} → ${familyName(l.family ?? "")}`;
      case "name_rule":
        return `${l.name_contains} → ${(l.add ?? []).join(" ")}`;
      case "new_family":
        return `${l.name} ← ${(l.tags ?? []).map((x) => `#${x}`).join(" ")}`;
      default: {
        const parts = [proposals.view.names[l.mod_id ?? ""] ?? l.mod_id ?? ""];
        const fix: string[] = [];
        if (l.brand) fix.push(t("proposals.fixBrand", { value: l.brand }));
        if (l.country) fix.push(t("proposals.fixCountry", { value: l.country }));
        if (l.year != null) fix.push(t("proposals.fixYear", { value: l.year }));
        if (l.family) fix.push(t("proposals.fixFamily", { value: familyName(l.family) }));
        if (l.add_categories?.length) fix.push(t("proposals.fixAdd", { list: l.add_categories.join(", ") }));
        if (l.remove_categories?.length) fix.push(t("proposals.fixRemove", { list: l.remove_categories.join(", ") }));
        return `${parts[0]}: ${fix.join(" · ")}`;
      }
    }
  }

  /** The families a car of the line enters or leaves, said beside it. */
  const moves = (l: ProposalLine) => [
    ...l.effect.enters.map((f) => t("proposals.enters", { family: familyName(f) })),
    ...l.effect.leaves.map((f) => t("proposals.leaves", { family: familyName(f) })),
  ];
</script>

{#each proposals.view.batches as b (b.id)}
  {@const totals = batchTotals(b)}
  <div class="banner">
    <div class="head">
      <span class="title">⚑ {t("proposals.title", { client: b.proposed_by, count: b.lines.length })}</span>
      {#if totals.pending}
        <span class="n">{t("proposals.reclassified", { count: totals.mods })}</span>
      {/if}
      <span class="acts">
        {#if totals.pending}
          <button type="button" class="btn" disabled={proposals.busy} onclick={() => void acceptLines(b.id)}>
            {t("proposals.acceptAll")}
          </button>
          <button
            type="button"
            class="btn"
            disabled={proposals.busy}
            onclick={() => void ignoreLines(b.id, b.lines.filter((l) => l.status === "pending").map((l) => l.id))}
          >
            {t("proposals.ignoreAll")}
          </button>
        {/if}
        {#if totals.accepted}
          <button type="button" class="btn" disabled={proposals.busy} onclick={() => void cancelBatch(b.id)}>
            {t("proposals.cancelBatch")}
          </button>
        {/if}
        <button type="button" class="x" title={t("proposals.close")} onclick={() => void closeBatch(b.id)}>×</button>
      </span>
    </div>
    {#if proposals.error}<div class="err">{proposals.error}</div>{/if}
    <ul>
      {#each b.lines as l (l.id)}
        <li class:done={l.status !== "pending"}>
          <span class="kind">{t(`proposals.type.${l.type}`)}</span>
          <span class="label">
            <span class="mono">{what(l)}</span>
            {#each moves(l) as m (m)}<span class="move">{m}</span>{/each}
          </span>
          <span class="effect">{effectText(l.effect.mods)}</span>
          {#if l.status === "pending"}
            <button type="button" class="btn mini" disabled={proposals.busy} onclick={() => void acceptLines(b.id, [l.id])}>
              {t("proposals.accept")}
            </button>
            <button type="button" class="btn mini" disabled={proposals.busy} onclick={() => void ignoreLines(b.id, [l.id])}>
              {t("proposals.ignore")}
            </button>
          {:else}
            <span class="state">{t(l.status === "accepted" ? "proposals.accepted" : "proposals.ignored")}</span>
          {/if}
        </li>
      {/each}
    </ul>
  </div>
{/each}

<style>
  /* The same surface as the catalogue report beside it (REGLES§6.2): a
     proposal is news to read, not a warning. */
  .banner {
    background: var(--panel2);
    border: 1px solid var(--line);
    border-left: 2px solid var(--orange);
    padding: 8px 12px;
    margin-bottom: 14px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }
  .title {
    font-size: 12.5px;
    color: var(--txt);
  }
  .n {
    font-size: 11.5px;
    color: var(--muted);
  }
  .acts {
    margin-left: auto;
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .x {
    width: 20px;
    height: 20px;
    background: none;
    color: var(--muted2);
  }
  .x:hover {
    color: var(--txt);
  }
  .err {
    margin-top: 6px;
    font-size: 11.5px;
    color: var(--rosso-bright);
  }
  ul {
    list-style: none;
    margin: 8px 0 0;
    padding: 0;
    max-height: calc(40 * var(--vh));
    overflow-y: auto;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    color: var(--txt2);
    min-height: 26px;
  }
  li.done {
    opacity: 0.55;
  }
  .kind {
    min-width: 80px;
    color: var(--muted);
  }
  .label {
    flex: 1;
    min-width: 0;
    display: flex;
    gap: 10px;
    align-items: baseline;
    flex-wrap: wrap;
  }
  .move {
    font-size: 11.5px;
    color: var(--orange);
  }
  .effect {
    font-family: var(--mono);
    font-size: 11.5px;
    min-width: 56px;
    text-align: right;
  }
  .state {
    font-size: 11.5px;
    color: var(--muted);
    min-width: 120px;
    text-align: right;
  }
  .mini {
    padding: 2px 8px;
    font-size: 11px;
  }
</style>
