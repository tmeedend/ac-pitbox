<script lang="ts">
  // One way of putting a mod in the game (§2): what it does, its pros, its
  // cons. Said under each choice, and in Files › Game folder.
  import { t } from "$lib/i18n/index.svelte";

  let { mode }: { mode: "hardlink" | "symlink" } = $props();
  const key = $derived(mode === "hardlink" ? "Hardlink" : "Symlink");
</script>

<span class="what">{t(`settings.deploy${key}What`)}</span>
<span><b>{t("settings.deployPros")}</b> · {t(`settings.deploy${key}Pro`)}</span>
<span><b>{t("settings.deployCons")}</b> · {t(`settings.deploy${key}Con`)}</span>

<style>
  /* Spans, not paragraphs: this sits inside a radio's label. */
  span {
    display: block;
    max-width: 75ch;
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--muted);
    margin-top: 3px;
  }
  .what {
    color: var(--txt2);
  }
  b {
    color: var(--txt);
    font-weight: 700;
  }
</style>
