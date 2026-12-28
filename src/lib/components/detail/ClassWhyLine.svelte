<script lang="ts">
  // « Why this class? » (SPEC-classes.md 6.1): the proof that decided a car's
  // class, in a line, with the way to its rule and, for a guess, the button
  // that confirms it. Read from the car's files when the class is the computed
  // one: a class forced by hand needs no proof.
  import type { ModDetail } from "$lib/library/library";
  import type { CategoryOp } from "$lib/library/categoryDecision";
  import { className } from "$lib/library/carClasses.svelte";
  import { categoryFamilies } from "$lib/library/familyTable.svelte";
  import { whyLine, type ClassWhy } from "$lib/detail/classWhy";
  import { showClass } from "$lib/workshop/classFocus.svelte";
  import { invokeSafe } from "$lib/invokeSafe";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    /** A car's: a track has no class. */
    detail: ModDetail;
    oncategory: (op: CategoryOp) => void;
  }
  let { detail, oncategory }: Props = $props();

  let proof = $state<{ id: string; why: ClassWhy | null } | null>(null);
  $effect(() => {
    const id = detail.id_interne;
    const forced = detail.category_source === "manual";
    const classId = detail.class_id;
    if (forced || !classId) return;
    void invokeSafe<ClassWhy | null>("get_class_why", { id }, null).then((why) => {
      proof = { id, why };
    });
  });
  const line = $derived(
    whyLine(
      {
        forced: detail.category_source === "manual",
        classId: detail.class_id,
        why: proof?.id === detail.id_interne ? proof.why : null,
      },
      t,
      {
        family: (id) => categoryFamilies().find((f) => f.id === id)?.name ?? t(`families.${id}`),
        cls: className,
      },
    ),
  );
</script>

{#if line}
  <p class="why">
    {line}
    {#if detail.class_id && detail.category_source !== "manual"}
      <button class="rule" type="button" onclick={() => void showClass(detail.class_id ?? "")}>{t("classWhy.showRule")}</button>
    {/if}
    {#if detail.class_deduced && detail.class_id}
      <button
        class="confirm"
        type="button"
        onclick={() => oncategory({ op: "force", tag: detail.class_id ?? "" })}>{t("classDeduced.confirm")}</button
      >
    {/if}
  </p>
{/if}

<style>
  .why {
    font-size: 11.5px;
    color: var(--muted);
  }
  .confirm {
    margin-left: 8px;
    padding: 1px 8px;
    border: 1px solid var(--line);
    background: var(--panel2);
    color: var(--txt2);
    font-size: 11px;
  }
  .confirm:hover {
    border-color: var(--faint2);
  }
  .rule {
    margin-left: 8px;
    padding: 0;
    background: none;
    border: 0;
    color: var(--txt2);
    font-size: 11px;
    text-decoration: underline;
    cursor: pointer;
  }
</style>
