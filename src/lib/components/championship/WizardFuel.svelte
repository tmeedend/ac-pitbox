<script lang="ts">
  // The cars short of fuel in the season being laid out, said before it is
  // created (CHAMP§14.1bis): its length and its consumption are still to set.
  import { linesByText } from "$lib/championship/preparation";
  import { seasonIssueText } from "$lib/championship/labels";
  import { wizardFuelIssues, type WizardChoice } from "$lib/championship/wizardCreate";

  let { choice }: { choice: WizardChoice } = $props();

  let lines = $state<string[]>([]);
  $effect(() => {
    const w = choice;
    let current = true;
    // A slider dragged asks once, when it settles.
    const timer = setTimeout(() => {
      wizardFuelIssues(w)
        .then((issues) => {
          if (current) lines = linesByText(issues.map((i) => ({ round: null, text: seasonIssueText(i) })));
        })
        .catch((e) => {
          console.warn("wizard: fuel not checked", e);
          if (current) lines = [];
        });
    }, 400);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });
</script>

{#each lines as line (line)}
  <p class="warnbox">{line}</p>
{/each}
