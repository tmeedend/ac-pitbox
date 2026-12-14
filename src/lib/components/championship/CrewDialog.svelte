<script lang="ts">
  // A car's crew (CHAMP§7.4): its own driver, then up to three teammates,
  // each with a name and an AI level, driven by the AI or by a player.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, Entry } from "$lib/championship/championship";
  import { edit } from "$lib/championship/open.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";

  let { view, entryId, onclose }: { view: ChampionshipView; entryId: string; onclose: () => void } = $props();

  /** A teammate's `Auto` level: the entry's own. */
  const AUTO = -1;
  const MAX_TEAMMATES = 3;

  const entry = $derived(view.championship.entries.find((e) => e.id === entryId));

  function change(f: (e: Entry) => void) {
    return edit((x) => {
      const e = x.entries.find((y) => y.id === entryId);
      if (e) f(e);
    });
  }
</script>

<Modal title={t("championship.crew.title")} {onclose} width="480px">
  {#if entry}
    <div class="own">
      <span class="lbl">1</span>
      {entry.is_player ? t("championship.entries.you") : entry.driver_name || t("championship.entries.auto")}
    </div>
    {#each entry.crew as m, i (i)}
      <div class="mate">
        <span class="lbl">{i + 2}</span>
        <input
          class="input"
          value={m.name}
          placeholder={t("championship.crew.name")}
          onchange={(ev) => void change((x) => (x.crew[i].name = ev.currentTarget.value.trim()))}
        />
        <NumberStepper
          value={m.ai_level ?? AUTO}
          min={40}
          max={100}
          variant="compact"
          width={64}
          emptyValue={AUTO}
          emptyStart={entry.ai_level ?? view.championship.settings.ai_level}
          onchange={(n: number) => void change((x) => (x.crew[i].ai_level = n === AUTO ? null : n))}
        />
        <span class="human">
          <Switch
            on={m.human}
            label={t("championship.crew.human")}
            onclick={() => void change((x) => (x.crew[i].human = !x.crew[i].human))}
          />
          {t("championship.crew.human")}
        </span>
        <button
          class="link"
          type="button"
          title={t("common.remove")}
          onclick={() => void change((x) => x.crew.splice(i, 1))}>✕</button
        >
      </div>
    {/each}
    {#if entry.crew.length < MAX_TEAMMATES}
      <button
        class="btn add"
        type="button"
        onclick={() => void change((x) => x.crew.push({ name: "", ai_level: null, human: false }))}
      >
        + {t("championship.crew.add")}
      </button>
    {/if}
  {/if}
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.close")}</button>
  {/snippet}
</Modal>

<style>
  .own,
  .mate {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }
  .mate .input {
    flex: 1;
  }
  .human {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .add {
    align-self: flex-start;
  }
  .link {
    background: none;
    border: none;
    color: var(--muted);
    cursor: pointer;
  }
</style>
