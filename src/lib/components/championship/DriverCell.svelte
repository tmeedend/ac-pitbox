<script lang="ts">
  // A driver on a line of the championship screens (CHAMP§9.3): their team's
  // colour, their name, then the car.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView } from "$lib/championship/championship";
  import { categoryOf } from "$lib/championship/classes";
  import { carBeside, driverName } from "$lib/championship/standingsView";
  import CategoryBadge from "./CategoryBadge.svelte";

  let {
    view,
    id,
    drivers = view.drivers,
  }: {
    view: ChampionshipView;
    /** The entry. */
    id: string;
    /** The names of the launch shown, over the season's. */
    drivers?: Record<string, string>;
  } = $props();

  const entry = $derived(view.championship.entries.find((e) => e.id === id));
  const team = $derived(view.teams.find((tm) => tm.id === entry?.team_id));
  const name = $derived(driverName(drivers, id, entry?.is_player ? id : null, t("championship.entries.you")));
  const car = $derived(entry ? carBeside(name, view.cars[entry.car_id]?.name ?? entry.car_id) : "");
</script>

<span class="driver">
  {#if team}<span class="swatch" style:background={team.color} title={team.name}></span>{/if}
  <span class="name" title={name}>{name}</span>
  {#if car}<span class="car" title={car}>{car}</span>{/if}
  {#if entry}<CategoryBadge category={categoryOf(view.ruleset, entry)} />{/if}
</span>

<style>
  .driver {
    display: flex;
    align-items: baseline;
    gap: 8px;
    min-width: 0;
  }
  .swatch {
    flex: none;
    align-self: center;
    width: 4px;
    height: 14px;
  }
  .name,
  .car {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    flex: 0 1 auto;
    min-width: 40%;
    color: var(--txt);
  }
  .car {
    flex: 0 1 auto;
    min-width: 0;
    color: var(--muted);
  }
</style>
