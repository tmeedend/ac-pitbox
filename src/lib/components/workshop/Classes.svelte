<script lang="ts">
  // Classement › Classes (SPEC-classes.md 6.1): the class catalogue, read
  // only like the catalogue itself. One row per class, grouped by family: its
  // name, period and number of cars; unfolded, the proofs in words and what the
  // class is in the real world. A link leads to its cars.
  //
  // Nothing is edited here: the player's two levers are the class forced on a
  // car and a rule that adds the right tag.
  import { onMount } from "svelte";
  import { errorText } from "$lib/errors";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import { invokeSafe } from "$lib/invokeSafe";
  import { t } from "$lib/i18n/index.svelte";
  import { className } from "$lib/library/carClasses.svelte";
  import { classValueOf, TO_CONFIRM } from "$lib/library/carClasses";
  import { UNSET_VALUE } from "$lib/library/filters";
  import { familyIcon } from "$lib/library/familyIcons";
  import { categoryFamilies, loadFamilies } from "$lib/library/familyTable.svelte";
  import { listLibrary } from "$lib/library/library";
  import { askLibrary } from "$lib/library/libraryAsk.svelte";
  import { requestSection } from "$lib/shell/nav.svelte";
  import { classFocus } from "$lib/workshop/classFocus.svelte";
  import { tick } from "svelte";
  import { scrollIntoContainer } from "$lib/shell/shellScroll";
  import { byFamily, periodText, proofLines, type ClassCatalog } from "$lib/workshop/classCatalog";

  let catalog = $state<ClassCatalog>({ classes: [] });
  /** Class id → number of cars - the cars "to confirm" under `TO_CONFIRM`, not
   * under the class they were guessed into; `none` counts the cars with no class. */
  let counts = $state<{ byClass: Map<string, number>; none: number }>({ byClass: new Map(), none: 0 });
  let loading = $state(true);
  let error = $state("");
  let open = $state<string | null>(null);

  onMount(async () => {
    try {
      const [cat, cards] = await Promise.all([
        invokeSafe<ClassCatalog>("get_class_catalog", undefined, { classes: [] }),
        listLibrary(),
        loadFamilies(),
      ]);
      catalog = cat;
      const byClass = new Map<string, number>();
      let none = 0;
      for (const c of cards) {
        if (c.kind !== "Car") continue;
        const value = classValueOf(c);
        if (value) byClass.set(value, (byClass.get(value) ?? 0) + 1);
        else none += 1;
      }
      counts = { byClass, none };
    } catch (e) {
      error = errorText(e);
    } finally {
      loading = false;
    }
    await showRequested();
  });

  /** Arriving from a car's sheet: the class it asked for, unfolded and in view. */
  async function showRequested() {
    const id = classFocus.id;
    classFocus.id = null;
    if (!id) return;
    open = id;
    await tick();
    const el = document.querySelector<HTMLElement>(`[data-class="${CSS.escape(id)}"]`);
    if (el) scrollIntoContainer(el, "center");
  }

  const groups = $derived(byFamily(catalog.classes));
  const familyName = (id: string) => {
    const f = categoryFamilies().find((x) => x.id === id);
    return f?.name ?? t(`families.${id}`);
  };
  const names = { family: familyName, cls: className };

  /** The family's emblem, when the table has one. */
  const iconOf = (id: string) => familyIcon(categoryFamilies().find((x) => x.id === id)?.icon);

  /** What the class is in the real world; none for a class nobody explained. */
  function infoOf(id: string): string | null {
    const key = `classInfo.${id}`;
    const text = t(key);
    return text === key ? null : text;
  }

  const toConfirm = $derived(counts.byClass.get(TO_CONFIRM) ?? 0);

  /** The cars of a class, of the "to confirm" entry or with no class: the library
   * opens on that filter. */
  async function showCars(id: string) {
    askLibrary({ kind: "Car", key: "category", value: id });
    await requestSection("cars");
  }
</script>

