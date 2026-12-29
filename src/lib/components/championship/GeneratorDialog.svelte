<script lang="ts">
  // The entry generator (CHAMP§7.1): the player's car against a pool drawn
  // from the library — the same car, the same brand and class, the same
  // category, or a set chosen by hand. The draw is the creation wizard's
  // (`drawField`): a team runs one car. Drawing again replaces the opponents;
  // lines typed into are only replaced once confirmed.
  import { untrack } from "svelte";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import type { ModCard } from "$lib/library/library";
  import { listModSkins } from "$lib/launch/launch";
  import { nearFirst } from "$lib/launch/gridRules";
  import { carPerf } from "$lib/detail/carSpecs";
  import { carClassOf } from "$lib/championship/classes";
  import {
    carLiveries,
    championshipCarClasses,
    generatorPool,
    type ChampionshipView,
    type Generator,
    type PoolMode,
  } from "$lib/championship/championship";
  import { fillCrews } from "$lib/championship/edit";
  import { carsPerTeam, drawField, planOfSize, seasonEntries, teamCars } from "$lib/championship/fieldDraw";
  import { generatorOf } from "$lib/championship/generator";
  import { closestYearFirst, defaultPlayerCategory, fieldPlanOf, liveryOrder } from "$lib/championship/wizard";
  import { edit } from "$lib/championship/open.svelte";
  import { carClassName, POOL_KEYS } from "$lib/championship/labels";
  import Modal from "$lib/components/ui/Modal.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let { view, cars, onclose }: { view: ChampionshipView; cars: ModCard[]; onclose: () => void } = $props();
  const c = $derived(view.championship);

  // The dialog starts from what the season holds when it opens; it does not
  // follow later changes of the view, which it makes itself.
  const start = untrack(() => generatorOf(view.championship));
  let mode = $state<PoolMode["type"]>(start.mode.type);
  let manual = $state<string[]>(start.mode.type === "manual" ? start.mode.car_ids : []);
  let opponents = $state(start.opponents);
  let playerCar = $state(start.player_car || untrack(() => cars[0]?.id_interne) || "");
  let error = $state<string | null>(null);
  let busy = $state(false);

  // A season whose real field is per car class is drawn class by class
  // (CHAMP§14.1bis): a count each, from the list as it stands, else the field's.
  const field = untrack(() => view.ruleset.real?.field);
  const plan = field?.classes ? untrack(() => fieldPlanOf(view.ruleset.categories, field, 0)) : null;
  const classes = plan ? untrack(() => view.ruleset.car_classes.filter((k) => k.id in plan.counts)) : [];
  let counts = $state<Record<string, number>>(
    untrack(() =>
      Object.fromEntries(
        classes.map((k) => [
          k.id,
          c.entries.filter((e) => carClassOf(view.ruleset, e, view.deduced_classes)?.id === k.id).length || plan!.counts[k.id],
        ]),
      ),
    ),
  );
  const poolMode = $derived<PoolMode>(mode === "manual" ? { type: "manual", car_ids: manual } : ({ type: mode } as PoolMode));
  const generator = $derived<Generator>({
    mode: poolMode,
    opponents: plan ? Math.max(0, Object.values(counts).reduce((a, b) => a + b, 0) - 1) : opponents,
    player_car: playerCar,
    player_skin: c.entries.find((e) => e.is_player && e.car_id === playerCar)?.skin ?? null,
  });
  /** The pool and its cars' classes; read again by the draw itself, never
   * taken from what the screen has loaded so far. */
  async function readPool(g: Generator) {
    const ids = await generatorPool(g);
    return { ids, of: await championshipCarClasses([...ids, g.player_car], $state.snapshot(view.ruleset.car_classes)) };
  }
  let shown = $state<Awaited<ReturnType<typeof readPool>> | null>(null);
  $effect(() => {
    if (!plan) return;
    // Not `generator`: a class's count does not change the pool, and reading it
    // costs every car's liveries.
    const g: Generator = { mode: $state.snapshot(poolMode), opponents: 0, player_car: playerCar, player_skin: null };
    let current = true;
    readPool(g)
      .then((x) => current && (shown = x))
      .catch((e) => (error = errorText(e)));
    return () => (current = false);
  });
  const lacks = (classId: string) => !!shown && !shown.ids.some((id) => shown!.of[id] === classId);

  async function draw() {
    const g = $state.snapshot(generator);
    const typed = c.entries.filter((e) => !e.is_player && e.hand_edited.length > 0).length;
    if (typed > 0) {
      const ok = await confirm(t("championship.generator.overwrite", { count: typed }), {
        title: t("championship.generator.title"),
        kind: "warning",
      });
      if (!ok) return;
    }
    busy = true;
    try {
      const { categories, season } = $state.snapshot(view.ruleset);
      const [read, liveries, own] = await Promise.all([
        readPool(g),
        carLiveries(),
        g.mode.type === "same_car" ? listModSkins(g.player_car) : null,
      ]);
      const shape = plan
        ? { ...plan, counts: $state.snapshot(counts) }
        : planOfSize(categories, $state.snapshot(field) ?? null, g.opponents + 1, carsPerTeam(c));
      const cardOf = new Map(cars.map((m) => [m.id_interne, m]));
      // In the wizard's order; a pool chosen by hand keeps its own.
      const pool =
        g.mode.type === "manual"
          ? read.ids
          : closestYearFirst(
              nearFirst(read.ids, (id) => cardOf.get(id), cardOf.get(g.player_car) ?? null),
              (id) => cardOf.get(id)?.year,
              season ?? null,
            );
      // The teams' own cars first: a pool wider than the field would leave
      // some out, and their teams with another's.
      const running = new Set(teamCars(c).values());
      pool.sort((a, b) => Number(running.has(b)) - Number(running.has(a)));
      const drawn = drawField({
        plan: shape,
        categories,
        playerCategory:
          c.entries.find((e) => e.is_player)?.category ??
          defaultPlayerCategory(categories, shape, read.of[g.player_car] ?? classes.find((k) => counts[k.id] > 0)?.id),
        // Without a team in the season, every car is on its own.
        inTeams: c.team_ids.length > 0,
        playerCar: g.player_car,
        playerSkin: g.player_skin,
        pool,
        sameCar: own && liveryOrder(own.map((l) => ({ id: l.id, team: l.team })), shape.perTeam, g.player_skin),
        liveries,
        close: Object.fromEntries(cars.map((m) => [m.id_interne, { year: m.year, ratio: carPerf(m.bhp, m.weight).ratio }])),
        classOf: read.of,
        byHand: {},
      });
      // The generator is kept beside the list, to draw again later.
      await edit((x) => {
        x.entries = seasonEntries(x, drawn);
        x.generator = g;
        fillCrews(x.entries, view.ruleset.crew);
      });
      onclose();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<Modal title={t("championship.generator.title")} {onclose} width="520px">
  {#if error}<p class="errbox">{error}</p>{/if}
  <label class="field">
    <span class="lbl">{t("championship.generator.playerCar")}</span>
    <select class="input" bind:value={playerCar}>
      {#each cars as m (m.id_interne)}<option value={m.id_interne}>{m.display_name ?? m.id_interne}</option>{/each}
    </select>
  </label>
  <label class="field">
    <span class="lbl">{t("championship.generator.pool")}</span>
    <select class="input" bind:value={mode}>
      {#each Object.keys(POOL_KEYS) as k (k)}<option value={k}>{t(POOL_KEYS[k as PoolMode["type"]])}</option>{/each}
    </select>
  </label>
  {#if mode === "manual"}
    <label class="field">
      <span class="lbl">{t("championship.generator.cars")}</span>
      <select class="input" multiple size="8" bind:value={manual}>
        {#each cars as m (m.id_interne)}<option value={m.id_interne}>{m.display_name ?? m.id_interne}</option>{/each}
      </select>
    </label>
  {/if}
  {#if plan}
    {#each classes as k (k.id)}
      <div class="field">
        <span class="lbl">{carClassName(k)}</span>
        <NumberStepper value={counts[k.id]} min={0} max={60} onchange={(v) => (counts[k.id] = v)} />
        {#if counts[k.id] > 0 && lacks(k.id)}
          <p class="warnbox">{t("championship.wizard.noClassCarInPool", { name: carClassName(k) })}</p>
        {/if}
      </div>
    {/each}
  {:else}
    <div class="field">
      <span class="lbl">{t("championship.generator.opponents")}</span>
      <NumberStepper bind:value={opponents} min={0} max={60} />
    </div>
  {/if}
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.cancel")}</button>
    <button class="btn btn-primary" type="button" disabled={busy || !playerCar} onclick={() => void draw()}>
      {t("championship.generator.draw")}
    </button>
  {/snippet}
</Modal>

<style>
  .field {
    display: flex;
    flex-direction: column;
    margin-bottom: 12px;
  }
</style>
