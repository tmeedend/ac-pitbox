<script lang="ts">
  // What will not play as asked (METEO§10.1), one line per issue: red when it
  // blocks the launch, yellow when it warns, a plain note when it informs.
  // The text comes from the code — the backend sends no sentence.
  import { t } from "$lib/i18n/index.svelte";
  import { ISSUE_KEYS } from "$lib/weather/plans";
  import type { WeatherPlanIssue } from "$lib/weather/weather";

  let { issues }: { issues: WeatherPlanIssue[] } = $props();
</script>

{#each issues as issue, i (i)}
  <p class={issue.severity === "blocking" ? "errbox" : issue.severity === "warning" ? "warnbox" : "note"}>
    {t(ISSUE_KEYS[issue.code])}
  </p>
{/each}

<style>
  .note {
    font-size: 10px;
    color: var(--muted);
  }
</style>
