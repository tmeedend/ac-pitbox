<script lang="ts">
  // The field (CHAMP§4, CHAMP§7): its shape in a banner, then the cars grouped
  // by team — under its name and colour, then the cars without a team, then
  // the guests (DISC§4.7) —, the player a line like the others, marked; and
  // beside them the sheet of the car looked at. The lines are the session
  // screen's own table (`OpponentTable`); what only a championship has, the
  // class and the crew, is its extra cell. A value typed by hand is remembered
  // as such.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { hasOwnDriver } from "$lib/driver/driverOverride.svelte";
  import { gameCountries, gameCountry, loadFlags, withCountryLabels } from "$lib/flags.svelte";
  import { withClassLabels } from "$lib/library/carClasses.svelte";
  import { buildCardIndex, filterDefs, type FilterMap } from "$lib/library/filters";
  import { listLibrary, previewSrc, type ModCard } from "$lib/library/library";
  import { onLibraryChange } from "$lib/library/libraryVersion.svelte";
  import { idsBetween } from "$lib/library/selection";
  import { listModSkins } from "$lib/launch/launch";
  import { CarSkins } from "$lib/launch/carSkins.svelte";
  import type { OpponentColumn } from "$lib/launch/opponent";
  import { BALLAST_MAX } from "$lib/launch/playerHandicap.svelte";
  import {
    championshipCarClasses,
    disciplineFits,
    saveChampionship,
    type Championship,
    type ChampionshipView,
    type DriverCategory,
    type Entry,
  } from "$lib/championship/championship";
  import { addEntry, putAllBack, setPlayer, takeOut, type TakenOut } from "$lib/championship/edit";
  import { categoryOf, isMulticlass, levelOutsideBand, setCategory } from "$lib/championship/classes";
  import { carClassName, categoryName } from "$lib/championship/labels";
  import { FIELD_COLUMNS, fieldGroups, fieldRow, lotOf, patchEntry, putCar, putCars, type FieldGroup } from "$lib/championship/field";
  import { edit } from "$lib/championship/open.svelte";
  import { ofEra, carFits, type Fit } from "$lib/championship/wizard";
  import { defaultPrefs, reconcilePrefs, toggleVisible, type ColumnsPrefs } from "$lib/tableColumns";
  import { loadSavedPrefs, saveTablePrefs } from "$lib/tablePrefs.svelte";
  import CarSheet from "$lib/components/launch/CarSheet.svelte";
  import OpponentPicker from "$lib/components/launch/OpponentPicker.svelte";
  import OpponentTable from "$lib/components/launch/OpponentTable.svelte";
  import ColumnsMenu from "$lib/components/ui/ColumnsMenu.svelte";
  import ImageSelectDropdown from "$lib/components/ui/ImageSelectDropdown.svelte";
  import TeamsDialog from "./TeamsDialog.svelte";
  import HierarchyDialog from "./HierarchyDialog.svelte";
  import GeneratorDialog from "./GeneratorDialog.svelte";
  import CategoryBadge from "./CategoryBadge.svelte";
  import BalanceDialog from "./BalanceDialog.svelte";
  import CrewDialog from "./CrewDialog.svelte";
  import Frozen from "./Frozen.svelte";
  import FieldSelection from "./FieldSelection.svelte";
  import FieldBanner from "./FieldBanner.svelte";
  import SavedTeams from "./SavedTeams.svelte";

  let { view }: { view: ChampionshipView } = $props();
  const c = $derived(view.championship);
  const multiclass = $derived(isMulticlass(view.ruleset));

  let cars = $state<ModCard[]>([]);
  let dialog = $state<"teams" | "saved" | "hierarchy" | "generator" | "balance" | "car" | null>(null);
  // An entry with a result stays in the field (CHAMP§3.2); the generator,
  // which redraws every line but the player's, stays shut once another has one.
  const ran = $derived(new Set(view.locks.entries_with_results));
  const generatorFrozen = $derived(
    view.championship.entries.some((e) => !e.is_player && ran.has(e.id)) ? t("championship.frozen.entries") : null,
  );
  /** The entry whose crew is open (CHAMP§7.4). */
  let crewOf = $state<string | null>(null);
  const crews = $derived(view.ruleset.crew != null || c.entries.some((e) => e.crew.length > 0));

  // The class column exists only for a multiclass season.
  const columns = $derived(FIELD_COLUMNS.filter((col) => col.key !== "class" || multiclass));
  let prefs = $state<ColumnsPrefs>(defaultPrefs(FIELD_COLUMNS));
  const shows = (key: string) => columns.some((col) => col.key === key) && prefs.visible.includes(key);
  /** The shared table's columns, by the key the menu keeps them under. */
  const SHARED: Record<string, OpponentColumn> = {
    nationality: "nationality",
    ratio: "ratio",
    ai: "strength",
    aggression: "aggression",
    ballast: "ballast",
    restrictor: "restrictor",
  };
  const hidden = $derived(new Set(Object.keys(SHARED).filter((k) => !shows(k)).map((k) => SHARED[k])));
  const minWidth = $derived(504 + (crews ? 90 : 0) + (shows("class") ? 170 : 0) + (shows("nationality") ? 80 : 0) + (6 - hidden.size) * 90);
  function toggleColumn(key: string) {
    prefs = toggleVisible(prefs, key);
    void saveTablePrefs("entries", prefs);
  }

  async function readCars() {
    try {
      cars = (await listLibrary())
        .filter((m) => m.kind === "Car")
        .sort((a, b) => (a.display_name ?? a.id_interne).localeCompare(b.display_name ?? b.id_interne));
    } catch (e) {
      console.warn("cars not listed", e);
    }
  }
  onMount(() => {
    void loadFlags();
    loadSavedPrefs("entries")
      .then((saved) => (prefs = reconcilePrefs(saved, FIELD_COLUMNS)))
      .catch((e) => console.warn("field columns not read", e));
    void readCars();
  });
  onLibraryChange(() => void readCars());

  function change(id: string, f: (e: Entry) => void) {
    return edit((x) => {
      const e = x.entries.find((y) => y.id === id);
      if (e) f(e);
    });
  }

  const groups = $derived(fieldGroups(c.entries, view.teams, c.team_ids));
  /** The season's own: the library's others come in by « Saved teams… ». */
  const seasonTeams = $derived(groups.flatMap((g) => (g.kind === "team" ? [g.team] : [])));
  const carName = (id: string) => view.cars[id]?.name ?? cars.find((m) => m.id_interne === id)?.display_name ?? id;
  /** What these entries run: a group's, under its name, or those ticked. */
  const carsOf = (entries: Entry[]) => [...new Set(entries.map((e) => carName(e.car_id)))].join(" · ");
  const country = (raw: string) => gameCountry(raw)?.name ?? raw;

  const defs = withClassLabels(withCountryLabels(filterDefs("Car")));
  const playerCar = $derived(c.entries.find((e) => e.is_player)?.car_id ?? null);
  const index = $derived(buildCardIndex(cars, defs, true, hasOwnDriver, playerCar));
  const skins = new CarSkins();
  $effect(() => skins.want(c.entries.map((e) => e.car_id)));

  // The car looked at: the player's until another is.
  let looked = $state<string | null>(null);
  const shown = $derived(c.entries.find((e) => e.id === looked) ?? c.entries.find((e) => e.is_player) ?? c.entries[0]);
  const shownSkins = $derived(shown ? (skins.byCar[shown.car_id] ?? []) : []);

  // The cars ticked, to change several at once (CHAMP§7). Looking at a car
  // leaves them ticked; one gone from the field is no longer among them.
  let ticked = $state<Set<string>>(new Set());
  const picked = $derived(groups.flatMap((g) => g.entries).filter((e) => ticked.has(e.id)));
  const lot = $derived(lotOf(picked, ran));
  /** Where a Shift+click range starts: the last car ticked. */
  let anchor: string | null = null;
  function pick(id: string, range: boolean) {
    const ids = groups.flatMap((g) => g.entries.map((e) => e.id));
    const between = range ? idsBetween(ids, anchor, id) : null;
    const next = new Set(ticked);
    if (between) for (const x of between) next.add(x);
    else if (!next.delete(id)) next.add(id);
    ticked = next;
    anchor = id;
  }
  const tickedIn = (g: FieldGroup) => g.entries.filter((e) => ticked.has(e.id)).length;
  /** A group's own tick: all of it, or none when it already is. */
  function pickGroup(g: FieldGroup) {
    const all = tickedIn(g) === g.entries.length;
    const next = new Set(ticked);
    for (const e of g.entries) {
      if (all) next.delete(e.id);
      else next.add(e.id);
    }
    ticked = next;
  }

  async function replacePicked(ids: ReadonlySet<string>, carId: string) {
    let liveries: string[] = [];
    try {
      liveries = (await listModSkins(carId)).map((s) => s.id);
    } catch (e) {
      console.warn("liveries not read", carId, e);
    }
    void edit((x) => putCars(x.entries, ids, carId, liveries));
  }

  /** One change to several entries, saved once. */
  function changeAll(entries: Entry[], f: (e: Entry) => void) {
    const ids = new Set(entries.map((e) => e.id));
    void edit((x) => x.entries.filter((e) => ids.has(e.id)).forEach(f));
  }

  /** The last cars taken out, until others are or the generator opens. Set and
   * cleared once saved: a removal that failed is not announced, an undo that
   * failed is still offered. */
  let removed = $state.raw<{ cars: TakenOut[]; text: string } | null>(null);
  /** Saves, then `done`; a save that failed takes the change off the screen. */
  const saveThen = (done: () => void, back: (x: Championship) => void) => async (x: Championship) => {
    try {
      await saveChampionship(x);
    } catch (e) {
      back(view.championship);
      throw e;
    }
    done();
  };
  const idsOf = (cars: TakenOut[]) => new Set(cars.map((o) => o.entry.id));
  function remove(entries: Entry[]) {
    const [e] = entries;
    const text =
      entries.length > 1
        ? t("championship.entries.removedMany", { count: entries.length })
        : t("championship.entries.removed", { name: view.drivers[e.id] || carName(e.car_id) });
    const ids = new Set(entries.map((x) => x.id));
    let cars: TakenOut[] = [];
    void edit(
      (x) => (cars = structuredClone(takeOut(x, ids))),
      saveThen(
        () => (removed = { cars, text }),
        (x) => putAllBack(x, cars),
      ),
    );
  }
  function undoRemove() {
    const out = removed;
    if (!out) return;
    looked = out.cars[0].entry.id;
    void edit(
      (x) => putAllBack(x, out.cars),
      saveThen(
        () => {
          if (removed === out) removed = null;
        },
        (x) => void takeOut(x, idsOf(out.cars)),
      ),
    );
  }
  /** Why the player's car is not let go of, nor made a guest (CHAMP§7). */
  const yours = (e: Entry) => (e.is_player ? t("championship.entries.yourCar") : null);

  /** A car without a team, the player's car by default, of `category` if given. */
  function addCar(category: DriverCategory | null) {
    void edit((x) => {
      const e = addEntry(x, x.entries.find((y) => y.is_player)?.car_id ?? cars[0]?.id_interne ?? "");
      if (category) setCategory(e, category);
      looked = e.id;
    });
  }

  // The car picker, narrowed to what goes with the season: the cars its
  // ruleset's classes take, else its discipline's.
  let filters = $state<FilterMap>({});
  let pinned = $state<string[]>([]);
  let query = $state("");
  let fit = $state<Fit | null>(null);
  let members = $state<Record<string, string> | null>(null);
  /** The entries the picker is open for: the car looked at, or those ticked. */
  let replacing = $state.raw<Entry[]>([]);
  async function pickCar(entries: Entry[]) {
    replacing = entries;
    const { discipline, car_classes } = view.ruleset;
    try {
      if (car_classes.length) {
        members = await championshipCarClasses(cars.map((m) => m.id_interne), $state.snapshot(car_classes));
      } else if (discipline) fit = (await disciplineFits()).disciplines[discipline] ?? null;
    } catch (e) {
      console.warn("cars of the season not told apart", e);
    }
    dialog = "car";
  }
  const goes = $derived.by(() => {
    if (members) return (m: ModCard) => m.id_interne in members!;
    if (fit) return (m: ModCard) => carFits(m, fit!);
    return null;
  });
