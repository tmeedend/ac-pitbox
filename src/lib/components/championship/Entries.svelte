<script lang="ts">
  // The field (CHAMP§4, CHAMP§7): its shape in a banner, then the cars grouped
  // by team — a table per team under its name and colour, then the cars
  // without a team, then the guests (DISC§4.7) —, the player a line like the
  // others, marked; and beside them the library's teams the season does not
  // enter. By default a line shows the driver, the car and its livery, the AI
  // level; the other columns are in the columns menu — the hierarchy and the
  // balancing set those for the whole field. Every cell stays editable, and a
  // value typed by hand is remembered as such.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { flagFor, loadFlags } from "$lib/flags.svelte";
  import { listLibrary, type ModCard } from "$lib/library/library";
  import type { ChampionshipView, DriverCategory, Entry } from "$lib/championship/championship";
  import { addEntry, markHand, setPlayer } from "$lib/championship/edit";
  import { categoryOf, isMulticlass, levelOutsideBand, setCategory } from "$lib/championship/classes";
  import { carClassName, categoryName } from "$lib/championship/labels";
  import { FIELD_COLUMNS, fieldGroups, type FieldGroup } from "$lib/championship/field";
  import { edit } from "$lib/championship/open.svelte";
  import { AGGRESSION_MAX, AGGRESSION_MIN } from "$lib/launch/opponent";
  import { defaultPrefs, reconcilePrefs, toggleVisible, type ColumnsPrefs } from "$lib/tableColumns";
  import { loadSavedPrefs, saveTablePrefs } from "$lib/tablePrefs.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import ColumnsMenu from "$lib/components/ui/ColumnsMenu.svelte";
  import TeamsDialog from "./TeamsDialog.svelte";
  import HierarchyDialog from "./HierarchyDialog.svelte";
  import GeneratorDialog from "./GeneratorDialog.svelte";
  import CategoryBadge from "./CategoryBadge.svelte";
  import BalanceDialog from "./BalanceDialog.svelte";
  import CrewDialog from "./CrewDialog.svelte";
  import Frozen from "./Frozen.svelte";
  import FieldBanner from "./FieldBanner.svelte";
  import SavedTeams from "./SavedTeams.svelte";

  let { view }: { view: ChampionshipView } = $props();
  const c = $derived(view.championship);
  const multiclass = $derived(isMulticlass(view.ruleset));

  let cars = $state<ModCard[]>([]);
  let dialog = $state<"teams" | "hierarchy" | "generator" | "balance" | null>(null);
  // An entry with a result stays in the field (CHAMP§3.2); the generator,
  // which redraws every line but the player's, stays shut once another has one.
  const ran = $derived(new Set(view.locks.entries_with_results));
  const generatorFrozen = $derived(
    view.championship.entries.some((e) => !e.is_player && ran.has(e.id)) ? t("championship.frozen.entries") : null,
  );
  /** The entry whose crew is open (CHAMP§7.4). */
  let crewOf = $state<string | null>(null);
  const crews = $derived(view.ruleset.crew != null || c.entries.some((e) => e.crew.length > 0));

  /** `Auto` in the AI cells: the season's band decides (SETUP§2.9). */
  const AUTO = -1;

  // The class column exists only for a multiclass season.
  const columns = $derived(FIELD_COLUMNS.filter((col) => col.key !== "class" || multiclass));
  let prefs = $state<ColumnsPrefs>(defaultPrefs(FIELD_COLUMNS));
  const shows = (key: string) => columns.some((col) => col.key === key) && prefs.visible.includes(key);
  function toggleColumn(key: string) {
    prefs = toggleVisible(prefs, key);
    void saveTablePrefs("entries", prefs);
  }

  onMount(async () => {
    void loadFlags();
    loadSavedPrefs("entries")
      .then((saved) => (prefs = reconcilePrefs(saved, FIELD_COLUMNS)))
      .catch((e) => console.warn("field columns not read", e));
    try {
      cars = (await listLibrary())
        .filter((m) => m.kind === "Car")
        .sort((a, b) => (a.display_name ?? a.id_interne).localeCompare(b.display_name ?? b.id_interne));
    } catch (e) {
      console.warn("cars not listed", e);
    }
  });

  function change(id: string, f: (e: Entry) => void) {
    return edit((x) => {
      const e = x.entries.find((y) => y.id === id);
      if (e) f(e);
    });
  }

  const groups = $derived(fieldGroups(c.entries, view.teams, c.team_ids));
  const carName = (id: string) => view.cars[id]?.name ?? cars.find((m) => m.id_interne === id)?.display_name ?? id;
  /** The cars of a group, under its name: what a team runs. */
  const carsOf = (g: FieldGroup) => [...new Set(g.entries.map((e) => carName(e.car_id)))].join(" · ");

  /** A car without a team, the player's car by default, of `category` if given. */
  function addCar(category: DriverCategory | null) {
    void edit((x) => {
      const e = addEntry(x, x.entries.find((y) => y.is_player)?.car_id ?? cars[0]?.id_interne ?? "");
      if (category) setCategory(e, category);
    });
  }
