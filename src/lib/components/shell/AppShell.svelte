<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Settings from "$lib/components/settings/Settings.svelte";
  import About from "$lib/components/settings/About.svelte";
  import Library from "$lib/components/library/Library.svelte";
  import DetailPage from "$lib/components/detail/DetailPage.svelte";
  import Launch from "$lib/components/launch/Launch.svelte";
  import SessionGallery from "$lib/components/launch/SessionGallery.svelte";
  import SessionReturn from "$lib/components/results/SessionReturn.svelte";
  import History from "$lib/components/results/History.svelte";
  import DriverScreen from "$lib/components/driver/DriverScreen.svelte";
  import Inventory from "$lib/components/inventory/Inventory.svelte";
  import Apps from "$lib/components/inventory/Apps.svelte";
  import Online from "$lib/components/online/Online.svelte";
  import NavRail from "./NavRail.svelte";
  import TitleBar from "./TitleBar.svelte";
  import SessionColumn from "./session/SessionColumn.svelte";
  import Workshop from "$lib/components/workshop/Workshop.svelte";
  import ImportOverlay from "$lib/components/workshop/ImportOverlay.svelte";
  import PendingDialog from "$lib/components/workshop/PendingDialog.svelte";
  import DeleteDialog from "$lib/components/library/DeleteDialog.svelte";
  import ShareImport from "$lib/components/share/ShareImport.svelte";
  import ContentExportDialog from "$lib/components/share/ContentExportDialog.svelte";
  import ShellToasts from "$lib/components/toasts/ShellToasts.svelte";
  import ControllerSetup from "$lib/components/settings/ControllerSetup.svelte";
  import { nav, carPage, closeCarPage, inSessionZone, rememberScreen, tabGroupOf, SORTING_TABS, FILES_TABS } from "$lib/shell/nav.svelte";
  import { recordScreen } from "$lib/shell/navHistory";
  import { i18n } from "$lib/i18n/index.svelte";
  import { reportLanguage } from "$lib/mcp/connector";
  import { startShellServices } from "$lib/shell/shellServices";
  import { controllers } from "$lib/shell/gamepadDevices.svelte";
  import { bigPictureState } from "$lib/shell/bigpicture.svelte";
  import { reachSession, reachView } from "$lib/music/context.svelte";
  import { screenKeyOf } from "$lib/music/resolve";
  import { bumpLibraryVersion, libraryVersion } from "$lib/library/libraryVersion.svelte";
  import { loadBrandLogos } from "$lib/library/brandLogos.svelte";
  import { listOtherMods } from "$lib/inventory/others";
  import { getConfig, validateConfig } from "$lib/config";
  import { storyUnlocked } from "$lib/story/access";
  import { FEATURE_CHAMPIONSHIPS } from "$lib/features";
  import { championshipAlert, refreshChampionships } from "$lib/championship/state.svelte";
  import { liveLaunch, refreshLive } from "$lib/championship/live.svelte";
  import { gameSession } from "$lib/launch/gameSession.svelte";

  // Three watertight territories (SPEC §7.2): the RAIL carries what does not
  // belong to the session (`NavRail.svelte`), the TITLE BAR the shape of the
  // window, and the SESSION COLUMN is the session itself, each of its parts
  // leading to its own screen (`session/SessionColumn.svelte`). The "Add-ons"
  // and "Workshop" button grids that used to live in the column went to the
  // rail: they were not badly drawn, they were in the wrong place.
  //
  // What stays here is what the three territories share: the screen switch,
  // the navigation history, and the path diagnosis that both the rail and
  // the column read. Everything the shell merely keeps running in the
  // background is started by `startShellServices`.
  onMount(() => startShellServices());
  $effect(() => reportLanguage(i18n.locale));

  /** Chemins cassés : Assetto Corsa ou son dossier `content` introuvable. La
   * colonne de session en fait un troisième état de ses emplacements
   * (SPEC SESSION§1). */
  let pathsBroken = $state(false);
  /** Content Manager introuvable : le lien de sortie ne s'affiche pas du tout
   * (SPEC SESSION§1). Ni bouton grisé ni message d'erreur au clic — une sortie vers
   * un outil absent n'a pas à occuper une ligne dans une colonne dont la
   * hauteur est comptée. */
  let cmAvailable = $state(false);

  async function refreshPaths() {
    try {
      const v = await validateConfig(await getConfig());
      pathsBroken = !v.ac_install.ok || !v.content_dir.ok;
      cmAvailable = v.content_manager.ok;
    } catch {
      // Le diagnostic lui-même a échoué : ne pas accuser les chemins pour
      // autant, l'état vide normal reste plus juste qu'une fausse impasse.
      pathsBroken = false;
      cmAvailable = false;
    }
  }
  onMount(refreshPaths);
  // Les chemins ne se réparent que depuis les Réglages : relire en sortant de
  // cet écran suffit, plutôt que de valider à chaque rendu. Le nettoyage d'un
  // effet dont la seule dépendance est `nav.section` s'exécute exactement au
  // moment où l'on quitte l'écran.
  $effect(() => {
    if (nav.section !== "settings") return;
    return () => void refreshPaths();
  });

  // --- Pastilles d'alerte du rail (SPEC §7.2) -------------------------------
  //
  // Un signal de rubrique, pas un agrégat : il faut voir LAQUELLE aller
  // regarder. Une seule source réelle aujourd'hui — les conflits de fichiers
  // entre « autres mods », que le backend calcule déjà. Les autres inventaires
  // n'ont pas de notion de « problème » à remonter ; leur en inventer une
  // serait une décision produit, pas une conséquence de cette spec.
  let alerts = $state<Record<string, boolean>>({});
  // The brand logos and the badges on the light plate (TAXO§4, §5), for every
  // screen: re-read when the library changes - a new car may bring a better
  // logo, or a badge with a baked background.
  $effect(() => {
    libraryVersion();
    void loadBrandLogos();
  });
  let othersAlert = $state(false);
  $effect(() => {
    libraryVersion();
    listOtherMods()
      .then((rows) => (othersAlert = rows.some((o) => o.conflicts.length > 0)))
      .catch(() => (othersAlert = false));
  });
  // A season under way with a round that cannot run (CHAMP§5.2): a track
  // removed from the library, a car gone. Read again when the library changes.
  $effect(() => {
    libraryVersion();
    untrack(() => void refreshChampionships());
  });
  $effect(() => {
    alerts = { others: othersAlert, championships: FEATURE_CHAMPIONSHIPS && championshipAlert() };
  });
  // A championship start in the game (CHAMP§14.4): read from the journal at
  // each change of the game's phase, marked on the rail's entry.
  $effect(() => {
    void gameSession.phase;
    if (FEATURE_CHAMPIONSHIPS) untrack(refreshLive);
  });
  const inGame = $derived(FEATURE_CHAMPIONSHIPS && liveLaunch() ? "championships" : null);

  // Historique de navigation (§7.2bis) : l'écran affiché est noté à chaque
  // fois qu'il change, quel que soit le chemin emprunté pour y arriver — la
  // douzaine d'endroits qui posent `nav.openFull` ou appellent
  // `requestSection` n'a donc rien à déclarer. Le détail est dans
  // `navHistory.ts`.
  $effect(() => {
    recordScreen({ section: nav.section, openFull: nav.openFull, openPack: nav.openPack });
  });
  // Same reasoning for the screen the app reopens on, and the library the
  // rail's `Cars & tracks` entry returns to: observed here, whichever path changed
  // the screen.
  $effect(() => rememberScreen(nav.section));

  // The session column is a zone, not permanent furniture (SPEC §7.2): shown
  // on the screens that choose what will be launched, its width given back to
  // the screen everywhere else. No slide — a 328 px panel sliding in and out
  // at every rail click wears thin within an evening.
  const sessionZone = $derived(inSessionZone(nav.section));

  // The music follows the screen reached (§16.5), whatever the play mode:
  // the engine decides whether anything is heard. The two libraries report
  // their own arrivals (index, list, sheet), which only they can tell apart;
  // the session gallery and settings resolve on the pair about to be launched.
  $effect(() => {
    const section = nav.section;
    if (section === "cars" || section === "tracks") return;
    // The gallery of types resolves like the settings it leads to: the same
    // pair is about to be launched, so going from one to the other changes
    // nothing to the music.
    if (section === "race" || section === "session") {
      const car = nav.sessionCar?.id ?? null;
      const track = nav.sessionTrack?.id ?? null;
      const version = libraryVersion();
      untrack(() => void reachSession(car, track, version));
      return;
    }
    untrack(() => reachView({ kind: "screen", key: screenKeyOf(section, SORTING_TABS, FILES_TABS) }));
  });

  /** A car's page laid over the screen, which stays mounted under it. */
  const overCar = $derived(carPage());

  const isLibrary = $derived(nav.section === "cars" || nav.section === "tracks");
  // Écrans « pleine page » qui gèrent leur propre défilement interne plutôt
  // que de compter sur le padding + le scroll de `.content` (évite le hack
  // de marge négative — cause probable de l'espace perdu au-dessus du titre
  // « Réglages » signalé par l'utilisateur, cf. Launch.svelte).
  // « Règles » en fait partie depuis que sa barre d'action du bas est un vrai
  // frère de la zone qui défile : en `position: fixed`, elle se plaçait dans
  // le repère de `100vh` (non divisé par le zoom d'interface) et passait donc
  // sous le bord bas de la fenêtre — voir le commentaire de `.r-footer`.
  // The game folder too: a virtualised tree and its panel fill the height —
  // and the Online page, for the same reason.
  const noPad = $derived(
    isLibrary ||
      nav.section === "race" ||
      nav.section === "rules" ||
      nav.section === "gamefolder" ||
      nav.section === "online" ||
      // The story studio lays out its own columns, each scrolling on its own.
      nav.section === "story",
  );
