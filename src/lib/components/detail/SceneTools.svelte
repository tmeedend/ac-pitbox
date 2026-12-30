<script lang="ts">
  // The controls of the scene, at its lower left (REFONTE§7.2): 3D or Image,
  // what only a 3D model has, and the engine sound. Without a 3D model there is
  // no switch: the sentence that says why takes its place.
  import { onDestroy } from "svelte";
  import Seg from "$lib/components/ui/Seg.svelte";
  import {
    preview3dPrefs,
    resetPreview3dView,
    savePreview3dPrefs,
    setPreview3dEnabled,
  } from "$lib/preview3d/preview3dPrefs.svelte";
  import { nav } from "$lib/shell/nav.svelte";
  import { cockpitSeatAvailable, interiorView, setInteriorView } from "$lib/detail/interiorView.svelte";
  import { engineRunning } from "$lib/detail/enginePlayer.svelte";
  import type { SheetSounds } from "$lib/detail/sheetSounds.svelte";
  import EngineSoundPanel from "./EngineSoundPanel.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    /** The car has a model to show: the switch, and the model's buttons. */
    has3d: boolean;
    /** Why it has none, `null` when there is nothing to say (a track). */
    why: string | null;
    modId: string;
    /** `null` when nothing can be heard: a track, a car whose files are gone. */
    sounds: SheetSounds | null;
    /** The native showroom is starting. */
    showroomBusy: boolean;
  }
  let { has3d, why, modId, sounds, showroomBusy }: Props = $props();

  const in3d = $derived(preview3dPrefs().enabled);
  const inside = $derived(interiorView());

  let soundButton = $state<HTMLElement | null>(null);
  function closeSound() {
    if (sounds) sounds.panelOpen = false;
    soundButton?.focus({ preventScroll: true });
  }
  // Neither another tab nor another car finds it open again.
  onDestroy(() => {
    if (sounds) sounds.panelOpen = false;
  });

  function setMode(mode: string) {
    setPreview3dEnabled(mode === "3d");
    // Saved at once, unlike the sliders of the Settings screen: a switch is
    // not a form, nobody expects to confirm it elsewhere.
    void savePreview3dPrefs().catch((e) => console.error("save_ui_prefs", e));
  }

  /** Through `nav.settingsTab`: the active tab is `Settings.svelte`'s own
   * state, asked for before going there. */
  function openSettings() {
    nav.settingsTab = "preview";
    nav.section = "settings";
  }
</script>

<div class="tools">
  {#if has3d}
    <Seg
      size="toolbar"
      tone="neutral"
      items={[
        { value: "3d", label: "3D" },
        { value: "image", label: t("detail.sceneImage") },
      ]}
      value={in3d ? "3d" : "image"}
      onselect={setMode}
    />
    {#if in3d}
      <button
        type="button"
        onclick={resetPreview3dView}
        title={t("detail.preview3dReplace")}
        aria-label={t("detail.preview3dReplace")}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <path d="M13.2 8 A5.2 5.2 0 1 1 11.4 4.1" />
          <path d="M11.9 1.2 V4.5 H8.6" />
        </svg>
      </button>
      <!-- Interior view (PREVIEW§15.1): the same switch as the one beside the
           engine sounds, so the sound follows. Off when the car does not say
           where its driver sits. -->
      <button
        class:on={inside}
        type="button"
        onclick={() => setInteriorView(!inside)}
        disabled={!inside && !cockpitSeatAvailable()}
        title={inside ? t("detail.viewLeaveCockpit") : t("detail.viewEnterCockpit")}
        aria-label={inside ? t("detail.viewLeaveCockpit") : t("detail.viewEnterCockpit")}
        aria-pressed={inside}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <circle cx="8" cy="8" r="6" />
          <circle cx="8" cy="8" r="1.6" />
          <path d="M2.2 7 L6.4 7.6 M13.8 7 L9.6 7.6 M8 9.6 V14" />
        </svg>
      </button>
      <button
        type="button"
        onclick={openSettings}
        title={t("detail.preview3dSettings")}
        aria-label={t("detail.preview3dSettings")}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <path d="M2 5.5 H14 M2 10.5 H14" />
          <circle cx="6" cy="5.5" r="1.8" />
          <circle cx="10.5" cy="10.5" r="1.8" />
        </svg>
      </button>
    {/if}
  {:else if why}
    <p title={why}>{why}</p>
  {/if}
  {#if sounds}
    <!-- Lit while an engine runs: closing the panel does not stop it. -->
    <button
      class="sound"
      class:on={engineRunning()}
      type="button"
      bind:this={soundButton}
      onclick={() => (sounds.panelOpen ? closeSound() : (sounds.panelOpen = true))}
      title={t("detail.engineSound")}
      aria-label={sounds.list.length ? `${t("detail.engineSound")} (${sounds.choices})` : t("detail.engineSound")}
      aria-expanded={sounds.panelOpen}
    >
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d="M2 6.2 H4.6 L8 3.2 V12.8 L4.6 9.8 H2 Z" />
        <path d="M10.4 6 A3 3 0 0 1 10.4 10 M12.2 4.2 A5.6 5.6 0 0 1 12.2 11.8" />
      </svg>
      <!-- Only when there is a choice: the car's own sound alone is not one. -->
      {#if sounds.list.length}<span class="mono">{sounds.choices}</span>{/if}
    </button>
    {#if sounds.panelOpen}<EngineSoundPanel {modId} {sounds} onclose={closeSound} />{/if}
  {/if}
  {#if showroomBusy}
    <!-- acShowroom opens over the app: a sign for the time it takes to start. -->
    <span class="spinner" title={t("detail.showroomLoading")}></span>
  {/if}
</div>

<style>
  .tools {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tools > button {
    width: 34px;
    height: 34px;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    /* Opaque enough to stand out on a light car as on a black floor. */
    background: rgb(6 6 9 / 82%);
    border: 1px solid var(--line);
    color: var(--txt);
  }
  .tools > button.sound {
    width: auto;
    min-width: 34px;
    gap: 6px;
    padding: 0 9px;
    font-size: 11px;
  }
  .tools > button:hover:not(:disabled) {
    background: var(--raised);
  }
  .tools > button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .tools > button.on {
    border-color: var(--rosso);
    color: var(--rosso-bright);
  }
  svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  p {
    max-width: 44ch;
    display: -webkit-box;
    line-clamp: 3;
    -webkit-line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
    font-size: 12px;
    color: var(--txt2);
  }
  .spinner {
    width: 15px;
    height: 15px;
    border: 2px solid var(--line);
    border-top-color: var(--rosso);
    border-radius: 50%;
    animation: scene-spin 0.8s linear infinite;
  }
  @keyframes scene-spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
