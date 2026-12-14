<script lang="ts">
  // Settings › Libraries: what the Cars and Tracks libraries hide by default
  // (§7.5).
  //
  // Applied at once, outside the Save flow of `config.json`, like every
  // setting of `ui_prefs.json`. The values offered are read off the library,
  // with the same editor as the filter bar in its exclude-only form: a value
  // nobody carries could not hide anything.
  import { onMount } from "svelte";
  import AnchoredPopover from "$lib/components/filters/AnchoredPopover.svelte";
  import FilterEditor from "$lib/components/filters/FilterEditor.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { withCountryLabels } from "$lib/flags.svelte";
  import { withClassLabels } from "$lib/library/carClasses.svelte";
  import { categoryFamilies, loadFamilies } from "$lib/library/familyTable.svelte";
  import { loadTrackCategoryLooks, withTrackCategoryLabels } from "$lib/library/trackCategoryTable.svelte";
  import { listLibrary, type ModCard, type ModKind } from "$lib/library/library";
  import { buildCardIndex, filterDefs, valueLabel, type FilterDef, type FilterState } from "$lib/library/filters";
  import {
    HIDDEN_KEYS,
    TRAFFIC_SUGGESTION,
    addHidden,
    hiddenValues,
    isHidden,
    parseHidden,
    removeHidden,
    serializeHidden,
  } from "$lib/library/hiddenByDefault";
  import { hiddenByDefault, loadHiddenByDefault, setHiddenByDefault } from "$lib/library/hiddenByDefault.svelte";

  const KINDS: ModKind[] = ["Car", "Track"];

  let cards = $state<ModCard[]>([]);
  let ready = $state(false);

  onMount(async () => {
    const [list] = await Promise.all([
      listLibrary().catch(() => [] as ModCard[]),
      loadFamilies(),
      loadHiddenByDefault(),
    ]);
    cards = list;
    void loadTrackCategoryLooks();
    ready = true;
  });

  /** The criteria one may hide on, in the order of `HIDDEN_KEYS`, labelled the
   * way the library labels them. */
  function defsOf(kind: ModKind): FilterDef[] {
    const all = withTrackCategoryLabels(
      withClassLabels(withCountryLabels(filterDefs(kind, kind === "Car" ? categoryFamilies() : []))),
    );
    return HIDDEN_KEYS[kind].flatMap((key) => all.filter((d) => d.key === key));
  }

  const defs = $derived({ Car: defsOf("Car"), Track: defsOf("Track") });

  const indexes = $derived({
    Car: buildCardIndex(
      cards.filter((c) => c.kind === "Car"),
      defs.Car,
      true,
      () => false,
      null,
      categoryFamilies(),
    ),
    Track: buildCardIndex(
      cards.filter((c) => c.kind === "Track"),
      defs.Track,
      false,
      () => false,
    ),
  });

  /** The traffic family is offered as a one-click suggestion while it exists
   * in the family table and is not hidden yet. */
  const trafficOffered = $derived(
    categoryFamilies().some((f) => f.id === TRAFFIC_SUGGESTION.value) &&
      !isHidden(hiddenByDefault("Car"), TRAFFIC_SUGGESTION.key, TRAFFIC_SUGGESTION.value),
  );

  /** The family as the library names it - renamed by the user, or translated. */
  const trafficLabel = $derived.by(() => {
    const def = defs.Car.find((d) => d.key === TRAFFIC_SUGGESTION.key);
    return def ? valueLabel(def, TRAFFIC_SUGGESTION.value) : TRAFFIC_SUGGESTION.value;
  });

  // --- The add popover: a criterion, then its values ----------------------

  let open = $state<{ kind: ModKind; anchor: HTMLElement; key: string | null } | null>(null);
  const openDef = $derived(open?.key ? defs[open.kind].find((d) => d.key === open?.key) ?? null : null);
  const openState = $derived<FilterState | null>(
    open?.key ? (hiddenByDefault(open.kind)[open.key] ?? { type: "val", values: [], op: "and" }) : null,
  );

  function onEditorUpdate(kind: ModKind, key: string, next: FilterState) {
    if (next.type !== "val") return;
    // Re-read through the parser: whatever the editor hands back, only
    // exclusions are kept (§7.5).
    const merged = { ...hiddenByDefault(kind), [key]: next };
    setHiddenByDefault(kind, parseHidden(serializeHidden(merged), kind));
  }

  function remove(kind: ModKind, key: string, value: string) {
    setHiddenByDefault(kind, removeHidden(hiddenByDefault(kind), key, value));
  }

  function hideTraffic() {
    setHiddenByDefault("Car", addHidden(hiddenByDefault("Car"), TRAFFIC_SUGGESTION.key, TRAFFIC_SUGGESTION.value));
  }
