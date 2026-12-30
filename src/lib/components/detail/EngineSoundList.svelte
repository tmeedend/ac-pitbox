<script lang="ts">
  // The sounds of a car, one row each (§8.3): the car's own, then the mods.
  // The rows only draw; the two gestures are the page's (`SheetSounds`).
  import IgnitionKey from "./IgnitionKey.svelte";
  import { engineState } from "$lib/detail/enginePlayer.svelte";
  import type { SheetSounds } from "$lib/detail/sheetSounds.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    modId: string;
    sounds: SheetSounds;
  }
  let { modId, sounds }: Props = $props();

  const activeSound = $derived(sounds.list.find((s) => s.is_active) ?? null);
</script>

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

<style>
  .sounds {
    display: flex;
    flex-direction: column;
    gap: 5px;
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
