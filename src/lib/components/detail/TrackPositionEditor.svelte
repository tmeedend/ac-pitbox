<script lang="ts">
  // Placing a track (§6.5): by its town, searched from what its files name, or
  // by coordinates pasted from a map. Never placed without a pick — homonyms
  // are common, and a wrong town is a wrong weather the driver cannot see.
  import { untrack } from "svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import {
    parseCoordinates,
    placeName,
    searchPlaces,
    setTrackPosition,
    type PlaceFound,
    type TrackPosition,
    type UserPosition,
  } from "$lib/detail/trackPosition";

  interface Props {
    trackId: string;
    current: TrackPosition;
    onclose: () => void;
    /** After a save or a removal: the detail reads the position again. */
    onsaved: () => void;
  }
  let { trackId, current, onclose, onsaved }: Props = $props();

  let query = $state(untrack(() => current.search_from ?? ""));
  let found = $state<PlaceFound[] | null>(null);
  let searching = $state(false);
  let searchError = $state("");
  let pasted = $state("");
  /** What will be saved: the place picked, or the coordinates pasted — the
   * last one touched. */
  let choice = $state<UserPosition | null>(null);
  let saveError = $state("");

  async function search() {
    const q = query.trim();
    if (!q) return;
    searching = true;
    searchError = "";
    try {
      found = await searchPlaces(q, i18n.locale);
    } catch (e) {
      found = null;
      searchError = errorText(e);
    } finally {
      searching = false;
    }
  }
  // The town the files name is searched at once: most of the time, the
  // right answer is the first line.
  if (untrack(() => query)) void search();

  function pick(p: PlaceFound) {
    pasted = "";
    choice = { latitude: p.latitude, longitude: p.longitude, place: placeName(p) };
  }

  const parsed = $derived(pasted.trim() ? parseCoordinates(pasted) : null);
  function onpaste(text: string) {
    pasted = text;
    const p = text.trim() ? parseCoordinates(text) : null;
    choice = p ? { ...p, place: null } : null;
  }

  async function save(position: UserPosition | null) {
    saveError = "";
    try {
      await setTrackPosition(trackId, position);
      onsaved();
      onclose();
    } catch (e) {
      saveError = errorText(e);
    }
  }
</script>

<Modal title={t("detail.position.editTitle")} {onclose} width="480px" trapFocus>
  <div class="part">
    <span class="lbl">{t("detail.position.searchLabel")}</span>
    <form
      class="row"
      onsubmit={(e) => {
        e.preventDefault();
        void search();
      }}
    >
      <input class="input grow" bind:value={query} placeholder={t("detail.position.searchPlaceholder")} />
      <button class="btn" type="submit" disabled={searching || !query.trim()}>{t("detail.position.search")}</button>
    </form>
    {#if searching}
      <p class="note">{t("detail.position.searching")}</p>
    {:else if searchError}
      <p class="warnbox">{searchError}</p>
    {:else if found && !found.length}
      <p class="note">{t("detail.position.noPlace")}</p>
    {:else if found}
      <ul class="found">
        {#each found as p, i (i)}
          {@const on = choice?.place === placeName(p) && choice.latitude === p.latitude}
          <li>
            <button class="place" class:on type="button" onclick={() => pick(p)}>
              <span class="name">{p.name}</span>
              <span class="where">{[p.region, p.country].filter(Boolean).join(", ")}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>

  <div class="part">
    <span class="lbl">{t("detail.position.pasteLabel")}</span>
    <input
      class="input mono"
      value={pasted}
      placeholder="42.62678, 9.42038"
      title={t("detail.position.pasteHint")}
      oninput={(e) => onpaste(e.currentTarget.value)}
    />
    {#if pasted.trim() && !parsed}<p class="warnbox">{t("detail.position.pasteInvalid")}</p>{/if}
  </div>

  {#if saveError}<p class="errbox">{saveError}</p>{/if}

  {#snippet footer()}
    {#if current.source === "user"}
      <button class="btn left" type="button" onclick={() => void save(null)}>{t("detail.position.remove")}</button>
    {/if}
    <button class="btn" type="button" onclick={onclose}>{t("common.cancel")}</button>
    <button class="btn btn-primary" type="button" disabled={!choice} onclick={() => void save(choice)}>
      {t("detail.position.save")}
    </button>
  {/snippet}
</Modal>

<style>
  .part {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 14px;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  .grow {
    flex: 1;
  }
  .note {
    font-size: 11px;
    color: var(--muted);
  }
  .found {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: calc(30 * var(--vh));
    overflow-y: auto;
  }
  .place {
    width: 100%;
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 5px 8px;
    background: var(--panel2);
    border: 1px solid transparent;
    color: var(--txt2);
    text-align: left;
    cursor: pointer;
  }
  .place:hover {
    border-color: var(--line);
  }
  .place.on {
    border-color: var(--rosso);
  }
  .name {
    font-size: 12px;
  }
  .where {
    font-size: 11px;
    color: var(--muted);
  }
  .left {
    margin-right: auto;
  }
</style>
