<script lang="ts">
  // The team hierarchy (CHAMP§4.2): the teams ordered strongest first, the
  // gap set between the first and the last, ballast and restrictor spread
  // over their drivers. The button fills, it does not lock; a value typed by
  // hand is only overwritten once confirmed.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { spreadHierarchy, type ChampionshipView } from "$lib/championship/championship";
  import { edit } from "$lib/championship/open.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let { view, onclose }: { view: ChampionshipView; onclose: () => void } = $props();
  const c = $derived(view.championship);

  let ballast = $state(48);
  let restrictor = $state(4);
  let error = $state<string | null>(null);

  const ordered = $derived(c.team_ids.map((id) => view.teams.find((tm) => tm.id === id)).filter((tm) => tm !== undefined));

  function move(i: number, d: number) {
    void edit((x) => {
      const j = i + d;
      if (j < 0 || j >= x.team_ids.length) return;
      [x.team_ids[i], x.team_ids[j]] = [x.team_ids[j], x.team_ids[i]];
    });
  }

  async function apply() {
    try {
      const out = await spreadHierarchy($state.snapshot(c), { ballast, restrictor });
      if (out.overwritten.length > 0) {
        const ok = await confirm(t("championship.hierarchy.overwrite", { count: out.overwritten.length }), {
          title: t("championship.hierarchy.title"),
          kind: "warning",
        });
        if (!ok) return;
      }
      await edit((x) => (x.entries = out.entries));
      onclose();
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<Modal title={t("championship.hierarchy.title")} {onclose} width="480px">
  {#if error}<p class="errbox">{error}</p>{/if}
  {#if ordered.length < 2}
    <p class="quiet">{t("championship.hierarchy.needTeams")}</p>
  {:else}
    <div class="lbl">{t("championship.hierarchy.order")}</div>
    <ol>
      {#each ordered as tm, i (tm.id)}
        <li>
          <span class="swatch" style:background={tm.color}></span>
          <span class="name">{tm.name}</span>
          <button class="link" type="button" disabled={i === 0} onclick={() => move(i, -1)}>↑</button>
          <button class="link" type="button" disabled={i === ordered.length - 1} onclick={() => move(i, 1)}>↓</button>
        </li>
      {/each}
    </ol>
    <div class="gap">
      <div class="cell">
        <span class="lbl">{t("championship.hierarchy.ballast")}</span>
        <NumberStepper bind:value={ballast} min={0} max={200} />
      </div>
      <div class="cell">
        <span class="lbl">{t("championship.hierarchy.restrictor")}</span>
        <NumberStepper bind:value={restrictor} min={0} max={100} />
      </div>
    </div>
  {/if}
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.cancel")}</button>
    <button class="btn btn-primary" type="button" disabled={ordered.length < 2} onclick={() => void apply()}>
      {t("championship.hierarchy.apply")}
    </button>
  {/snippet}
</Modal>

<style>
  ol {
    margin: 0 0 14px;
    padding-left: 22px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--txt2);
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .name {
    flex: 1;
  }
  .swatch {
    width: 10px;
    height: 10px;
  }
  .gap {
    display: flex;
    gap: 18px;
  }
  .cell {
    display: flex;
    flex-direction: column;
  }
  .quiet {
    color: var(--muted);
    font-size: 12px;
  }
  .link {
    background: none;
    border: none;
    color: var(--muted);
    cursor: pointer;
  }
  .link:disabled {
    opacity: 0.3;
    cursor: default;
  }
</style>
