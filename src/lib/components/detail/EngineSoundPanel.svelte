<script lang="ts">
  // The engine sounds of a car, in a panel over the scene (§8.3, REFONTE§7.2):
  // the sounds that can replace the car's own, each with a key to listen to it,
  // and the rev slider while the game's own engine plays. The list and the two
  // gestures are the page's (`SheetSounds`), which outlives this panel.
  //
  // It stays open until it is closed: the sound follows the 3D view, and one
  // turns the car to hear it.
  import IgnitionKey from "./IgnitionKey.svelte";
  import EngineRevControls from "./EngineRevControls.svelte";
  import { engineState } from "$lib/detail/enginePlayer.svelte";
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

  const activeSound = $derived(sounds.list.find((s) => s.is_active) ?? null);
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
  <div class="sounds">
    <!-- Two buttons per row, on purpose: the first one **activates** the sound
         (it replaces the game's files), the key only plays it. The two
         gestures must not be mistaken for each other. -->
    <div class="sound-row">
      <button
        class="sound"
        class:sel={!activeSound}
        type="button"
        onclick={() => sounds.pick(null)}
        disabled={sounds.busy}
      >
        <span class="radio"></span>
        <span class="s-name">{t("detail.soundOrigin")}</span>
        <span class="s-tag mono">{t("library.baseBadge")}</span>
      </button>
      <IgnitionKey state={engineState(modId, null)} onclick={() => sounds.listen(null)} />
    </div>
    {#each sounds.list as snd (snd.id)}
      <div class="sound-row">
        <button
          class="sound"
          class:sel={snd.is_active}
          type="button"
          onclick={() => sounds.pick(snd.id)}
          disabled={sounds.busy}
        >
          <span class="radio"></span>
          <span class="s-name" title={snd.name}>{snd.name}</span>
          <span class="s-tag mono">{t("detail.modTag")}</span>
        </button>
        <IgnitionKey state={engineState(modId, snd.id)} onclick={() => sounds.listen(snd.id)} />
      </div>
    {/each}
  </div>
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
  .sounds {
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .panel :global(.rev) {
    flex: none;
    margin-top: 10px;
  }

  .sound-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .sound-row .sound {
    flex: 1;
    min-width: 0;
  }
  .sound {
    display: flex;
    align-items: center;
    gap: 8px;
    background: var(--panel2);
    border: 1px solid var(--line);
    padding: 7px 10px;
    text-align: left;
  }
  .sound.sel {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .sound:disabled {
    opacity: 0.6;
  }
  .radio {
    width: 13px;
    height: 13px;
    border-radius: 50%;
    border: 1px solid var(--muted2);
    flex: none;
  }
  .sound.sel .radio {
    border-color: var(--rosso-bright);
    background: radial-gradient(var(--rosso-bright) 40%, transparent 45%);
  }
  .s-name {
    flex: 1;
    font-size: 11px;
    color: var(--txt2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .s-tag {
    font-size: 7px;
    padding: 1px 5px;
    border: 1px solid var(--line);
    color: var(--muted);
  }
</style>