</script>

<div class="tools">
  <button class="btn" type="button" onclick={() => (dialog = "hierarchy")}>{t("championship.entries.hierarchy")}</button>
  {#if view.ruleset.car_classes.length}
    <button class="btn" type="button" onclick={() => (dialog = "balance")}>{t("championship.entries.balance")}</button>
  {/if}
  <Frozen reason={generatorFrozen}
      ><button class="btn" type="button" disabled={!!generatorFrozen} onclick={() => (dialog = "generator")}
        >{t("championship.entries.generate")}</button
      ></Frozen
    >
  <button class="btn" type="button" onclick={() => (dialog = "teams")}>{t("championship.entries.teams")}</button>
  <span class="grow"></span>
  <ColumnsMenu
    items={columns.map((col) => ({ key: col.key, label: t(col.labelKey), fixed: col.fixed }))}
    visible={prefs.visible}
    ontoggle={toggleColumn}
  />
</div>

<FieldBanner {groups} ruleset={view.ruleset} onaddteam={() => (dialog = "teams")} onaddcar={addCar} />

<div class="cols">
  <div class="groups">
    {#each groups as g (g.kind === "team" ? g.team.id : g.kind)}
      <div class="gh">
        {#if g.kind === "team"}
          <span class="swatch" style:background={g.team.color}></span>
          <b>{g.team.name}</b>
        {:else}
          <b>{t(g.kind === "alone" ? "championship.field.noTeam" : "championship.field.guestsTitle")}</b>
        {/if}
        {#if g.entries.length}<span class="sub">{carsOf(g)}</span>{/if}
      </div>
      {#if g.entries.length}
        <div class="wrap">
          <table>
            <thead>
              <tr>
                <th>{t("championship.entries.driver")}</th>
                {#if shows("nationality")}<th>{t("championship.entries.nationality")}</th>{/if}
                {#if shows("team")}<th>{t("championship.entries.team")}</th>{/if}
                <th>{t("championship.entries.car")}</th>
                {#if shows("class")}<th>{t("championship.entries.class")}</th>{/if}
                {#if shows("ballast")}<th class="num">{t("championship.entries.ballast")}</th>{/if}
                {#if shows("restrictor")}<th class="num">{t("championship.entries.restrictor")}</th>{/if}
                {#if shows("ai")}<th class="num">{t("championship.entries.ai")}</th>{/if}
                {#if shows("aggression")}<th class="num">{t("championship.entries.aggression")}</th>{/if}
                <th></th>
              </tr>
            </thead>
            <tbody>
              {#each g.entries as e (e.id)}
                {@render row(e)}
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    {/each}
  </div>
  <SavedTeams {view} />
</div>

{#snippet row(e: Entry)}
  {@const flag = flagFor(e.nationality)}
  <tr class:me={e.is_player}>
    <td>
      {#if e.is_player}
        <span class="you">{t("championship.entries.you")}</span>
        <span class="sub mono">{t("championship.entries.player")}</span>
      {:else}
        <span class="named">
          {#if flag && !shows("nationality")}<img src={flag} alt="" />{/if}
          <input
            class="input cell-input"
            value={e.driver_name}
            placeholder={t("championship.entries.auto")}
            onchange={(ev) => void change(e.id, (x) => {
              x.driver_name = ev.currentTarget.value;
              markHand(x, "name");
            })}
          />
        </span>
      {/if}
      {#if crews}
        <button class="link crew" type="button" onclick={() => (crewOf = e.id)}>
          {t("championship.crew.drivers", { count: 1 + e.crew.length })}
        </button>
      {/if}
    </td>
    {#if shows("nationality")}
      <td>
        {#if !e.is_player}
          <span class="nat">
            {#if flag}<img src={flag} alt="" />{/if}
            <input
              class="input nat-input mono"
              value={e.nationality ?? ""}
              placeholder={t("championship.entries.nationality")}
              onchange={(ev) => void change(e.id, (x) => (x.nationality = ev.currentTarget.value.trim() || null))}
            />
          </span>
        {/if}
      </td>
    {/if}
    {#if shows("team")}
      <td>
        <select
          class="input cell-input"
          value={e.team_id ?? ""}
          onchange={(ev) => void change(e.id, (x) => (x.team_id = ev.currentTarget.value || null))}
        >
          <option value="">—</option>
          {#each view.teams as tm (tm.id)}<option value={tm.id}>{tm.name}</option>{/each}
        </select>
      </td>
    {/if}
    <td>
      <select
        class="input cell-input"
        value={e.car_id}
        onchange={(ev) => void change(e.id, (x) => {
          x.car_id = ev.currentTarget.value;
          x.skin = null;
          markHand(x, "car");
        })}
      >
        {#if !cars.some((m) => m.id_interne === e.car_id)}<option value={e.car_id}>{carName(e.car_id)}</option>{/if}
        {#each cars as m (m.id_interne)}<option value={m.id_interne}>{m.display_name ?? m.id_interne}</option>{/each}
      </select>
      <select
        class="input cell-input sub-select mono"
        value={e.skin ?? ""}
        onchange={(ev) => void change(e.id, (x) => {
          x.skin = ev.currentTarget.value || null;
          markHand(x, "skin");
        })}
      >
        <option value="">{t("championship.entries.anySkin")}</option>
        {#if e.skin && !(view.cars[e.car_id]?.skins ?? []).includes(e.skin)}<option value={e.skin}>{e.skin}</option>{/if}
        {#each view.cars[e.car_id]?.skins ?? [] as s (s)}<option value={s}>{s}</option>{/each}
      </select>
    </td>
    {#if shows("class")}
      {@const deduced = view.ruleset.car_classes.find((k) => k.id === view.deduced_classes[e.id])}
      <td>
        {#if view.ruleset.car_classes.length}
          <select
            class="input cell-input"
            value={e.car_class ?? ""}
            title={e.car_class ? t("championship.entries.classByHand") : t("championship.entries.classDeduced")}
            onchange={(ev) => void change(e.id, (x) => (x.car_class = ev.currentTarget.value || null))}
          >
            <option value="">
              {deduced ? t("championship.entries.classAuto", { name: carClassName(deduced) }) : "—"}
            </option>
            {#each view.ruleset.car_classes as cc (cc.id)}<option value={cc.id}>{carClassName(cc)}</option>{/each}
          </select>
        {/if}
        {#if view.ruleset.categories.length}
          <span class="cat-line">
            <CategoryBadge category={categoryOf(view.ruleset, e)} />
            <select
              class="input cell-input sub-select mono"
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
      </td>
    {/if}
    {#if shows("ballast")}
      <td class="num">
        <NumberStepper
          value={e.ballast}
          min={0}
          max={200}
          variant="compact"
          width={64}
          zeroDim
          onchange={(n: number) => void change(e.id, (x) => {
            x.ballast = n;
            markHand(x, "ballast");
          })}
        />
        {#if e.hand_edited.includes("ballast")}<span class="hand" title={t("championship.entries.byHand")}>•</span>{/if}
      </td>
    {/if}
    {#if shows("restrictor")}
      <td class="num">
        <NumberStepper
          value={e.restrictor}
          min={0}
          max={100}
          variant="compact"
          width={64}
          zeroDim
          onchange={(n: number) => void change(e.id, (x) => {
            x.restrictor = n;
            markHand(x, "restrictor");
          })}
        />
        {#if e.hand_edited.includes("restrictor")}<span class="hand" title={t("championship.entries.byHand")}>•</span>{/if}
      </td>
    {/if}
    {#if shows("ai")}
      <td class="num">
        {#if !e.is_player}
          <NumberStepper
            value={e.ai_level ?? AUTO}
            min={40}
            max={100}
            variant="compact"
            width={64}
            emptyValue={AUTO}
            emptyStart={c.settings.ai_level}
            onchange={(n: number) => void change(e.id, (x) => (x.ai_level = n === AUTO ? null : n))}
          />
          {#if levelOutsideBand(view.ruleset, e)}<span class="hand" title={t("championship.entries.levelOutsideBand")}>!</span>{/if}
        {/if}
      </td>
    {/if}
    {#if shows("aggression")}
      <td class="num">
        {#if !e.is_player}
          <NumberStepper
            value={e.aggression ?? AUTO}
            min={AGGRESSION_MIN}
            max={AGGRESSION_MAX}
            variant="compact"
            width={64}
            emptyValue={AUTO}
            emptyStart={c.settings.aggression}
            onchange={(n: number) => void change(e.id, (x) => (x.aggression = n === AUTO ? null : n))}
          />
        {/if}
      </td>
    {/if}
    <td class="act">
      {#if !e.is_player}
        <button class="btn btn-ghost drive" type="button" onclick={() => void edit((x) => setPlayer(x, e.id))}>
          {t("championship.entries.makePlayer")}
        </button>
      {/if}
      <button
        class="link"
        type="button"
        title={t("championship.entries.guestHint")}
        aria-pressed={e.guest ?? false}
        onclick={() => void change(e.id, (x) => (x.guest = !x.guest))}
      >
        {t(e.guest ? "championship.entries.unguest" : "championship.entries.makeGuest")}
      </button>
      <Frozen reason={ran.has(e.id) ? t("championship.frozen.entry") : null}>
        <button
          class="link"
          type="button"
          title={ran.has(e.id) ? undefined : t("championship.entries.remove")}
          disabled={ran.has(e.id)}
          onclick={() => void edit((x) => (x.entries = x.entries.filter((y) => y.id !== e.id)))}>✕</button
        >
      </Frozen>
    </td>
  </tr>
{/snippet}

{#if crewOf}
  <CrewDialog {view} entryId={crewOf} onclose={() => (crewOf = null)} />
{/if}
{#if dialog === "teams"}
  <TeamsDialog {view} onclose={() => (dialog = null)} />
{:else if dialog === "hierarchy"}
  <HierarchyDialog {view} onclose={() => (dialog = null)} />
{:else if dialog === "balance"}
  <BalanceDialog {view} onclose={() => (dialog = null)} />
{:else if dialog === "generator"}
  <GeneratorDialog {view} {cars} onclose={() => (dialog = null)} />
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
  /* The groups, and the saved teams beside them. */
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 280px;
    gap: 18px;
    align-items: start;
  }
  .groups {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .gh {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 10px;
    color: var(--txt);
  }
  .gh b {
    font-weight: 600;
  }
  .gh .sub {
    display: inline;
    margin: 0;
  }
  .named {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .named img {
    width: 18px;
    height: 12px;
    object-fit: cover;
  }
  .drive {
    font-size: 11px;
  }
  .wrap {
    border: 1px solid var(--line);
    background: var(--panel2);
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }
  th {
    font-family: var(--mono);
    font-size: 9px;
    letter-spacing: 1px;
    text-transform: uppercase;
    color: var(--muted);
    font-weight: 400;
    text-align: left;
    padding: 8px 10px;
    border-bottom: 1px solid var(--line);
  }
  td {
    padding: 6px 10px;
    border-bottom: 1px solid var(--line);
    color: var(--txt2);
    vertical-align: top;
  }
  .num {
    text-align: right;
    white-space: nowrap;
    width: 1%;
  }
  tr.me td {
    background: var(--rosso-dim);
  }
  .you {
    color: var(--txt);
  }
  .sub {
    display: block;
    font-size: 9px;
    letter-spacing: 1px;
    color: var(--muted);
    margin-top: 2px;
  }
  .cell-input {
    width: 100%;
    min-width: 120px;
  }
  .sub-select {
    margin-top: 4px;
    font-size: 10px;
  }
  .nat {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
  }
  .nat img {
    width: 18px;
    height: 12px;
    object-fit: cover;
  }
  .nat-input {
    width: 140px;
    font-size: 10px;
  }

  .swatch {
    flex: none;
    width: 10px;
    height: 10px;
  }
  .hand {
    color: var(--yellow);
    margin-left: 3px;
  }
  .cat-line {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .act {
    white-space: nowrap;
    text-align: right;
    width: 1%;
  }
  .crew {
    display: block;
    padding: 2px 0 0;
  }
  .link {
    background: none;
    border: none;
    padding: 0 0 0 8px;
    font-size: 11px;
    color: var(--muted);
    cursor: pointer;
    text-decoration: underline;
  }
  .link:disabled {
    color: var(--faint);
    cursor: not-allowed;
  }
</style>