</script>

{#if !bigPictureState.active}
  <TitleBar />
{/if}
<div class="frame" class:bigpicture={bigPictureState.active} class:no-session={!sessionZone}>
  <div class="topbar"></div>
  <div class="shell">
    <!-- Zones parcourues par les gâchettes hautes de la manette (§7.4bis) :
         la colonne de session d'un côté, l'écran actif de l'autre. La
         bibliothèque redécoupe sa moitié en deux (liste et fiche) — les zones
         imbriquées les plus internes gagnent, voir `regions()`. -->
    <NavRail {alerts} {inGame} {cmAvailable} />
    <SessionColumn {pathsBroken} shown={sessionZone} />

    <div class="main-col">
      <main class="content" class:fixed={noPad} class:under={overCar} data-gp-region="main">
        {#if nav.section === "settings"}
          <Settings />
        {:else if nav.section === "about"}
          <About />
        {:else if nav.section === "cars"}
          <Library kind="Car" />
        {:else if nav.section === "tracks"}
          <Library kind="Track" />
        {:else if tabGroupOf(nav.section)}
          <Workshop />
        {:else if nav.section === "driver"}
          <DriverScreen />
        {:else if nav.section === "session"}
          <SessionGallery />
        {:else if nav.section === "race"}
          <Launch />
        {:else if nav.section === "result"}
          <SessionReturn />
        {:else if nav.section === "history"}
          <History />
        {:else if nav.section === "online"}
          <Online />
        {:else if nav.section === "championships" && FEATURE_CHAMPIONSHIPS}
          <!-- Loaded on demand, like Story: a screen held back from the
               shipped build costs nothing to whoever never opens it. -->
          {#await import("$lib/components/championship/Championships.svelte") then screen}
            <screen.default />
          {/await}
        {:else if nav.section === "apps"}
          <!-- Les apps ont leur écran (REFONTE§3.2) : une app a un nom, une
               identité, on l'installe volontairement — elle n'est la dépendance
               de rien, et n'avait rien à faire dans un tiroir avec les polices
               et les fragments de config. -->
          <Apps />
        {:else if nav.section === "others"}
          <Inventory />
        {:else if nav.section === "story" && storyUnlocked()}
          <!-- Loaded on demand: a long work in progress behind a switch
               (CLAUDE.md, « Chantiers longs derrière un drapeau ») costs
               nothing to whoever never opens it. -->
          {#await import("$lib/components/story/StoryHub.svelte") then hub}
            <hub.default />
          {/await}
        {/if}
      </main>
      {#if overCar}
        <section class="content" data-gp-region="main">
          <DetailPage browse id={overCar.id} skin={overCar.skin} kind="Car" onclose={closeCarPage} onchange={bumpLibraryVersion} />
        </section>
      {/if}
    </div>
  </div>
</div>

<ImportOverlay />
<PendingDialog />
<DeleteDialog />
<ShareImport />
<ContentExportDialog />

<ShellToasts />
{#if controllers.setupOpen}
  <ControllerSetup onclose={() => (controllers.setupOpen = false)} />
{/if}

<style>
  .frame {
    background: var(--panel);
    border: 1px solid var(--rosso);
    /* The window's height under the UI zoom — see `--vh` in global.css. */
    height: calc(100 * var(--vh));
    /* Barre de titre custom en position fixe (voir TitleBar.svelte) : réserve
       sa hauteur ici plutôt que de la compter comme un enfant flex, pour
       qu'elle reste toujours à l'écran quel que soit ce qui défile en dessous. */
    padding-top: 32px;
    display: flex;
    flex-direction: column;
  }
  /* Big Picture : pas de barre de titre custom (masquée, gagne en hauteur)
     ni de bordure — rendu bord à bord, immersif. */
  .frame.bigpicture {
    padding-top: 0;
    border: none;
  }
  .topbar {
    background: var(--rosso);
    height: 3px;
    flex: none;
  }
  .frame.bigpicture .topbar {
    display: none;
  }
  .shell {
    flex: 1;
    min-height: 0;
    display: grid;
    /* Rail (hors session) · colonne de session (la session) · contenu.
       222px tant que la bibliothèque gardait son panneau de détail à droite ;
       celui-ci retiré, la zone principale n'a plus besoin d'autant de largeur
       et la colonne de session peut respirer — c'est elle qui porte le duo
       voiture/circuit et ses menus. Sa contrainte reste la **hauteur** : tout
       ce qu'on y ajoute doit tenir sans allonger la colonne, d'où la largeur
       prise ici (réglée à l'œil avec l'utilisateur). */
    grid-template-columns: 74px 328px 1fr;
  }
  /* Outside the session zone the column is `display: none`, so it takes no
     grid cell and the content moves into the second track. */
  .frame.no-session .shell {
    grid-template-columns: 74px 1fr;
  }

  .main-col {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .content {
    flex: 1;
    min-height: 0;
    padding: 28px 32px;
    overflow: auto;
  }
  /* Under a car's page: not unmounted, its state and its scroll are kept. */
  .content.under {
    display: none;
  }
  /* Bibliothèques : hauteur fixe + défilement interne (évite la double scrollbar). */
  .content.fixed {
    padding: 0;
    overflow: hidden;
  }
</style>
