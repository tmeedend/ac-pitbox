<script lang="ts">
  // The opponents grid was redrawn from its pool (SESSION§3.1): says so, with
  // the way back. Undo restores the grid and the filters that drew it.
  import Toast from "./Toast.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { dismissRedrawToast, redrawToast } from "$lib/launch/gridRedrawToast.svelte";

  const current = $derived(redrawToast.current);

  function undo() {
    current?.undo();
    dismissRedrawToast();
  }
</script>

{#if current}
  <Toast
    title={t(current.reason === "pool" ? "launch.gridRedrawnPool" : "launch.gridRedrawn")}
    tone="info"
    onclose={dismissRedrawToast}
  >
    {#snippet actions()}
      <button class="btn" type="button" onclick={undo}>{t("launch.gridUndo")}</button>
    {/snippet}
  </Toast>
{/if}
