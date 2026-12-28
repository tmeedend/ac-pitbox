<script lang="ts" module>
  /** The category chip of a car, made a list (REGLES§3 level 4). */
  export interface FicheCategoryEdit {
    choices: () => Promise<string[]>;
    /** The id of the class shown, marked in the list; the chip shows its name. */
    current: string | null;
    /** The name of a class, and what a typed text means as one. */
    labelOf: (id: string) => string;
    parseNew: (draft: string, ids: string[]) => string;
    /** The user forced it. */
    forced: boolean;
    /** What the rules compute, `null` for none. */
    computed: string | null;
    onpick: (tag: string) => void;
    /** Back to the computed one. */
    onreset: () => void;
  }
</script>

<script lang="ts">
  // The class of a car as a chip one opens to choose another (REGLES§3 level
  // 4), with the mark of a class forced by hand and its way back.
  import ManualMark from "$lib/components/ui/ManualMark.svelte";
  import CategoryPicker from "./CategoryPicker.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    /** The class as shown, `null` for none. */
    category?: string | null;
    edit: FicheCategoryEdit;
  }
  let { category, edit }: Props = $props();
</script>

<CategoryPicker
  choices={edit.choices}
  current={edit.current}
  labelOf={edit.labelOf}
  parseNew={edit.parseNew}
  newKey="classDecision.new"
  placeholderKey="classDecision.newPlaceholder"
  onpick={edit.onpick}
>
  {#snippet trigger(toggle)}
    <button
      class="cat cat-btn"
      class:none={!category}
      type="button"
      onclick={toggle}
      title={t("classDecision.set")}>{category ?? "+"}</button
    >
  {/snippet}
</CategoryPicker>
{#if edit.forced}
  <ManualMark
    flagTitle={t("categoryDecision.manual")}
    resetTitle={t("categoryDecision.computed", {
      value: edit.computed ?? t("categoryDecision.computedNone"),
    })}
    onreset={edit.onreset}
  />
{/if}

<style>
  .cat {
    color: var(--rosso-bright);
    font-family: var(--mono);
    font-size: 10px;
    font-weight: 400;
    letter-spacing: 0.5px;
    flex: none;
  }
  /* The category as a button: the same mono chip, no frame of its own. */
  .cat-btn {
    background: transparent;
    border: none;
    padding: 0;
    cursor: pointer;
  }
  .cat-btn:hover {
    text-decoration: underline;
  }
  .cat-btn.none {
    color: var(--faint);
  }
</style>