</script>

<div class="tools">
  <button class="btn" type="button" onclick={() => (dialog = "teams")}>{t("championship.entries.teams")}</button>
  <button class="btn" type="button" onclick={() => (dialog = "saved")}>{t("championship.field.savedTeamsOpen")}</button>
  <Frozen reason={generatorFrozen}
      ><button class="btn" type="button" disabled={!!generatorFrozen} onclick={() => {
          removed = null;
          dialog = "generator";
        }}
        >{t("championship.entries.generate")}</button
      ></Frozen
    >
  <button class="btn" type="button" onclick={() => (dialog = "hierarchy")}>{t("championship.entries.hierarchy")}</button>
  {#if view.ruleset.car_classes.length}
    <button class="btn" type="button" onclick={() => (dialog = "balance")}>{t("championship.entries.balance")}</button>
  {/if}
  <span class="grow"></span>
  <ColumnsMenu
    items={columns.map((col) => ({ key: col.key, label: t(col.labelKey), fixed: col.fixed }))}
    visible={prefs.visible}
    ontoggle={toggleColumn}
  />
</div>

<FieldBanner {groups} ruleset={view.ruleset} onaddteam={() => (dialog = "teams")} onaddcar={addCar} />

<div class="cols">
  <div class="left">
    <div class="groups">
      <div style:min-width="{minWidth}px">
        {#each groups as g (g.kind === "team" ? g.team.id : g.kind)}
          <section>
            <div class="gh">
              {#if g.entries.length}
                {@const n = tickedIn(g)}
                <input
                  class="all"
                  type="checkbox"
                  aria-label={g.kind === "team"
                    ? g.team.name
                    : t(g.kind === "alone" ? "championship.field.noTeam" : "championship.field.guestsTitle")}
                  checked={n === g.entries.length}
                  indeterminate={n > 0 && n < g.entries.length}
                  onchange={() => pickGroup(g)}
                />
              {/if}
              {#if g.kind === "team"}
                <span class="swatch" style:background={g.team.color}></span>
                <b>{g.team.name}</b>
              {:else}
                <b>{t(g.kind === "alone" ? "championship.field.noTeam" : "championship.field.guestsTitle")}</b>
              {/if}
              {#if g.entries.length}<span class="sub">{carsOf(g.entries)}</span>{/if}
            </div>
            {#if g.entries.length}
              {#snippet extra(i: number | null)}
                {@render own(i === null ? null : g.entries[i])}
              {/snippet}
              {@const at = (e: Entry | undefined) => (e && g.entries.includes(e) ? g.entries.indexOf(e) : null)}
              <OpponentTable
                opponents={g.entries.map((e) => fieldRow(e, country))}
                carPool={cars}
                skinsByCarId={skins.byCar}
                {index}
                nationalityList={gameCountries()}
                {hidden}
                {extra}
                you={at(g.entries.find((e) => e.is_player))}
                current={at(shown)}
                onlook={(i) => (looked = g.entries[i].id)}
                picked={new Set(g.entries.flatMap((e, i) => (ticked.has(e.id) ? [i] : [])))}
                onpick={(i, range) => pick(g.entries[i].id, range)}
                onsetlevel={(i, ai_level) => void change(g.entries[i].id, (x) => patchEntry(x, { ai_level }))}
                onsetaggression={(i, aggression) => void change(g.entries[i].id, (x) => patchEntry(x, { aggression }))}
                onsetcell={(i, patch) => void change(g.entries[i].id, (x) => patchEntry(x, patch))}
              />
            {/if}
          </section>
        {/each}
      </div>
    </div>
    {#if picked.length}
      <FieldSelection
        count={picked.length}
        cars={carsOf(picked)}
        {lot}
        teams={seasonTeams}
        onteam={(id) => changeAll(picked, (e) => (e.team_id = id))}
        onguests={(g) => changeAll(g.entries, (e) => (e.guest = g.guest))}
        onremove={() => remove(lot.removable)}
        onclear={() => (ticked = new Set())}
        onreplace={() => void pickCar(picked)}
      />
    {/if}
  </div>

  {#if shown}
    {@const e = shown}
    <aside class="side">
      <CarSheet
        car={cars.find((m) => m.id_interne === e.car_id) ?? null}
        name={carName(e.car_id)}
        sub={view.teams.find((tm) => tm.id === e.team_id)?.name ?? null}
        seats={[
          {
            player: e.is_player,
            driver: e.driver_name.trim() || null,
            car: null,
            livery: shownSkins.find((s) => s.id === e.skin) ?? null,
          },
        ]}
      >
        {#snippet livery()}
          <ImageSelectDropdown
            label={t("launch.carSheet.livery")}
            options={[
              { id: "", name: t("championship.entries.anySkin"), image: null },
              ...shownSkins.map((s) => ({ id: s.id, name: s.name, image: previewSrc(s.livery ?? s.preview) })),
            ]}
            selectedId={e.skin ?? ""}
            placeholder={e.skin ?? ""}
            emptyText={t("session.noSkinsAvailable")}
            onselect={(id) => void change(e.id, (x) => patchEntry(x, { car_skin: id || null }))}
          />
        {/snippet}
        {#snippet actions()}
          <label class="team">
            <span class="lbl-key">{t("championship.entries.team")}</span>
            <select
              class="input"
              value={e.team_id ?? ""}
              onchange={(ev) => {
                const id = ev.currentTarget.value || null;
                void change(e.id, (x) => (x.team_id = id));
              }}
            >
              <option value="">—</option>
              {#each seasonTeams as tm (tm.id)}<option value={tm.id}>{tm.name}</option>{/each}
            </select>
          </label>
          <button class="btn" type="button" onclick={() => void pickCar([e])}>{t("launch.carSheet.replace")}</button>
          <Frozen fill reason={yours(e)}>
            <button class="btn" type="button" disabled={e.is_player} onclick={() => void edit((x) => setPlayer(x, e.id))}
              >{t("launch.carSheet.drive")}</button
            >
          </Frozen>
          <!-- A player already a guest, in an older season, can still be classified. -->
          <Frozen fill reason={e.guest ? null : yours(e)}>
            <button
              class="btn"
              type="button"
              title={e.is_player ? undefined : t("championship.entries.guestHint")}
              aria-pressed={e.guest ?? false}
              disabled={e.is_player && !e.guest}
              onclick={() => void change(e.id, (x) => (x.guest = !x.guest))}
              >{t(e.guest ? "championship.entries.unguest" : "championship.entries.makeGuest")}</button
            >
          </Frozen>
          <div class="out">
            <Frozen fill reason={yours(e) ?? (ran.has(e.id) ? t("championship.frozen.entry") : null)}>
              <button class="btn" type="button" disabled={e.is_player || ran.has(e.id)} onclick={() => remove([e])}
                >{t("championship.entries.remove")}</button
              >
            </Frozen>
            <!-- Its room is kept: nothing moves when it comes. -->
            <div class="undo" role="status">
              {#if removed}
                <span title={removed.text}>{removed.text}</span>
                <button class="link" type="button" onclick={undoRemove}>{t("championship.entries.undoRemove")}</button>
              {/if}
            </div>
          </div>
        {/snippet}
      </CarSheet>
    </aside>
  {/if}
</div>

<!-- What only a championship has: the crew, the class and the category, and
     what is worth a mark. `null`: the header. -->
{#snippet own(e: Entry | null)}
  {#if crews}
    <span class="crew lbl-key">
      {#if e}
        <button
          class="link"
          type="button"
          onclick={(ev) => {
            ev.stopPropagation();
            crewOf = e.id;
          }}>{t("championship.crew.drivers", { count: 1 + e.crew.length })}</button
        >
      {/if}
    </span>
  {/if}
  {#if shows("class")}
    {#if !e}
      <span class="class lbl-key">{t("championship.entries.class")}</span>
    {:else}
      {@const deduced = view.ruleset.car_classes.find((k) => k.id === view.deduced_classes[e.id])}
      <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
      <span class="class" onclick={(ev) => ev.stopPropagation()} onkeydown={(ev) => ev.stopPropagation()}>
        {#if view.ruleset.car_classes.length}
          <select
            class="input"
            value={e.car_class ?? ""}
            title={e.car_class ? t("championship.entries.classByHand") : t("championship.entries.classDeduced")}
            onchange={(ev) => {
              const id = ev.currentTarget.value || null;
              void change(e.id, (x) => (x.car_class = id));
            }}
          >
            <option value="">
              {deduced ? t("championship.entries.classAuto", { name: carClassName(deduced) }) : "—"}
            </option>
            {#each view.ruleset.car_classes as cc (cc.id)}<option value={cc.id}>{carClassName(cc)}</option>{/each}
          </select>
        {/if}
        {#if view.ruleset.categories.length}
          <span class="cat">
            <CategoryBadge category={categoryOf(view.ruleset, e)} />
            <select
              class="input"
              value={e.category ?? ""}
              onchange={(ev) => {
                const cat = view.ruleset.categories.find((k) => k.id === ev.currentTarget.value);
                void change(e.id, (x) => setCategory(x, cat));
              }}
            >
              <option value="">—</option>
              {#each view.ruleset.categories as k (k.id)}<option value={k.id}>{categoryName(k)}</option>{/each}
            </select>
          </span>
        {/if}
      </span>
    {/if}
  {/if}
  <span class="marks">
    {#if e && !e.is_player && levelOutsideBand(view.ruleset, e)}
      <span title={t("championship.entries.levelOutsideBand")}>!</span>
    {/if}
    {#if e && e.ballast + (view.success_ballast[e.id] ?? 0) > BALLAST_MAX}
      <span title={t("championship.entries.ballastBeyond", { max: BALLAST_MAX })}>!</span>
    {/if}
    {#if e && (["ballast", "restrictor"] as const).some((k) => shows(k) && e.hand_edited.includes(k))}
      <span title={t("championship.entries.handicapByHand")}>•</span>
    {/if}
  </span>
{/snippet}

{#if crewOf}
  <CrewDialog {view} entryId={crewOf} onclose={() => (crewOf = null)} />
{/if}
{#if dialog === "teams"}
  <TeamsDialog {view} onclose={() => (dialog = null)} />
{:else if dialog === "saved"}
  <SavedTeams {view} onclose={() => (dialog = null)} />
{:else if dialog === "hierarchy"}
  <HierarchyDialog {view} onclose={() => (dialog = null)} />
{:else if dialog === "balance"}
  <BalanceDialog {view} onclose={() => (dialog = null)} />
{:else if dialog === "generator"}
  <GeneratorDialog {view} {cars} onclose={() => (dialog = null)} />
{:else if dialog === "car" && replacing.length}
  {@const e = replacing[0]}
  {@const several = replacing.length > 1}
  <OpponentPicker
    pool={cars}
    mode="replace"
    bind:filters
    bind:pinned
    bind:query
    perfRefId={playerCar}
    slotNumber={c.entries.findIndex((x) => x.id === e.id) + 1}
    slotCount={replacing.length}
    currentCarId={replacing.every((x) => x.car_id === e.car_id) ? e.car_id : null}
    prefilter={goes ? { label: t("championship.wizard.fitsSeason"), test: goes } : undefined}
    era={view.ruleset.season != null
      ? { label: t("championship.wizard.otherEras"), test: (m) => ofEra(m.year, view.ruleset.season) }
      : undefined}
    onadd={() => {}}
    onreplace={(carId) => {
      dialog = null;
      if (several) void replacePicked(new Set(replacing.map((x) => x.id)), carId);
      else void change(e.id, (x) => putCar(x, carId));
    }}
    onclose={() => (dialog = null)}
  />
{/if}

<style>
  .tools {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .grow {
    flex: 1;
  }
  /* The groups, and the sheet of the car looked at beside them. */
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 280px;
    gap: 18px;
    align-items: start;
  }
  .side {
    position: sticky;
    top: 0;
    padding: 14px;
    border: 1px solid var(--line);
    background: var(--panel2);
  }
  /* The room the tab really has (`ChampionshipScreen`'s container): too
     narrow for both, the sheet goes above the lines. */
  @container (max-width: 820px) {
    .cols {
      grid-template-columns: minmax(0, 1fr);
    }
    .side {
      position: static;
      order: -1;
      width: 100%;
      max-width: 360px;
      box-sizing: border-box;
    }
  }
  .left {
    min-width: 0;
  }
  .groups {
    min-width: 0;
    overflow-x: auto;
  }
  section {
    margin-bottom: 12px;
    border: 1px solid var(--line);
  }
  /* One header for the whole field: every group's columns are the same. */
  section:has(:global(.oppo-th)) ~ section :global(.oppo-th) {
    display: none;
  }
  /* Only the car's name shrinks: each row shrank its cells to their own text,
     and the columns no longer stood under one another. */
  section :global(.oppo-row > :not(.oppo-n)) {
    flex: none;
  }
  /* The page scrolls, not each team. */
  section :global(.oppo-rows) {
    max-height: none;
  }
  .gh {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    color: var(--txt);
  }
  .gh b {
    font-weight: 600;
    white-space: nowrap;
  }
  .sub {
    color: var(--muted);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* In line with the rows' own. */
  .all {
    flex: none;
    width: 15px;
    height: 15px;
    margin: 0;
  }
  .swatch {
    flex: none;
    width: 10px;
    height: 10px;
  }
  .crew {
    flex: none;
    width: 80px;
  }
  .class {
    flex: none;
    width: 160px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    cursor: default;
  }
  .class select {
    width: 100%;
    min-width: 0;
    font-size: 11px;
    padding: 1px 4px;
  }
  .cat {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .marks {
    flex: none;
    width: 14px;
    color: var(--yellow);
  }
  .team {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  /* Removing stands apart from what is clicked every day. */
  .out {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 8px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
  }
  .undo {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 18px;
    font-size: 12px;
    color: var(--muted);
  }
  .undo span {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .undo .link {
    flex: none;
    font-size: 12px;
    color: var(--txt);
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    font-size: 11px;
    color: var(--muted);
    cursor: pointer;
    text-decoration: underline;
  }
</style>
