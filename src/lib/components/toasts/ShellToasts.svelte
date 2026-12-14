<script lang="ts">
  // The notifications the shell shows, in their stacking order. A new kind of
  // notification is added here, next to its siblings, without touching the
  // shell itself — `ToastStack` owns the position, this file owns the list.
  import ToastStack from "./ToastStack.svelte";
  import PrefsToast from "./PrefsToast.svelte";
  import ControllerToast from "./ControllerToast.svelte";
  import UpdateToast from "./UpdateToast.svelte";
  import BulkToasts from "./BulkToasts.svelte";
  import RecoverToast from "./RecoverToast.svelte";
  import RepairToast from "./RepairToast.svelte";
  import SurveyToast from "./SurveyToast.svelte";
  import TransferToast from "./TransferToast.svelte";
  import CatalogToast from "./CatalogToast.svelte";
  import TechSheetToast from "./TechSheetToast.svelte";
  import CorrectionsToast from "./CorrectionsToast.svelte";
  import ImportToasts from "./ImportToasts.svelte";
  import MusicToast from "./MusicToast.svelte";
  import YoutubeToast from "./YoutubeToast.svelte";
  import OnlineLayersToast from "./OnlineLayersToast.svelte";
  import OnlineWatchToast from "./OnlineWatchToast.svelte";
  import PrepareToast from "./PrepareToast.svelte";
  import SessionTypeToast from "./SessionTypeToast.svelte";
  import GridRedrawToast from "./GridRedrawToast.svelte";
  import GridThumbToast from "./GridThumbToast.svelte";
  import InGameShotToast from "./InGameShotToast.svelte";
  import StaleThumbsToast from "./StaleThumbsToast.svelte";
  import ThumbsOfferToast from "./ThumbsOfferToast.svelte";
  import McpDraftToast from "./McpDraftToast.svelte";
  import { FEATURE_CHAMPIONSHIPS, FEATURE_GRID_THUMBS } from "$lib/features";
  import { stackLift } from "$lib/music/miniPlayer.svelte";
</script>

<!-- Tout ce que l'app a à dire sans interrompre, dans une seule colonne en bas
     à droite : progression et rapports d'import, nouveau périphérique. -->
<ToastStack lift={stackLift()}>
  <PrefsToast />
  <ControllerToast />
  <UpdateToast />
  <BulkToasts />
  <RecoverToast />
  <RepairToast />
  <SurveyToast />
  <TransferToast />
  <CatalogToast />
  <TechSheetToast />
  <CorrectionsToast />
  <ImportToasts />
  <MusicToast />
  <OnlineLayersToast />
  <OnlineWatchToast />
  <PrepareToast />
  <SessionTypeToast />
  <GridRedrawToast />
  {#if FEATURE_CHAMPIONSHIPS}<McpDraftToast />{/if}
  <!-- La génération des vignettes en dernier, donc au plus près du coin : elle
       dure des minutes là où les autres passent, et c'est celle qu'on revient
       consulter. -->
  {#if FEATURE_GRID_THUMBS}<ThumbsOfferToast /><StaleThumbsToast /><GridThumbToast /><InGameShotToast />{/if}
</ToastStack>

<!-- The YouTube mini-player (§16.11): a card of its own, which the user can
     move; in its corner, the stack above rises over it. -->
<YoutubeToast />
