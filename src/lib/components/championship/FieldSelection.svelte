<script lang="ts">
  // What is done to the cars ticked in the field, all at once (CHAMP§7): in
  // sight however long the field, under the lines, so that nothing moves when
  // it comes.
  import { t } from "$lib/i18n/index.svelte";

  let {
    count,
    cars,
    onclear,
    onreplace,
  }: {
    count: number;
    /** What they run, in a line. */
    cars: string;
    onclear: () => void;
    onreplace: () => void;
  } = $props();
</script>

<div class="lot">
  <b>{t("championship.entries.picked", { count })}</b>
  <span class="cars" title={cars}>{cars}</span>
  <button class="btn" type="button" onclick={onclear}>{t("championship.entries.unpick")}</button>
  <button class="btn btn-primary" type="button" onclick={onreplace}>{t("championship.entries.replacePicked")}</button>
</div>

<style>
  .lot {
    position: sticky;
    bottom: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px;
    border: 1px solid var(--line);
    background: var(--panel);
    color: var(--txt);
  }
  b,
  .btn {
    flex: none;
    white-space: nowrap;
  }
  .cars {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    color: var(--muted);
  }
</style>
