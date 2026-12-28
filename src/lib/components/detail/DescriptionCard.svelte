<script lang="ts">
  // The description of a car or a track (REFONTE§7.2), read and edited in
  // place. Drawn even when empty, or a mod without a description would offer
  // no place to write one (§5bis.3).
  import InlineEdit from "$lib/components/ui/InlineEdit.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { descriptionText } from "$lib/detail/description";

  interface Props {
    /** Description shown: the user's own when there is one, else the mod's. */
    text: string | null;
    /** The description is the user's, not the mod's. */
    overridden: boolean;
    onsave: (value: string | null) => void;
  }
  let { text, overridden, onsave }: Props = $props();
</script>

<section class="text-zone">
  <header>
    <span class="blk-t">{t("common.description")}</span>
    <InlineEdit
      value={text}
      original={overridden ? null : text}
      {overridden}
      multiline
      label={t("detail.editDescriptionLabel")}
      placeholder={t("detail.editDescriptionPlaceholder")}
      {onsave}
    />
  </header>
  <p>{text ? descriptionText(text) : t("detail.noDescription")}</p>
</section>

<style>
  .text-zone {
    border-top: 1px solid var(--line);
    padding: 12px 0 16px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 8px;
  }
  p {
    /* A reading measure, not the column's width: past ~70 characters the eye
       loses the start of the next line. */
    max-width: 70ch;
    font-size: 11px;
    line-height: 1.55;
    color: var(--txt2);
    white-space: pre-line;
    /* A URL of a hundred characters has no break of its own (real bug:
       `ddm_daihatsu_copen_street` pushed the card out of its column). */
    overflow-wrap: anywhere;
  }
</style>
