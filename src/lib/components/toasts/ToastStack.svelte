<script lang="ts">
  // Bottom-right notification stack. Everything transient the app has to say
  // goes here, one column, most recent nearest the corner.
  //
  // It exists because two `position: fixed` cards pinned to the same corner do
  // not stack, they overlap: a second import used to hide the first import's
  // report completely, with no way of getting it back. Position lives here and
  // nowhere else, so a new kind of notification can never re-create that.
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { clearableCount, clearAll } from "./Toast.svelte";
  /** `lift`: CSS px the column rises by, above the YouTube mini-player in
   * its corner (§16.11) — a card of its own, which cannot join the column. */
  const { children, lift = 0 }: { children: Snippet; lift?: number } = $props();
</script>

<div class="stack" style:bottom="{22 + lift}px">
  <!-- Top of the column, farthest from the corner: only worth it from two. -->
  {#if clearableCount() > 1}
    <button class="btn clear" type="button" onclick={clearAll}>{t("toast.clearAll")}</button>
  {/if}
  {@render children()}
</div>

<style>
  .stack {
    position: fixed;
    right: 22px;
    /* `bottom`: inline, 22px plus the lift. */
    z-index: 80;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 10px;
    /* The column is only as wide and tall as its content, but the gaps
       between two toasts still belong to it — and they sit over the screen
       below. Each toast takes its own events back. */
    pointer-events: none;
  }
  .stack > :global(*) {
    pointer-events: auto;
  }
  .clear {
    font-size: 11px;
  }
</style>