</script>

<div class="tab">
  {#each KINDS as kind (kind)}
    {@const hidden = hiddenByDefault(kind)}
    {@const posed = defs[kind].filter((d) => hiddenValues(hidden, d.key).length)}
    <section class="block">
      <h3 class="lbl">{t(kind === "Car" ? "settings.hiddenCars" : "settings.hiddenTracks")}</h3>

      {#if posed.length === 0}
        <p class="none">{t("settings.hiddenNone")}</p>
      {:else}
        {#each posed as def (def.key)}
          <div class="crit">
            <span class="lbl-key">{t(def.labelKey)}</span>
            <div class="toks">
              {#each hiddenValues(hidden, def.key) as value (value)}
                <span class="tok">
                  <span class="label">{valueLabel(def, value)}</span>
                  <button
                    type="button"
                    class="rm"
                    title={t("settings.hiddenRemove")}
                    onclick={() => remove(kind, def.key, value)}>×</button
                  >
                </span>
              {/each}
            </div>
          </div>
        {/each}
      {/if}

      <div class="actions">
        <button
          type="button"
          class="btn"
          disabled={!ready}
          onclick={(e) => (open = { kind, anchor: e.currentTarget as HTMLElement, key: null })}
        >
          + {t("settings.hiddenAdd")}
        </button>
        {#if kind === "Car" && ready && trafficOffered}
          <button type="button" class="btn" onclick={hideTraffic}>
            {t("settings.hiddenSuggestTraffic", { name: trafficLabel })}
          </button>
        {/if}
      </div>
    </section>
  {/each}
</div>

{#if open}
  {@const o = open}
  <AnchoredPopover anchor={o.anchor} minWidth={o.key ? 294 : 220} onclose={() => (open = null)}>
    {#if openDef && openState}
      <FilterEditor
        def={openDef}
        st={openState}
        options={indexes[o.kind].optionsFor(openDef.key)}
        presets={[]}
        excludeOnly
        onupdate={(next) => onEditorUpdate(o.kind, openDef.key, next)}
      />
    {:else}
      <div class="menu">
        {#each defs[o.kind] as def (def.key)}
          <button type="button" class="pick" onclick={() => (open = { ...o, key: def.key })}>{t(def.labelKey)}</button>
        {/each}
      </div>
    {/if}
  </AnchoredPopover>
{/if}

<style>
  .tab {
    display: flex;
    flex-direction: column;
    gap: 22px;
    max-width: 620px;
  }
  .block {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .block h3 {
    margin: 0;
  }
  .none {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
  .crit {
    display: flex;
    align-items: baseline;
    gap: 12px;
  }
  .crit .lbl-key {
    flex: 0 0 110px;
  }
  .toks {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  /* The exclusion token of the filter editor: struck through, no colour of
     its own - an exclusion is said by the strike, not by red or yellow. */
  .tok {
    display: inline-flex;
    align-items: center;
    height: 24px;
    border: 1px solid var(--line);
    background: var(--panel2);
    font-size: 11.5px;
  }
  .tok .label {
    padding: 0 4px 0 8px;
    color: var(--muted);
    text-decoration: line-through;
    text-decoration-color: var(--faint2);
    max-width: 220px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tok .rm {
    background: none;
    border: 0;
    color: var(--muted2);
    font-size: 12px;
    padding: 0 6px 0 2px;
    cursor: pointer;
    align-self: stretch;
  }
  .tok .rm:hover {
    color: var(--txt);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .menu {
    display: flex;
    flex-direction: column;
    padding: 4px 0;
  }
  .pick {
    text-align: left;
    background: none;
    border: 0;
    color: var(--txt);
    font: inherit;
    font-size: 12.5px;
    padding: 7px 12px;
    cursor: pointer;
  }
  .pick:hover,
  .pick:focus-visible {
    background: var(--panel2);
  }
</style>
