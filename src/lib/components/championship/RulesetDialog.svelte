<script lang="ts">
  // The rulesets (CHAMP§9.1): the built-in ones read as they are, the user's
  // own editable. A built-in one is never changed — it is copied, then the
  // copy is edited, so a correction of the shipped table still reaches the
  // seasons that use it.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { deleteRuleset, listRulesets, saveRuleset, type Ruleset } from "$lib/championship/championship";
  import { rulesetName } from "$lib/championship/labels";
  import Modal from "$lib/components/ui/Modal.svelte";
  import RulesetEditor from "./RulesetEditor.svelte";

  let { current, onpick, onclose }: { current: string; onpick: (id: string) => void; onclose: () => void } = $props();

  let rulesets = $state<Ruleset[]>([]);
  let selected = $state<string>("");
  let error = $state<string | null>(null);

  onMount(async () => {
    await load();
    selected = current;
  });

  async function load() {
    try {
      rulesets = await listRulesets();
    } catch (e) {
      error = errorText(e);
    }
  }

  const chosen = $derived(rulesets.find((r) => r.id === selected) ?? null);
  const nameOf = rulesetName;

  async function persist(r: Ruleset) {
    try {
      const saved = await saveRuleset(r);
      await load();
      selected = saved.id;
    } catch (e) {
      error = errorText(e);
    }
  }

  function copy() {
    if (!chosen) return;
    void persist({ ...$state.snapshot(chosen), id: "", name: t("championship.ruleset.copyOf", { name: nameOf(chosen) }), builtin: false });
  }

  async function remove() {
    if (!chosen || chosen.builtin) return;
    try {
      await deleteRuleset(chosen.id);
      await load();
      selected = current;
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<Modal title={t("championship.ruleset.title")} {onclose} width="620px">
  {#if error}<p class="errbox">{error}</p>{/if}
  <div class="pick">
    <select class="input" bind:value={selected}>
      {#each rulesets as r (r.id)}
        <option value={r.id}>{nameOf(r)}</option>
      {/each}
    </select>
    <button class="btn" type="button" disabled={!chosen} onclick={copy}>{t("championship.ruleset.copy")}</button>
    {#if chosen && !chosen.builtin}
      <button class="btn btn-ghost" type="button" onclick={() => void remove()}>{t("championship.ruleset.delete")}</button>
    {/if}
  </div>
  {#if chosen}
    <RulesetEditor ruleset={chosen} onchange={(r) => void persist(r)} />
  {/if}
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.close")}</button>
    <button class="btn btn-primary" type="button" disabled={!chosen} onclick={() => chosen && onpick(chosen.id)}>
      {t("championship.ruleset.use")}
    </button>
  {/snippet}
</Modal>

<style>
  .pick {
    display: flex;
    gap: 8px;
    margin-bottom: 12px;
  }
  .pick select {
    flex: 1;
  }
</style>
