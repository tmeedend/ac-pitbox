<script lang="ts" module>
  export interface FicheAction {
    label: string;
    onclick: () => void;
    disabled?: boolean;
    danger?: boolean;
  }

  /** Déploiement (§12), la seule des deux notions d'état qui vit dans
   * l'en-tête — la provenance (contenu de base, importé le…) appartient à la
   * carte Origine. Nommée `deployment` et pas `state` : Svelte 5 refuse un
   * `state` local, qu'il confondrait avec la rune `$state`. */
  export interface FicheDeployment {
    active: boolean;
    stock?: boolean;
    unmanaged?: boolean;
    pending?: boolean;
    /** In the showcase (ESPACE§4.3). */
    showcase?: boolean;
  }
</script>

<script lang="ts">
  // The right end of a sheet's top line (REFONTE§6.1): its state, the
  // favourite heart and the ⋮ menu. In the header of most sheets.
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import StateBadge from "$lib/components/ui/StateBadge.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    deployment?: FicheDeployment;
    favorite?: { on: boolean; ontoggle: () => void };
    actions?: FicheAction[];
  }
  let { deployment, favorite, actions }: Props = $props();

  let menuPos = $state<{ x: number; y: number } | null>(null);

  function openMenu(e: MouseEvent) {
    // Sans ça, ce même clic bulle jusqu'à `document` juste après le montage de
    // `ContextMenu` (son propre listener `click` de fermeture) et referme le
    // menu dans la foulée — il s'ouvrait et se refermait dans le même geste,
    // invisible à l'œil (bug réel : le survol fonctionnait, le clic semblait
    // « ne rien faire »).
    e.stopPropagation();
    // Ancré sous le bouton, pas au curseur : un menu d'en-tête se rattache à
    // ce qui l'ouvre. `ContextMenu` attend des pixels réels de fenêtre et
    // divise lui-même par le zoom — `getBoundingClientRect` en rend, comme
    // `clientX` (voir `zoom.svelte.ts`).
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menuPos = { x: rect.left, y: rect.bottom + 4 };
  }
</script>

{#if deployment}
  <StateBadge
    active={deployment.active}
    stock={deployment.stock ?? false}
    unmanaged={deployment.unmanaged ?? false}
    pending={deployment.pending ?? false}
    showcase={deployment.showcase ?? false}
  />
{/if}
{#if favorite}
  <button class="fav" class:on={favorite.on} type="button" onclick={favorite.ontoggle} title={t("common.favorite")}>
    {favorite.on ? "♥" : "♡"}
  </button>
{/if}
{#if actions?.length}
  <button class="kebab" type="button" onclick={openMenu} title={t("detail.moreActions")}>
    <span class="kebab-dot"></span><span class="kebab-dot"></span><span class="kebab-dot"></span>
  </button>
{/if}

{#if menuPos && actions?.length}
  <ContextMenu x={menuPos.x} y={menuPos.y} items={actions} onclose={() => (menuPos = null)} />
{/if}

<style>
  .fav {
    background: transparent;
    color: var(--txt2);
    font-size: 18px;
    line-height: 1;
  }
  .fav:hover,
  .fav.on {
    color: var(--rosso-bright);
  }
  /* Icône construite en CSS (3 carrés empilés) plutôt qu'un glyphe Unicode —
     le rendu du caractère « ⋮ » dépend trop de la police (fin, peu lisible,
     cible de clic minuscule dans certains cas). */
  .kebab {
    background: transparent;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    padding: 4px 7px;
  }
  .kebab-dot {
    width: 4px;
    height: 4px;
    background: var(--txt2);
    border-radius: 1px;
  }
  .kebab:hover .kebab-dot {
    background: var(--rosso-bright);
  }
</style>
