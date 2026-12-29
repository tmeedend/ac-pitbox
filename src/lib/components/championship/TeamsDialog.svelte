<script lang="ts">
  // The teams (CHAMP§4): library entities — a name, a colour, a logo — reused
  // from one season to the next. This season enters some of them; its entries
  // are attached to those.
  import { open } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { counted } from "$lib/championship/labels";
  import { errorText } from "$lib/errors";
  import { deleteTeam, saveTeam, setTeamLogo, teamLogo, type ChampionshipView, type Team } from "$lib/championship/championship";
  import { edit, reload } from "$lib/championship/open.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import { teamsListed } from "$lib/championship/field";

  let { view, onclose }: { view: ChampionshipView; onclose: () => void } = $props();
  const c = $derived(view.championship);

  let error = $state<string | null>(null);
  let newName = $state("");
  let logos = $state<Record<string, string | null>>({});
  // The season's teams first, then those of its discipline, or all (CHAMP§14.1bis).
  let query = $state("");
  let all = $state(false);
  const listed = $derived(teamsListed(view.teams, c.team_ids, view.ruleset.discipline, view.team_disciplines, all, query));

  $effect(() => {
    for (const tm of view.teams) {
      if (tm.has_logo && !(tm.id in logos)) {
        logos[tm.id] = null;
        teamLogo(tm.id)
          .then((src) => (logos[tm.id] = src))
          .catch((e) => console.warn("team logo not read", e));
      }
    }
  });

  async function run(f: () => Promise<unknown>) {
    try {
      error = null;
      await f();
      await reload();
    } catch (e) {
      error = errorText(e);
    }
  }

  function create() {
    const name = newName.trim();
    if (!name) return;
    newName = "";
    void run(async () => {
      const team = await saveTeam({ id: "", name, color: "#86868f", has_logo: false });
      await edit((x) => x.team_ids.push(team.id));
    });
  }

  function update(tm: Team, patch: Partial<Team>) {
    void run(() => saveTeam({ ...$state.snapshot(tm), ...patch }));
  }

  async function pickLogo(tm: Team) {
    const picked = await open({
      multiple: false,
      title: t("championship.teams.pickLogo"),
      filters: [{ name: "Image", extensions: ["png", "jpg", "jpeg", "webp"] }],
    });
    if (!picked || typeof picked !== "string") return;
    delete logos[tm.id];
    void run(() => setTeamLogo(tm.id, picked));
  }

  function toggle(id: string) {
    void edit((x) => {
      x.team_ids = x.team_ids.includes(id) ? x.team_ids.filter((y) => y !== id) : [...x.team_ids, id];
    });
  }
</script>

<Modal title={t("championship.teams.title")} {onclose} width="600px">
  {#if error}<p class="errbox">{error}</p>{/if}
  <div class="filter">
    <input class="input" bind:value={query} placeholder={t("championship.teams.search")} aria-label={t("championship.teams.search")} />
    <span class="all">{t("championship.wizard.allTeams")}</span>
    <Switch on={all} label={t("championship.wizard.allTeams")} onclick={() => (all = !all)} />
  </div>
  <ul class="teams">
    {#each listed as tm (tm.id)}
      <li>
        <Switch on={c.team_ids.includes(tm.id)} label={t("championship.teams.entered")} onclick={() => toggle(tm.id)} />
        <input
          type="color"
          value={tm.color}
          title={t("championship.teams.color")}
          onchange={(e) => update(tm, { color: e.currentTarget.value })}
        />
        <button class="logo" type="button" title={t("championship.teams.pickLogo")} onclick={() => void pickLogo(tm)}>
          {#if logos[tm.id]}<img src={logos[tm.id]} alt="" />{:else}+{/if}
        </button>
        <input class="input" value={tm.name} onchange={(e) => update(tm, { name: e.currentTarget.value })} />
        <span class="count mono">
          {counted("drivers", c.entries.filter((e) => e.team_id === tm.id).length)}
        </span>
        <button class="link" type="button" title={t("championship.teams.delete")} onclick={() => void run(() => deleteTeam(tm.id))}
          >✕</button
        >
      </li>
    {/each}
  </ul>
  <div class="new">
    <input
      class="input"
      bind:value={newName}
      placeholder={t("championship.teams.newName")}
      onkeydown={(e) => e.key === "Enter" && create()}
    />
    <button class="btn" type="button" disabled={!newName.trim()} onclick={create}>{t("championship.teams.add")}</button>
  </div>
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.close")}</button>
  {/snippet}
</Modal>

<style>
  .filter {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 12px;
  }
  .filter .input {
    flex: 1;
  }
  .all {
    color: var(--muted);
    font-size: 12px;
  }
  .teams {
    list-style: none;
    margin: 0 0 12px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  li .input {
    flex: 1;
  }
  input[type="color"] {
    width: 26px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--line);
    background: none;
  }
  .logo {
    width: 26px;
    height: 26px;
    border: 1px solid var(--line);
    background: var(--card);
    color: var(--muted);
    cursor: pointer;
    padding: 0;
  }
  .logo img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .count {
    font-size: 10px;
    color: var(--muted);
    white-space: nowrap;
  }
  .new {
    display: flex;
    gap: 8px;
  }
  .new .input {
    flex: 1;
  }
  .link {
    background: none;
    border: none;
    color: var(--muted);
    cursor: pointer;
  }
</style>