<div class="classes">
  <header>
    <p class="lbl-sub">{t("classTab.subtitle")}</p>
  </header>

  {#if error}<div class="errbox">{error}</div>{/if}

  {#if loading}
    <LoadingState />
  {:else}
    {#if counts.none > 0}
      <p class="none">
        {t("classTab.unclassed", { count: counts.none })}
        <button type="button" class="btn link" onclick={() => showCars(UNSET_VALUE)}>{t("classTab.showTheseCars")}</button>
      </p>
    {/if}
    {#if toConfirm > 0}
      <section>
        <ul class="list">
          <li class:open={open === TO_CONFIRM}>
            <button
              type="button"
              class="row"
              aria-expanded={open === TO_CONFIRM}
              onclick={() => (open = open === TO_CONFIRM ? null : TO_CONFIRM)}
            >
              <span class="nm">{t("classTab.confirmEntry")}</span>
              <span class="num"></span>
              <span class="num">{t("index.cars", { count: toConfirm })}</span>
              <span class="chev" aria-hidden="true">{open === TO_CONFIRM ? "▾" : "›"}</span>
            </button>
            {#if open === TO_CONFIRM}
              <div class="detail">
                <p class="info">{t("classTab.confirmHelp")}</p>
                <button type="button" class="btn link" onclick={() => showCars(TO_CONFIRM)}>{t("classTab.showTheseCars")}</button>
              </div>
            {/if}
          </li>
        </ul>
      </section>
    {/if}
    {#each groups as g (g.family)}
      <section>
        <h3 class="fam">
          <svg class="ico" viewBox="0 0 120 52" aria-hidden="true">{@html iconOf(g.family)}</svg>
          {familyName(g.family)}
        </h3>
        <ul class="list">
          {#each g.classes as c (c.id)}
            {@const n = counts.byClass.get(c.id) ?? 0}
            <li class:open={open === c.id} data-class={c.id}>
              <button
                type="button"
                class="row"
                aria-expanded={open === c.id}
                onclick={() => (open = open === c.id ? null : c.id)}
              >
                <span class="nm">{className(c.id)}</span>
                <span class="num">{periodText(c)}</span>
                <span class="num">{t("index.cars", { count: n })}</span>
                <span class="chev" aria-hidden="true">{open === c.id ? "▾" : "›"}</span>
              </button>
              {#if open === c.id}
                <div class="detail">
                  {#if infoOf(c.id)}<p class="info">{infoOf(c.id)}</p>{/if}
                  <div class="field">
                    <span class="lbl-key">{t("classTab.proofs")}</span>
                    <ul class="proofs">
                      {#each proofLines(c, t, names) as line}<li>{line}</li>{:else}<li class="empty">{t("classTab.noProof")}</li>{/each}
                    </ul>
                  </div>
                  {#if n > 0}
                    <button type="button" class="btn link" onclick={() => showCars(c.id)}>{t("classTab.showCars")}</button>
                  {/if}
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      </section>
    {/each}
    <p class="lbl-sub foot">{t("classTab.readOnly")}</p>
  {/if}
</div>

<style>
  .classes {
    max-width: 820px;
  }
  header {
    margin-bottom: 14px;
  }
  .errbox {
    margin-bottom: 12px;
  }
  .none .link {
    margin-left: 10px;
  }
  .none {
    margin: 0 0 14px;
    color: var(--muted);
    font-size: 12.5px;
  }
  section {
    margin-bottom: 18px;
  }
  .fam {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0 0 6px;
    font-size: 13px;
    font-weight: 600;
    color: var(--txt);
  }
  .ico {
    height: 20px;
    width: auto;
    fill: var(--txt2);
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 0;
    border-top: 1px solid var(--line);
  }
  .list > li {
    border-bottom: 1px solid var(--line);
  }
  .row {
    width: 100%;
    display: grid;
    grid-template-columns: 1fr 110px 90px 16px;
    align-items: center;
    gap: 12px;
    padding: 8px 10px;
    background: none;
    color: var(--txt);
    font: inherit;
    font-size: 12.5px;
    text-align: left;
  }
  .row:hover {
    background: var(--raised);
  }
  .row:focus-visible {
    outline: 2px solid var(--rosso);
    outline-offset: -2px;
  }
  .num {
    color: var(--muted);
    font-size: 11.5px;
  }
  .chev {
    color: var(--muted2);
  }
  .detail {
    padding: 6px 10px 16px 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .info {
    margin: 0;
    font-size: 12.5px;
    color: var(--txt2);
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .proofs {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--txt2);
  }
  .empty {
    color: var(--muted);
  }
  .link {
    align-self: flex-start;
  }
  .foot {
    margin-top: 8px;
  }
</style>
