<script lang="ts">
  // Draws what `askConfirm`, `askChoice` and `notify` put on screen. Mounted
  // once, above every other window: a question may come from any of them.
  import Modal from "$lib/components/ui/Modal.svelte";
  import { currentDialog } from "$lib/shell/dialog.svelte";

  const dialog = $derived(currentDialog());

  // Caught on the way down: the window underneath listens for Escape too, and
  // would close along with the question it asked; a shortcut would act behind
  // it. Tab alone goes on, to the focus trap.
  function onkeydown(e: KeyboardEvent) {
    if (!dialog) return;
    // The Enter that opened the question, still held, must not answer it.
    if (e.key === "Enter" && e.repeat) e.preventDefault();
    if (e.key !== "Tab") e.stopPropagation();
    if (e.key !== "Escape") return;
    e.preventDefault();
    dialog.answer(null);
  }

  /** The mouse's side buttons would change the screen under the question. */
  function onmousedown(e: MouseEvent) {
    if (!dialog || (e.button !== 3 && e.button !== 4)) return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<svelte:window onkeydowncapture={onkeydown} onmousedowncapture={onmousedown} />

{#if dialog}
  <div class="host">
    {#key dialog}
      <Modal title={dialog.title} width="480px" trapFocus>
        <p>{dialog.text}</p>
        {#snippet footer()}
          {#each dialog.buttons as b, i (i)}
            {@const last = i === dialog.buttons.length - 1}
            <button
              class="btn"
              class:btn-primary={last}
              data-autofocus={last ? "" : undefined}
              type="button"
              onclick={() => dialog.answer(b.value)}>{b.label}</button
            >
          {/each}
        {/snippet}
      </Modal>
    {/key}
  </div>
{/if}

<style>
  /* Over the pickers, menus and the lightbox (300), under the title bar. */
  .host {
    position: relative;
    z-index: 400;
  }
  p {
    font-size: 12.5px;
    line-height: 1.5;
    color: var(--txt2);
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
</style>
