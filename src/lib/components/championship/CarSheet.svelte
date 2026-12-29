<script lang="ts">
  // A car of a field at a glance (CHAMP§14.1bis): its livery, its year, the
  // power and weight its author declared, who drives it. What a file does not
  // say is said missing. What can be done with it is the screen's (`actions`).
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { previewSrc, type ModCard } from "$lib/library/library";
  import type { SkinItem } from "$lib/launch/launch";

  interface Props {
    /** Null: not in the library any more. */
    car: ModCard | null;
    /** The line under its name: its team. */
    sub: string | null;
    /** Who runs it; `car` names another one than the sheet's. */
    seats: { player: boolean; car: string | null; livery: SkinItem | null }[];
    actions: Snippet;
  }
  const { car, sub, seats, actions }: Props = $props();

  const image = $derived(seats[0]?.livery?.preview ?? car?.preview ?? null);
  // Authors write « -- » for a number they do not know.
  const declared = (raw: string | null | undefined) => (raw && /\d/.test(raw) ? raw : null);
</script>

{#snippet fact(label: string, value: string | null)}
  <dt>{label}</dt>
  <dd class:none={value === null}>{value ?? t("championship.carSheet.notDeclared")}</dd>
{/snippet}

<div class="sheet">
  <div class="shot">{#if image}<img src={previewSrc(image)} alt="" />{/if}</div>
  <div>
    <b>{car?.display_name ?? car?.id_interne ?? ""}</b>
    {#if sub}<div class="sub">{sub}</div>{/if}
  </div>
  <dl>
    {@render fact(t("championship.carSheet.year"), car?.year?.toString() ?? null)}
    {@render fact(t("championship.carSheet.power"), declared(car?.bhp))}
    {@render fact(t("championship.carSheet.weight"), declared(car?.weight))}
  </dl>
  {#each seats as s, i (i)}
    <dl class="seat">
      {#if s.car}<dt></dt><dd>{s.car}</dd>{/if}
      {@render fact(t("championship.carSheet.driver"), s.player ? t("championship.carSheet.you") : s.livery?.driver || null)}
      {@render fact(t("championship.carSheet.livery"), s.livery?.name ?? null)}
    </dl>
  {/each}
  <div class="actions">{@render actions()}</div>
</div>

<style>
  .sheet {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .shot {
    aspect-ratio: 16 / 9;
    border-radius: 6px;
    overflow: hidden;
    background: var(--raised);
  }
  .shot img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .sub,
  dt,
  .none {
    color: var(--muted);
  }
  .sub {
    font-size: 12px;
  }
  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 4px 12px;
    margin: 0;
  }
  dd {
    margin: 0;
    text-align: right;
    overflow-wrap: anywhere;
  }
  .seat {
    border-top: 1px solid var(--line);
    padding-top: 8px;
  }
  .actions {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
</style>
