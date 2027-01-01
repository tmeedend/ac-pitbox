<script lang="ts">
  import "$lib/styles/global.css";
  import DialogHost from "$lib/components/shell/DialogHost.svelte";
  let { children } = $props();
</script>

{@render children()}
<DialogHost />
