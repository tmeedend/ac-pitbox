<script lang="ts">
  // The entry generator (CHAMP§7.1): the player's car against a pool drawn
  // from the library — the same car, the same brand and class, the same
  // category, or a set chosen by hand. Drawing again replaces the opponents;
  // lines typed into are only replaced once confirmed.
  import { untrack } from "svelte";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import type { ModCard } from "$lib/library/library";
  import { dealCategories } from "$lib/championship/classes";
  import { generateEntries, type ChampionshipView, type Generator, type PoolMode } from "$lib/championship/championship";
  import { fillCrews } from "$lib/championship/edit";
  import { generatorOf } from "$lib/championship/generator";
  import { edit } from "$lib/championship/open.svelte";
  import { POOL_KEYS } from "$lib/championship/labels";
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

  async function draw() {
    const generator: Generator = {
      mode: mode === "manual" ? { type: "manual", car_ids: manual } : ({ type: mode } as PoolMode),
      opponents,
      player_car: playerCar,
      player_skin: c.entries.find((e) => e.is_player && e.car_id === playerCar)?.skin ?? null,
    };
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
      const entries = await generateEntries(generator);
      // The player keeps their line, team and handicap; the generator is
      // kept beside the list, to draw again later.
      const player = c.entries.find((e) => e.is_player);
      await edit((x) => {
        x.entries = player ? [{ ...$state.snapshot(player), car_id: playerCar }, ...entries.slice(1)] : entries;
        x.generator = generator;
        dealCategories(x.entries, view.ruleset.categories);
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
  <div class="field">
    <span class="lbl">{t("championship.generator.opponents")}</span>
    <NumberStepper bind:value={opponents} min={0} max={60} />
  </div>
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
