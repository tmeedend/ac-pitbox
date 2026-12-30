<script lang="ts">
  // The session block of the column (SESSION§1.1), of the same anatomy as the
  // track's and the car's: what was picked, with its picture, then what is set
  // on it. "Change", in the block's title, opens the gallery of types; this
  // opens the settings of the type picked.
  import SessionTypePicture from "$lib/components/launch/SessionTypePicture.svelte";
  import { hasOpponents, openOpponentsPage, openSetupPage, sessionNav } from "$lib/shell/sessionNav.svelte";
  import { sessionSummary } from "$lib/launch/sessionSummary";
  import { requestSection } from "$lib/shell/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";

  /** `opponentsHere`: the opponents page is on display. */
  let { opponentsHere }: { opponentsHere: boolean } = $props();

  const summary = $derived(
    sessionSummary(sessionNav.type, sessionNav.settings[sessionNav.type])
      .map(([key, vars]) => t(key, vars))
      .join(" · "),
  );
  /** `6 AI · 87% ± 3`: one can launch without having opened the page, so the
   * number of opponents must read from here. */
  const opponents = $derived(
    t("session.opponentsSummary", {
      count: sessionNav.count,
      center: sessionNav.center,
      spread: sessionNav.spread,
    }),
  );

  /** Also the way back from the opponents page, without changing the type. */
  function goToSetup() {
    openSetupPage();
    void requestSection("race");
  }
  function goToOpponents() {
    openOpponentsPage();
    void requestSection("race");
  }
</script>

<button class="type" type="button" onclick={goToSetup}>
  <span class="pic"><SessionTypePicture type={sessionNav.type} /></span>
  <span class="txt">
    <span class="name">{t(`launch.type.${sessionNav.type}`)}</span>
    {#if summary}<span class="sum">{summary}</span>{/if}
  </span>
</button>
{#if hasOpponents(sessionNav.type)}
  <button
    class="field"
    class:here={opponentsHere}
    type="button"
    aria-current={opponentsHere ? "page" : undefined}
    onclick={goToOpponents}
  >
    <span class="k">{t("launch.opponentsLabel")}</span>
    <!-- Red with a mark when the opponents page has an alert: on a page one is
         not looking at, it would be worth no more than no alert at all. -->
    <span class="v" class:set={sessionNav.alert}
      >{#if sessionNav.alert}<span aria-hidden="true">⚠</span>{" "}{/if}{opponents}</span
    >
    <span class="chev" aria-hidden="true">›</span>
  </button>
{/if}

<style>
  .type {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 0;
    background: none;
    border: none;
    text-align: left;
  }
  /* Beside the text at every window height, unlike the photos above: 54 px is
     little enough never to have to become a backdrop. */
  .pic {
    flex: none;
    width: 96px;
  }
  .txt {
    min-width: 0;
  }
  .name,
  .sum {
    display: block;
  }
  .name {
    color: var(--txt);
    font-size: 12.5px;
    font-weight: 600;
  }
  .sum {
    margin-top: 2px;
    color: var(--muted);
    font-size: 10.5px;
  }
  .type:hover .sum {
    color: var(--txt2);
  }
</style>
