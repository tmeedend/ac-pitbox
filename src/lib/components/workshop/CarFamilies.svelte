<script lang="ts">
  // The car half of Classement › Families (TAXO§6): the family table the car index
  // and the Family filter read (INDEX§6.1).
  //
  // One row per family, unfolded in place. What a family is made of is a list
  // of TAGS — a relation of parenthood, not of identity (TAXO§7.3): attaching
  // `lmp1` to Prototype does not hide the tag, it stays filterable on its own.
  //
  // **What is edited is the user's overlay, never the table** (REGLES§2): the
  // catalogue ships the families, the user's decisions sit on top, and an
  // update of Pit Box reaches an edited table because nothing of the
  // catalogue was copied. The effective table is merged in Rust
  // (`taxonomy.rs`) and comes back after each save.
  //
  // **Every change is written at once**, through `saveFamilyOverlay`: no
  // re-harmonisation, a family being an index over tags and not a rule.
  // Writes go through a queue whose failures are shown and logged — a write
  // that fails in silence is the bug rule 6 of CLAUDE.md was written for.
  import { onMount, tick } from "svelte";
  import MusicField from "$lib/components/music/MusicField.svelte";
  import { scrollIntoContainer } from "$lib/shell/shellScroll";
  import { takeTermFocus } from "$lib/workshop/termFocus.svelte";
  import { errorText } from "$lib/errors";
  import { writeQueue } from "$lib/workshop/writeQueue";
  import { t } from "$lib/i18n/index.svelte";
  import {
    RESIDUALS,
    RESIDUAL_KEYS,
    familiesOfTags,
    familyLookup,
    familyTag,
    familyTagsOf,
    residualOf,
    type CategoryFamily,
  } from "$lib/library/families";
  import { FAMILY_ICONS, NEUTRAL_ICON, familyIcon, residualIcon } from "$lib/library/familyIcons";
  import { setFamilies } from "$lib/library/familyTable.svelte";
  import { listLibrary } from "$lib/library/library";
  import {
    attachTag,
    createFamily,
    deleteFamily,
    detachTag,
    isCurated,
    restoreFamily,
    setFamilyLook,
    tagCounts,
    tagOrigins,
  } from "$lib/workshop/familyEdit";
  import { getTaxonomy, saveFamilyOverlay, type FamilyOverlay } from "$lib/workshop/rules";

  /** The effective table, as `taxonomy.rs` merged it. */
  let families = $state<CategoryFamily[]>([]);
  /** What Pit Box ships - to say "modified" and to restore. */
  let shipped = $state<CategoryFamily[]>([]);
  /** The user's decisions: what every gesture edits. */
  let overlay = $state<FamilyOverlay>({});
  /** Tags of every car, all origins merged — what the index reads — and its
   * class, which tells apart the cars no family reaches. */
  let cars = $state<{ tags: string[]; cls: string | null | undefined; classFamily: string | null }[]>([]);
  let loading = $state(true);
  let error = $state("");
  let open = $state<string | null>(null);
  let tagQuery = $state("");
  let newName = $state("");
  /** Two-step destructive buttons: the first click arms, the second acts. */
  let armed = $state<string | null>(null);

  onMount(async () => {
    try {
      const [view, cards] = await Promise.all([getTaxonomy(), listLibrary()]);
      families = view.effective.families;
      shipped = view.catalog.families;
      overlay = view.overlay.families;
      cars = cards
        .filter((c) => c.kind === "Car")
        .map((c) => ({ tags: familyTagsOf(c), cls: c.car_class, classFamily: c.class_family }));
    } catch (e) {
      error = errorText(e);
    } finally {
      loading = false;
    }
    // Arriving from the music assignments (§16.8): that family opened.
    const asked = takeTermFocus("categories");
    if (asked) {
      open = asked;
      await tick();
      const el = document.querySelector<HTMLElement>(`[data-family="${CSS.escape(asked)}"]`);
      if (el) scrollIntoContainer(el, "center");
    }
  });

  const enqueue = writeQueue({ error: (text) => (error = text) });

  /** Takes the new decisions at once (the next gesture builds on them), writes
   * them, and shows the table Rust merged from them. */
  function commit(next: FamilyOverlay) {
    overlay = next;
    armed = null;
    void enqueue("save_category_families", async () => {
      const view = await saveFamilyOverlay(next);
      overlay = view.overlay.families;
      families = view.effective.families;
      setFamilies(view.effective.families);
    });
  }

  const lookup = $derived(familyLookup(families));
  const counts = $derived.by(() => {
    const m = new Map<string, number>();
    const residual = new Map<string, number>();
    for (const { tags, cls, classFamily } of cars) {
      const ids = familiesOfTags(tags, lookup, families, classFamily);
      if (!ids.length) residual.set(residualOf(cls), (residual.get(residualOf(cls)) ?? 0) + 1);
      for (const id of ids) m.set(id, (m.get(id) ?? 0) + 1);
    }
    return { byFamily: m, residual };
  });
  const perTag = $derived(tagCounts(cars.map((c) => c.tags)));
  /** Largest first, as in every list of terms (TAXO§6.1): the ones that
   * matter are the ones seen most. */
  const rows = $derived(
    [...families].sort((a, b) => (counts.byFamily.get(b.id) ?? 0) - (counts.byFamily.get(a.id) ?? 0)),
  );
  const shippedOf = (id: string) => shipped.find((s) => s.id === id);

  function nameOf(f: CategoryFamily): string {
    return f.name ?? t(`families.${f.id}`);
  }

  /** Tags offered in the add field: those the library carries, matching what
   * is typed, largest first — a tag no car carries attaches nothing. Each
   * says which family holds it now, since attaching it here moves it. */
  function suggestions(f: CategoryFamily): { tag: string; count: number; owner: string | null }[] {
    const q = familyTag(tagQuery);
    const mine = new Set(f.tags.map(familyTag));
    return [...perTag.entries()]
      .filter(([tag]) => !mine.has(tag) && (!q || tag.includes(q)))
      .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
      .slice(0, 8)
      .map(([tag, count]) => {
        const owner = lookup.get(tag);
        const of = owner ? families.find((x) => x.id === owner) : undefined;
        return { tag, count, owner: of ? nameOf(of) : null };
      });
  }

  function attach(f: CategoryFamily, tag: string) {
    if (!familyTag(tag)) return;
    commit(attachTag(overlay, shipped, tag, f.id));
    tagQuery = "";
  }

  function toggle(id: string) {
    open = open === id ? null : id;
    tagQuery = "";
    armed = null;
  }

  function create() {
    const name = newName.trim();
    if (!name) return;
    const { overlay: next, id } = createFamily(overlay, [...families, ...shipped].map((x) => x.id), name);
    commit(next);
    newName = "";
    open = id;
  }

  function arm(key: string, act: () => void) {
    if (armed === key) act();
    else armed = key;
  }
