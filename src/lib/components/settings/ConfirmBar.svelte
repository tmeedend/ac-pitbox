<script lang="ts">
  // The foot of the three Settings tabs that ask before a change counts
  // (§11): Paths, Thumbnails and 3D preview. Every other tab writes a change
  // the moment it is made and has no bar at all. One component so the three
  // cannot drift apart again — they had grown three different footers, one of
  // them with no Cancel.
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    /** A change is waiting to be confirmed. */
    dirty: boolean;
    /** The confirmation is being written. */
    busy: boolean;
    /** The last confirmation went through and nothing has moved since. */
    saved?: boolean;
    /** What confirming does, said on the button ("Save", "Apply"…). */
    confirmLabel: string;
    /** Confirming is impossible as things stand (a path that does not
     * validate). */
    blocked?: boolean;
    onconfirm: () => void;
    ondiscard: () => void;
    /** Shown on the left: what confirming will cost, when it costs something. */
    children?: Snippet;
  }

  const { dirty, busy, saved = false, confirmLabel, blocked = false, onconfirm, ondiscard, children }: Props = $props();
</script>

<footer>
  <div class="info">{@render children?.()}</div>
  {#if dirty}
    <span class="pill pill-warn">{t("settings.unsavedTitle")}</span>
  {:else if saved}
    <span class="pill pill-ok">{t("settings.saved")}</span>
  {/if}
  <button class="btn" type="button" onclick={ondiscard} disabled={busy || !dirty}>
    {t("settings.discard")}
  </button>
  <button class="btn btn-primary" type="button" onclick={onconfirm} disabled={busy || !dirty || blocked}>
    {busy ? t("settings.saving") : confirmLabel}
  </button>
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 24px;
    padding: 12px 0;
    border-top: 1px solid var(--line);
    /* In sight whatever the settings' scroll: the button, and what it will
       cost. */
    position: sticky;
    bottom: 0;
    z-index: 4;
    background: var(--bg);
  }
  /* What it costs on the left, the buttons on the right: it is read before
     the button that triggers it is reached. */
  .info {
    margin-right: auto;
    font-size: 11.5px;
    color: var(--muted);
  }
</style>
