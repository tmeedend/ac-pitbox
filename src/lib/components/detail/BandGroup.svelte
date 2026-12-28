<script lang="ts">
  // One group of the band under the scene (REFONTE§7.2): a card like
  // those of the session's settings, with what the caller puts in it. A group with nothing to say is not rendered by its
  // caller, and the others take its place.
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    /** At the end of the title's bar: the pencil. */
    aside?: Snippet;
    children: Snippet;
  }
  let { title, aside, children }: Props = $props();
</script>

<section class="blk">
  <header class="blk-h">
    <span class="blk-t">{title}</span>
    {@render aside?.()}
  </header>
  <div class="blk-b">{@render children()}</div>
</section>

<style>
  /* The app's card, tighter: whatever it takes, the scene loses. */
  .blk {
    flex: 1 1 auto;
    min-width: 0;
    margin: 0;
  }
  .blk-h {
    align-items: center;
    height: 34px;
    padding: 0 16px;
  }
  .blk-b {
    padding: 14px 16px;
  }
  @container detail (max-width: 1180px) {
    .blk-h {
      height: 28px;
      padding: 0 12px;
    }
    .blk-b {
      padding: 10px 12px;
    }
  }
</style>
