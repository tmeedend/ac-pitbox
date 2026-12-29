<script lang="ts">
  // A car of a field at a glance (CHAMP§7): its livery, its year, the
  // power and weight its author declared, who drives it. What a file does not
  // say is said missing. What can be done with it is the screen's (`actions`).
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { openCarPage } from "$lib/shell/nav.svelte";
  import { previewSrc, type ModCard } from "$lib/library/library";
  import type { SkinItem } from "$lib/launch/launch";

  interface Props {
    /** Null: not in the library any more. */
    car: ModCard | null;
    /** What to call it then. */
    name?: string;
    /** The line under its name: its team. */
    sub: string | null;
    /** Who runs it (no `livery`: the game picks it, and its driver); `driver`, when not the livery's own; `car` names another
     * one than the sheet's. */
    seats: { player: boolean; driver?: string | null; car: string | null; livery: SkinItem | null }[];
    /** The livery to pick, in place of its name. */
    livery?: Snippet;
    actions: Snippet;
  }
  const { car, name, sub, seats, livery, actions }: Props = $props();

  const image = $derived(seats[0]?.livery?.preview ?? car?.preview ?? null);
  // Authors write « -- » for a number they do not know.
  const declared = (raw: string | null | undefined) => (raw && /\d/.test(raw) ? raw : null);
</script>

{#snippet fact(label: string, value: string | null)}
  <dt>{label}</dt>
  <dd class:none={value === null}>{value ?? t("launch.carSheet.notDeclared")}</dd>
{/snippet}

<div class="sheet">
  <div class="shot">{#if image}<img src={previewSrc(image)} alt="" />{/if}</div>
  <div>
    <b>{car?.display_name ?? car?.id_interne ?? name ?? ""}</b>
    {#if sub}<div class="sub">{sub}</div>{/if}
  </div>
  <!-- Not said missing of a car the library has not, or not read yet. -->
  {#if car}<dl>
    {@render fact(t("launch.carSheet.year"), car?.year?.toString() ?? null)}
    {@render fact(t("launch.carSheet.power"), declared(car?.bhp))}
    {@render fact(t("launch.carSheet.weight"), declared(car?.weight))}
  </dl>{/if}
  {#each seats as s, i (i)}
    <dl class="seat">
      {#if s.car}<dt></dt><dd>{s.car}</dd>{/if}
      {@render fact(t("launch.carSheet.driver"), s.player ? t("launch.carSheet.you") : s.driver || (s.livery ? s.livery.driver || null : t("launch.autoCell")))}
      {#if !livery}{@render fact(t("launch.carSheet.livery"), s.livery?.name ?? t("launch.autoCell"))}{/if}
    </dl>
  {/each}
  {@render livery?.()}
  <div class="actions">{@render actions()}</div>
  {#if car}
    <button class="full" type="button" onclick={() => openCarPage(car.id_interne, seats[0]?.livery?.id ?? null)}>{t("launch.carSheet.fullPage")}</button>
  {/if}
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
  .full {
    align-self: flex-start;
    padding: 0;
    border: none;
    background: none;
    color: var(--txt2);
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .full:hover {
    color: var(--txt);
  }
  .actions {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
</style>
