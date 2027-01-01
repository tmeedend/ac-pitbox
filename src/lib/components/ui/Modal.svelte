<script lang="ts">
  // A modal dialog's frame: the dimmed backdrop, the red-bordered panel, its
  // title, a scrolling body and a footer of buttons. It knows nothing of what
  // it holds. In the footer, the way out comes first and what goes ahead last
  // (SPEC §6). Escape closes it, unless `onclose` is left out — a dialog that
  // must not be dismissed (an import running) simply does not pass one.
  //
  // The other dialogs keep their own frame, each for a reason that would show
  // on screen if they took this one: a ✕ in the header and a list that
  // scrolls under a fixed input (`NamedListDialog`), a layer above every
  // other dialog and a body laid out by its children (`ControllerSetup`), a
  // focus trap and filters in the header (`OpponentPicker`), no header at all
  // (`SteamPrompt`, the fork question of `RulesEditor`, which has no red
  // accent by rule), its own title size (`BulkImport`). Bringing them here is
  // a visual decision, one at a time.
  import type { Snippet } from "svelte";
  import { trapFocus as trap } from "$lib/shell/trapFocus";

  interface Props {
    title: string;
    onclose?: () => void;
    /** CSS width of the panel. */
    width?: string;
    /** The keyboard's focus and the gamepad's cursor stay inside while it is
     * open. The windows of the car and track sheets do; the others are to be
     * tried one by one (SPEC §7.4bis). */
    trapFocus?: boolean;
    /** Held at the top of the window instead of centred: for a content that
     * grows and shrinks under the pointer. */
    top?: boolean;
    children: Snippet;
    footer?: Snippet;
  }
  let { title, onclose, width = "520px", trapFocus = false, top = false, children, footer }: Props = $props();

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Escape" && onclose) onclose();
  }
</script>

<svelte:window {onkeydown} />

<div class="backdrop" class:top>
  <div
    class="modal"
    role="dialog"
    aria-modal="true"
    aria-label={title}
    style:width
    data-gp-overlay={trapFocus ? "" : undefined}
    {@attach trapFocus && trap}
  >
    <header><h2>{title}</h2></header>
    <div class="body">{@render children()}</div>
    {#if footer}<footer>{@render footer()}</footer>{/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 60%);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 100;
  }
  /* Its top edge stands where the tallest window's would, centred. */
  .backdrop.top {
    align-items: flex-start;
    padding-top: calc(7.5 * var(--vh));
  }
  .modal {
    max-width: calc(92 * var(--vw));
    max-height: calc(85 * var(--vh));
    display: flex;
    flex-direction: column;
    background: var(--panel);
    border: 1px solid var(--rosso);
  }
  header {
    padding: 12px 16px;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    font-size: 13px;
    letter-spacing: 0.5px;
    text-transform: uppercase;
    color: var(--txt2);
  }
  .body {
    overflow-y: auto;
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 16px;
    border-top: 1px solid var(--line);
  }
</style>
