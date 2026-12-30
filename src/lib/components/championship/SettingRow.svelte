<script lang="ts">
  // One setting of a season on a line (CHAMP§14.2): its name, its value in
  // words, where it comes from, then what changes it — a control of its own in
  // the line (a switch, a button), else its editor opened under the line.
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Frozen from "./Frozen.svelte";

  let {
    label,
    value,
    note,
    control,
    editor,
    reason = null,
  }: {
    label: string;
    value: string;
    note?: Snippet;
    control?: Snippet;
    editor?: Snippet;
    /** Why the editor cannot be opened, a frozen setting (CHAMP§3.2). */
    reason?: string | null;
  } = $props();

  let open = $state(false);
</script>

<div class="row">
  <span class="name">{label}</span>
  <span class="value">
    {value}
    {#if note}<span class="note">{@render note()}</span>{/if}
  </span>
  <span class="act">
    {#if control}{@render control()}{/if}
    {#if editor}
      <Frozen {reason} align="right">
        <button class="btn" type="button" aria-expanded={open} disabled={!!reason} onclick={() => (open = !open)}>
          {open ? t("common.close") : t("championship.settings.change")}
        </button>
      </Frozen>
    {/if}
  </span>
</div>
{#if editor && open && !reason}
  <div class="editor">{@render editor()}</div>
{/if}

<style>
  .row {
    display: grid;
    grid-template-columns: minmax(0, 200px) minmax(170px, 1fr) auto;
    gap: 20px;
    align-items: center;
    min-height: 34px;
    padding: 9px 0;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
  }
  .name {
    color: var(--muted);
  }
  .value {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  /* Each mention on its own line: « frozen » and « advised by » never run on. */
  .note {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 12px;
    color: var(--muted);
  }
  /* Several buttons wrap: they must not squeeze the value to nothing. */
  .act {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    align-items: center;
    gap: 8px;
  }
  .editor {
    padding: 12px 0 14px;
    border-bottom: 1px solid var(--line);
  }
  @container (max-width: 560px) {
    .row {
      grid-template-columns: minmax(0, 1fr) auto;
      gap: 4px 12px;
    }
    .name {
      grid-column: 1 / -1;
    }
  }
</style>
