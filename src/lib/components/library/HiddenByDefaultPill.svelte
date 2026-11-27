<script lang="ts">
  // The "hidden by default" notice of a library (§7.5), at the end of the
  // filter bar: says that something is kept out without a chip saying so, and
  // leads to where it is set. Two gestures, two buttons: the label opens
  // Settings › Libraries, the eye lifts the mask for now (until clicked again
  // or the app restarts).
  import { t } from "$lib/i18n/index.svelte";
  import { nav } from "$lib/shell/nav.svelte";
  import type { ModKind } from "$lib/library/library";
  import { hiddenLifted, setHiddenLifted } from "$lib/library/hiddenByDefault.svelte";

  interface Props {
    kind: ModKind;
    /** Cards the exclusions keep out right now (whether or not lifted). */
    masked: number;
    /** What is hidden, already labelled, for the tooltip. */
    labels: string[];
  }
  let { kind, masked, labels }: Props = $props();

  const lifted = $derived(hiddenLifted(kind));
  const detail = $derived(t("library.hiddenDetail", { list: labels.join(", ") }));

  function openSettings() {
    nav.settingsTab = "libraries";
    nav.section = "settings";
  }
</script>

<span class="pill-hidden" class:lifted>
  <button type="button" class="body" title={detail} onclick={openSettings}>
    {lifted ? t("library.hiddenLifted") : t("library.hiddenCount", { count: masked })}
  </button>
  <button
    type="button"
    class="eye"
    title={lifted ? t("library.hiddenRestore") : t("library.hiddenShow")}
    aria-pressed={lifted}
    onclick={() => setHiddenLifted(kind, !lifted)}
  >
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <path d="M1 8s2.6-4.5 7-4.5S15 8 15 8s-2.6 4.5-7 4.5S1 8 1 8z" fill="none" stroke="currentColor" stroke-width="1.3" />
      <circle cx="8" cy="8" r="2" fill="currentColor" />
      {#if !lifted}<path d="M2.5 13.5l11-11" stroke="currentColor" stroke-width="1.3" />{/if}
    </svg>
  </button>
</span>

<style>
  /* A chip's height (26 px), not a control's: it is a state of the screen,
     like the chips of the bar, with a way out. Muted, never red or yellow -
     nothing is wrong. */
  .pill-hidden {
    display: inline-flex;
    align-items: stretch;
    height: 26px;
    align-self: center;
    border: 1px dashed var(--line);
    background: var(--panel2);
    font-size: 11.5px;
    white-space: nowrap;
  }
  .pill-hidden.lifted {
    border-style: solid;
  }
  button {
    background: none;
    border: 0;
    color: var(--muted);
    font: inherit;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
  }
  .body {
    padding: 0 8px;
  }
  .lifted .body {
    text-decoration: line-through;
    text-decoration-color: var(--faint2);
  }
  .eye {
    padding: 0 7px;
    border-left: 1px solid var(--line);
    color: var(--muted2);
  }
  button:hover,
  button:focus-visible {
    color: var(--txt);
  }
</style>
