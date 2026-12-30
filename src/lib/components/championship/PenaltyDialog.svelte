<script lang="ts">
  // A penalty added by hand (CHAMP§10.2): driver · session · type · value ·
  // reason. The only tier of stewarding in this version; the reason stays and
  // shows in the standings under the driver's line.
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { addPenalty, type PenaltyKind } from "$lib/championship/championship";
  import { PENALTY_KEYS, PENALTY_TYPES } from "$lib/championship/labels";
  import Modal from "$lib/components/ui/Modal.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let {
    championshipId,
    entryId,
    driver,
    roundId,
    session,
    sessionLabel,
    onclose,
    ondone,
  }: {
    championshipId: string;
    entryId: string;
    driver: string;
    roundId: string;
    /** The session's rank in the round. */
    session: number;
    sessionLabel: string;
    onclose: () => void;
    ondone: () => void;
  } = $props();

  let type = $state<PenaltyKind["type"]>("time_added");
  let value = $state(5);
  let reason = $state("");
  let error = $state<string | null>(null);

  function kind(): PenaltyKind {
    switch (type) {
      case "time_added":
        return { type, seconds: value };
      case "places_at_finish":
      case "grid_places":
        return { type, places: value };
      case "points_deducted":
        return { type, points: value };
      case "disqualified":
      case "not_scored":
        return { type };
    }
  }

  async function save() {
    try {
      await addPenalty(championshipId, {
        id: "",
        entry_id: entryId,
        round_id: roundId,
        session,
        kind: kind(),
        reason: reason.trim(),
        source: "manual",
      });
      ondone();
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<Modal title={t("championship.penalty.title", { driver })} {onclose} width="440px">
  {#if error}<p class="errbox">{error}</p>{/if}
  <p class="where mono">{sessionLabel}</p>
  <label class="field">
    <span class="lbl">{t("championship.penalty.type")}</span>
    <select class="input" bind:value={type}>
      {#each PENALTY_TYPES as p (p)}<option value={p}>{t(PENALTY_KEYS[p])}</option>{/each}
    </select>
  </label>
  {#if type !== "disqualified"}
    <div class="field">
      <span class="lbl">
        {type === "time_added"
          ? t("championship.penalty.seconds")
          : type === "points_deducted"
            ? t("championship.penalty.points")
            : t("championship.penalty.places")}
      </span>
      <NumberStepper bind:value min={1} max={999} />
    </div>
  {/if}
  <label class="field">
    <span class="lbl">{t("championship.penalty.reason")}</span>
    <input class="input" bind:value={reason} />
  </label>
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.cancel")}</button>
    <button class="btn btn-primary" type="button" onclick={() => void save()}>{t("championship.penalty.add")}</button>
  {/snippet}
</Modal>

<style>
  .where {
    font-size: 10px;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.8px;
    margin: 0 0 10px;
  }
  .field {
    display: flex;
    flex-direction: column;
    margin-bottom: 10px;
  }
</style>
