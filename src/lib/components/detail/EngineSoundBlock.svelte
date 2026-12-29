<script lang="ts">
  // The engine sounds, in the Installation tab (§8.3): picking one replaces the
  // game's files, and that is where one looks for it. The same list as the
  // panel of the scene, which the button opens - the way to learn it is there.
  import EngineSoundList from "./EngineSoundList.svelte";
  import type { SheetSounds } from "$lib/detail/sheetSounds.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    modId: string;
    sounds: SheetSounds;
    /** Shows the scene, with its sound panel open. */
    onscene: () => void;
  }
  let { modId, sounds, onscene }: Props = $props();
</script>

{#if sounds.list.length}
  <section class="blk">
    <header class="blk-h">
      <span class="blk-t">{t("detail.engineSound")}</span>
      <span class="blk-n">{sounds.choices}</span>
    </header>
    <div class="blk-b">
      <EngineSoundList {modId} {sounds} />
      <button class="btn" type="button" onclick={onscene}>{t("detail.engineSoundInScene")}</button>
    </div>
  </section>
{/if}

<style>
  .btn {
    margin-top: 12px;
  }
</style>
