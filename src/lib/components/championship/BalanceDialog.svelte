<script lang="ts">
  // Balancing per class (CHAMP§7.3): a ballast and a restrictor per car class,
  // filled into its entries. Like the team hierarchy, it fills and does not
  // lock; a value typed by hand is only overwritten once confirmed.
  import { untrack } from "svelte";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView } from "$lib/championship/championship";
  import { balanceClasses, handEditedInClasses, type ClassHandicap } from "$lib/championship/classes";
  import { carClassName } from "$lib/championship/labels";
  import { edit } from "$lib/championship/open.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let { view, onclose }: { view: ChampionshipView; onclose: () => void } = $props();

  // Seeded once from the class's first entry: the dialog is the user's from then on.
  const values = $state<Record<string, ClassHandicap>>(
    untrack(() => Object.fromEntries(
      view.ruleset.car_classes.map((k) => {
        const e = view.championship.entries.find((x) => (x.car_class ?? view.deduced_classes[x.id]) === k.id);
        return [k.id, { ballast: e?.ballast ?? 0, restrictor: e?.restrictor ?? 0 }];
      }),
    )),
  );

  async function apply() {
    const v = $state.snapshot(values);
    const typed = handEditedInClasses(view.ruleset, view.championship.entries, view.deduced_classes, v);
    if (typed.length > 0) {
      const ok = await confirm(t("championship.hierarchy.overwrite", { count: typed.length }), {
        title: t("championship.balance.title"),
        kind: "warning",
      });
      if (!ok) return;
    }
    await edit((x) => balanceClasses(view.ruleset, x.entries, view.deduced_classes, v));
    onclose();
  }
</script>

<Modal title={t("championship.balance.title")} {onclose} width="420px">
  <table>
    <thead>
      <tr>
        <th></th>
        <th class="lbl">{t("championship.hierarchy.ballast")}</th>
        <th class="lbl">{t("championship.hierarchy.restrictor")}</th>
      </tr>
    </thead>
    <tbody>
      {#each view.ruleset.car_classes as k (k.id)}
        <tr>
          <td class="name">{carClassName(k)}</td>
          <td><NumberStepper bind:value={values[k.id].ballast} min={0} max={200} /></td>
          <td><NumberStepper bind:value={values[k.id].restrictor} min={0} max={100} /></td>
        </tr>
      {/each}
    </tbody>
  </table>
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.cancel")}</button>
    <button class="btn btn-primary" type="button" onclick={() => void apply()}>{t("championship.hierarchy.apply")}</button>
  {/snippet}
</Modal>

<style>
  table {
    border-collapse: collapse;
  }
  th {
    text-align: left;
    font-weight: 400;
    padding: 0 12px 6px 0;
  }
  td {
    padding: 3px 12px 3px 0;
  }
  .name {
    font-size: 12px;
    color: var(--txt2);
  }
</style>
