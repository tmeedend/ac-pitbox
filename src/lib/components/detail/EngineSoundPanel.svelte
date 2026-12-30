<script lang="ts">
  // The engine sounds of a car, in a panel over the scene (§8.3, REFONTE§7.2):
  // the sounds that can replace the car's own, each with a key to listen to it,
  // and the rev slider while the game's own engine plays. The list and the two
  // gestures are the page's (`SheetSounds`), which outlives this panel.
  //
  // It stays open until it is closed: the sound follows the 3D view, and one
  // turns the car to hear it.
  import EngineSoundList from "./EngineSoundList.svelte";
  import EngineRevControls from "./EngineRevControls.svelte";
  import { interiorView, setInteriorView } from "$lib/detail/interiorView.svelte";
  import type { SheetSounds } from "$lib/detail/sheetSounds.svelte";
  import Seg from "$lib/components/ui/Seg.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    modId: string;
    sounds: SheetSounds;
    onclose: () => void;
  }
  let { modId, sounds, onclose }: Props = $props();

  let closer = $state<HTMLElement | null>(null);
  $effect(() => closer?.focus({ preventScroll: true }));
</script>

<!-- On the document: that is where the gamepad's Cancel sends its Escape. -->
<svelte:document onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="panel" role="dialog" aria-label={t("detail.engineSound")} data-gp-overlay>
  <header>
    <span class="blk-t">{t("detail.engineSound")}</span>
    <!-- Heard from outside or from the seat (FMOD§6octies). The same choice as
         the scene's cockpit button — and it is here too because the 3D preview
         may well be off. -->
    <Seg
      items={[
        { value: "ext", label: t("detail.viewExterior") },
        { value: "int", label: t("detail.viewInterior") },
      ]}
      value={interiorView() ? "int" : "ext"}
      onselect={(v) => setInteriorView(v === "int")}
      tone="neutral"
      size="mini"
    />
    <button
      class="close"
      type="button"
      bind:this={closer}
      onclick={onclose}
      title={t("common.close")}
      aria-label={t("common.close")}>×</button
    >
  </header>
  <div class="scroll"><EngineSoundList {modId} {sounds} /></div>
  <EngineRevControls />
</div>

<style>
  /* Above the controls, never higher than the scene (`--room`, its caller's). */
  .panel {
    position: absolute;
    z-index: 6;
    bottom: calc(100% + 8px);
    left: 0;
    width: min(360px, 100cqw - 48px);
    max-height: var(--room);
    display: flex;
    flex-direction: column;
    padding: 0 14px 14px;
    background: var(--panel);
    border: 1px solid var(--line);
  }
  header {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 0;
  }
  header .blk-t {
    flex: 1;
  }
  .close {
    padding: 0 4px;
    background: none;
    color: var(--muted);
    font-size: 18px;
    line-height: 22px;
  }
  .close:hover {
    color: var(--txt);
  }
  .scroll {
    min-height: 0;
    overflow-y: auto;
  }
  .panel :global(.rev) {
    flex: none;
    margin-top: 10px;
  }
</style>
