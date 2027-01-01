<script lang="ts">
  // What is done to the cars ticked in the field, all at once (CHAMP§7): in
  // sight however long the field, under the lines, so that nothing moves when
  // it comes.
  import { t } from "$lib/i18n/index.svelte";
  import type { Team } from "$lib/championship/championship";
  import type { Lot } from "$lib/championship/field";
  import Frozen from "./Frozen.svelte";

  let {
    count,
    cars,
    lot,
    teams,
    onteam,
    onguests,
    onremove,
    onclear,
    onreplace,
  }: {
    count: number;
    /** What they run, in a line. */
    cars: string;
    lot: Lot;
    /** The season's teams. */
    teams: Team[];
    onteam: (id: string | null) => void;
    onguests: (guests: NonNullable<Lot["guests"]>) => void;
    /** Takes out those of `lot.removable`. */
    onremove: () => void;
    onclear: () => void;
    onreplace: () => void;
  } = $props();

  /** Several teams: shown as such, never an answer. */
  const SEVERAL = "several";
</script>

<div class="lot">
  <div class="what">
    <b>{t("championship.entries.picked", { count })}</b>
    <span class="cars" title={cars}>{cars}</span>
  </div>
  <div class="acts">
    <button class="btn" type="button" onclick={onclear}>{t("championship.entries.unpick")}</button>
    <Frozen reason={lot.removable.length ? null : t("championship.entries.noneRemovable")}>
      <button class="btn" type="button" disabled={!lot.removable.length} onclick={onremove}
        >{t("championship.entries.removePicked", { count: lot.removable.length })}</button
      >
    </Frozen>
    <Frozen reason={lot.guests ? null : t("championship.entries.yourCar")}>
      <button
        class="btn"
        type="button"
        title={lot.guests?.guest ? t("championship.entries.guestHint") : undefined}
        disabled={!lot.guests}
        onclick={() => lot.guests && onguests(lot.guests)}
        >{t(lot.guests?.guest === false ? "championship.entries.unguest" : "championship.entries.makeGuest")}</button
      >
    </Frozen>
    <select
      class="input"
      aria-label={t("championship.entries.team")}
      value={lot.team === undefined ? SEVERAL : (lot.team ?? "")}
      onchange={(e) => onteam(e.currentTarget.value || null)}
    >
      {#if lot.team === undefined}<option value={SEVERAL} disabled hidden>{t("championship.entries.severalTeams")}</option>{/if}
      <option value="">{t("championship.field.noTeam")}</option>
      {#each teams as tm (tm.id)}<option value={tm.id}>{tm.name}</option>{/each}
    </select>
    <button class="btn btn-primary" type="button" onclick={onreplace}>{t("championship.entries.replacePicked")}</button>
  </div>
</div>

<style>
  .lot {
    position: sticky;
    bottom: 0;
    z-index: 2;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 10px;
    border: 1px solid var(--line);
    background: var(--panel);
    color: var(--txt);
  }
  .what,
  .acts {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .what {
    flex: 1 1 200px;
  }
  /* Too narrow for one line, they go under, still on the right. */
  .acts {
    flex-wrap: wrap;
    justify-content: flex-end;
    margin-left: auto;
  }
  b,
  .btn {
    flex: none;
    white-space: nowrap;
  }
  select {
    flex: none;
    width: 160px;
  }
  .cars {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    color: var(--muted);
  }
</style>