</script>

<div class="categories">
  <!-- Workshop tab: the screen title belongs to the Workshop. -->
  <header>
    <p class="lbl-sub">{t("categories.subtitle")}</p>
  </header>

  {#if error}<div class="errbox">{error}</div>{/if}

  {#if !loading}
    <ul class="list">
      {#each rows as f (f.id)}
        {@const n = counts.byFamily.get(f.id) ?? 0}
        {@const base = shippedOf(f.id)}
        {@const curated = isCurated(overlay, shipped, f.id)}
        <li class:open={open === f.id} data-family={f.id}>
          <button type="button" class="row" aria-expanded={open === f.id} onclick={() => toggle(f.id)}>
            <svg class="ico" viewBox="0 0 120 52" aria-hidden="true">{@html familyIcon(f.icon)}</svg>
            <span class="nm"
              >{nameOf(f)}{#if base}<span class="badge" title={t("taxonomyOrigin.shippedTitle")}>PIT BOX</span>{/if}</span
            >
            <span class="num">{t("index.cars", { count: n })}</span>
            <span class="num">{t("categories.tagCount", { count: f.tags.length })}</span>
            <span class="flag" class:on={curated} title={curated ? t("categories.curated") : undefined} aria-hidden={!curated}
              >⚑</span
            >
            <span class="chev" aria-hidden="true">{open === f.id ? "▾" : "›"}</span>
          </button>

          {#if open === f.id}
            {@const origin = tagOrigins(f, shipped)}
            <div class="detail">
              <label class="field">
                <span class="lbl-key">{t("categories.name")}</span>
                <input
                  class="input"
                  value={f.name ?? ""}
                  placeholder={base ? t(`families.${f.id}`) : ""}
                  onchange={(e) => commit(setFamilyLook(overlay, shipped, f.id, { name: e.currentTarget.value }))}
                />
              </label>

              <div class="field">
                <span class="lbl-key">{t("categories.icon")}</span>
                <div class="icons" role="radiogroup" aria-label={t("categories.icon")}>
                  {#each [...Object.keys(FAMILY_ICONS), ""] as icon (icon)}
                    <button
                      type="button"
                      class="pick"
                      role="radio"
                      aria-checked={(f.icon ?? "") === icon}
                      aria-label={icon || t("categories.neutralIcon")}
                      onclick={() => commit(setFamilyLook(overlay, shipped, f.id, { icon: icon || undefined }))}
                    >
                      <svg viewBox="0 0 120 52" aria-hidden="true">{@html icon ? FAMILY_ICONS[icon] : NEUTRAL_ICON}</svg>
                    </button>
                  {/each}
                </div>
              </div>

              <div class="field">
                <span class="lbl-key">{t("categories.tags")}</span>
                <div class="tags">
                  {#each origin.tags as { key: tag, mine } (tag)}
                    <span class="tok" class:mine title={mine ? t("taxonomyOrigin.added") : undefined}>
                      {#if mine}<span class="mark" aria-hidden="true">✎</span>{/if}{tag}<span class="c"
                        >{perTag.get(familyTag(tag)) ?? 0}</span
                      >
                      <button
                        type="button"
                        class="x"
                        title={t("categories.removeTag")}
                        onclick={() => commit(detachTag(overlay, shipped, tag))}>×</button
                      >
                    </span>
                  {:else}
                    <span class="empty">{t("categories.noTag")}</span>
                  {/each}
                  <!-- Shipped tags this family no longer has - removed, or moved
                       to another family. Kept in view, one click from coming
                       back: a removal used to leave no trace at all. -->
                  {#each origin.gone as tag (tag)}
                    <span class="tok gone" title={t("taxonomyOrigin.removed")}>
                      <s>{tag}</s>
                      <button
                        type="button"
                        class="x"
                        title={t("taxonomyOrigin.putBack")}
                        onclick={() => commit(attachTag(overlay, shipped, tag, f.id))}>↺</button
                      >
                    </span>
                  {/each}
                </div>
                <input
                  class="input add"
                  placeholder={t("categories.addTag")}
                  bind:value={tagQuery}
                  onkeydown={(e) => {
                    if (e.key !== "Enter") return;
                    e.preventDefault();
                    attach(f, suggestions(f)[0]?.tag ?? tagQuery);
                  }}
                />
                <ul class="sugg">
                  {#each suggestions(f) as s (s.tag)}
                    <li>
                      <button type="button" onclick={() => attach(f, s.tag)}>
                        <span class="st">{s.tag}</span>
                        <span class="c">{s.count}</span>
                        {#if s.owner}<span class="owner">{t("categories.inFamily", { name: s.owner })}</span>{/if}
                      </button>
                    </li>
                  {/each}
                </ul>
              </div>

              <MusicField taxonomy="family" id={f.id} />

              <div class="actions">
                {#if base && curated}
                  <button type="button" class="btn" onclick={() => commit(restoreFamily(overlay, shipped, f.id))}>
                    {t("categories.restore")}
                  </button>
                {/if}
                <button
                  type="button"
                  class="btn"
                  onclick={() =>
                    arm(`del:${f.id}`, () => {
                      commit(deleteFamily(overlay, shipped, f.id));
                      open = null;
                    })}
                >
                  {armed === `del:${f.id}` ? t("categories.confirmDelete") : t("common.delete")}
                </button>
              </div>
            </div>
          {/if}
        </li>
      {/each}
      <!-- Computed, not families: no tag attaches to them, they cannot be
           opened. Always last, whatever their count (TAXO§6.1). -->
      {#each RESIDUALS as id (id)}
        <li class="computed" data-family={id}>
          <div class="row">
            <svg class="ico" viewBox="0 0 120 52" aria-hidden="true">{@html residualIcon(id)}</svg>
            <span class="nm">{t(RESIDUAL_KEYS[id])}</span>
            <span class="num">{t("index.cars", { count: counts.residual.get(id) ?? 0 })}</span>
          </div>
        </li>
      {/each}
    </ul>

    <div class="foot">
      <input
        class="input"
        placeholder={t("categories.newPlaceholder")}
        bind:value={newName}
        onkeydown={(e) => e.key === "Enter" && create()}
      />
      <button type="button" class="btn btn-primary" disabled={!newName.trim()} onclick={create}>
        {t("categories.create")}
      </button>
      <button
        type="button"
        class="btn reset"
        onclick={() =>
          arm("reset", () => {
            commit({});
            open = null;
          })}
      >
        {armed === "reset" ? t("categories.confirmResetAll") : t("categories.resetAll")}
      </button>
    </div>
  {/if}
</div>

<style>
  .categories {
    max-width: 820px;
  }
  header {
    margin-bottom: 14px;
  }
  /* The computed closing entries: not rows to open. */
  .computed .row {
    color: var(--muted);
    cursor: default;
  }
  .computed .row:hover {
    background: none;
  }
  .errbox {
    margin-bottom: 12px;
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
    grid-template-columns: 46px 1fr 110px 80px 18px 16px;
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
  .row:focus-visible,
  .pick:focus-visible,
  .sugg button:focus-visible {
    outline: 2px solid var(--rosso);
    outline-offset: -2px;
  }
  /* 20 px in the list (TAXO§6.1). */
  .ico {
    height: 20px;
    width: auto;
    fill: var(--txt2);
  }
  .num {
    color: var(--muted);
    font-size: 11.5px;
  }
  /* The curation flag: the dimmed red of the accent scale, a state and not an
     action (TAXO§11). Invisible but kept in place when off, so the columns do
     not dance from one row to the next. */
  .flag {
    color: var(--rosso-border);
    visibility: hidden;
  }
  .flag.on {
    visibility: visible;
  }
  .chev {
    color: var(--muted2);
  }

  .detail {
    padding: 6px 10px 16px 68px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .field .input {
    max-width: 320px;
  }
  .icons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .pick {
    width: 58px;
    height: 34px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--panel);
    border: 1px solid var(--line);
    color: var(--txt2);
  }
  .pick svg {
    height: 20px;
    width: auto;
    fill: var(--txt2);
  }
  .pick:hover {
    border-color: var(--faint2);
  }
  .pick[aria-checked="true"] {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .pick[aria-checked="true"] :global(.cut) {
    fill: var(--rosso-dim);
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .tok {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 2px 0 8px;
    border: 1px solid var(--line);
    background: var(--panel2);
    font-size: 12px;
  }
  .c {
    color: var(--muted2);
    font-size: 10.5px;
  }
  .x {
    width: 18px;
    height: 18px;
    background: none;
    color: var(--muted2);
  }
  .x:hover {
    color: var(--txt);
    background: var(--raised);
  }
  /* Origin of an entry (REGLES§8.1). The shipped ones are the plain case; the
     mark goes on what the USER did - fewer marks, and they point at what an
     update will not touch. The badge follows REGLES§12: 9 px, a neutral grey,
     a hairline, no red (nothing here belongs to the session). */
  .badge {
    font-size: 9px;
    letter-spacing: 0.12em;
    color: var(--muted2);
    border: 1px solid var(--line);
    border-radius: 2px;
    padding: 0 4px;
    margin-left: 8px;
    vertical-align: 1px;
  }
  .tok.mine {
    border-style: dashed;
    border-color: var(--faint2);
  }
  .tok .mark {
    color: var(--txt2);
  }
  .tok.gone {
    color: var(--muted2);
    background: none;
  }
  .tok.gone s {
    text-decoration-color: var(--muted2);
  }
  .empty {
    color: var(--muted2);
    font-size: 12px;
  }
  .sugg {
    list-style: none;
    margin: 0;
    padding: 0;
    max-width: 320px;
  }
  .sugg button {
    width: 100%;
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 4px 8px;
    background: none;
    color: var(--txt2);
    font: inherit;
    font-size: 12px;
    text-align: left;
  }
  .sugg button:hover {
    background: var(--raised);
    color: var(--txt);
  }
  .owner {
    margin-left: auto;
    color: var(--muted2);
    font-size: 11px;
  }
  .actions {
    display: flex;
    gap: 8px;
  }
  .foot {
    display: flex;
    gap: 8px;
    margin-top: 16px;
  }
  .foot .input {
    width: 260px;
  }
  .reset {
    margin-left: auto;
  }
</style>
