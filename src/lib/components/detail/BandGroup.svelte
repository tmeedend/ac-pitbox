<script lang="ts">
  // One group of the band under the scene (REFONTE§7.2): its title, then what
  // the caller puts in it. A group with nothing to say is not rendered by its
  // caller, and the others take its place.
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    /** After the title: the pencil, a count. */
    aside?: Snippet;
    children: Snippet;
  }
  let { title, aside, children }: Props = $props();
</script>

<section class="group">
  <header>
    <span class="blk-t">{title}</span>
    {@render aside?.()}
  </header>
  {@render children()}
</section>

<style>
  /* The rule on the left of the first one, whichever row it starts, is pushed
     out of the band's frame (`.band` clips). */
  .group {
    flex: 1 1 auto;
    min-width: 0;
    margin-left: -1px;
    padding: 0 32px;
    border-left: 1px solid var(--line);
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 20px;
    margin-bottom: 10px;
  }
  @container detail (max-width: 1080px) {
    .group {
      padding: 0 24px;
    }
  }
  @container detail (max-width: 1000px) {
    .group {
      padding: 0 16px;
    }
  }
</style>
