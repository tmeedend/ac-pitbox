<script lang="ts">
  // The session column (SPEC §7.2): the middle territory of the shell, the one
  // that says what will be launched. It assembles the two mod blocks, the
  // session block and the launch button, and holds what they share: the fresh
  // details of the session car and track, which both the blocks and the
  // activation guard read.
  import PersonalBest from "$lib/components/results/PersonalBest.svelte";
  import SessionSlot, { type SlotState } from "./SessionSlot.svelte";
  import TrackFields from "./TrackFields.svelte";
  import CarFields from "./CarFields.svelte";
  import { listModSkins, type SkinItem } from "$lib/launch/launch";
  import { drivenSkin, sessionCarPhoto } from "$lib/launch/sessionPhoto";
  import { getPreferredSkin } from "$lib/preferred";
  import SessionBlock from "./SessionBlock.svelte";
  import { sessionNav } from "$lib/shell/sessionNav.svelte";
  import { photoLayout } from "$lib/shell/sessionPhotos";
  import { gridMods } from "$lib/launch/gridMods.svelte";
  import { gameSession } from "$lib/launch/gameSession.svelte";
  import { savedSessions } from "$lib/launch/savedSessionList.svelte";
  import { bumpLibraryVersion, libraryVersion } from "$lib/library/libraryVersion.svelte";
  import { nav, requestSection, openInSection, pickSession } from "$lib/shell/nav.svelte";
  import { previewSrc, getModDetail, activateMod } from "$lib/library/library";
  import { withoutBrand } from "$lib/library/displayName";
  import { peekUiPref } from "$lib/uiPrefs.svelte";
  import { StorageKey } from "$lib/storage";
  import { message } from "@tauri-apps/plugin-dialog";
  import { errorText } from "$lib/errors";
  import { untrack } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { zoomFactor } from "$lib/shell/zoom.svelte";
  import { LAUNCH_BUTTON_ATTR } from "$lib/shell/gamepadNav";
  import { gridThumbsOn, presetFor, renderTemplate } from "$lib/gridthumbs/gridThumbPrefs.svelte";
  import {
    carPicture,
    requestFrozenThumb,
    requestGridThumb,
    wantsGridThumb,
  } from "$lib/gridthumbs/gridThumbs.svelte";

  interface Props {
    /** Assetto Corsa or its content folder cannot be found (SPEC SESSION§1). */
    pathsBroken: boolean;
    /** On a screen of the session zone (SPEC §7.2). Hidden rather than
     * unmounted: the fresh details of the pair would otherwise be fetched
     * again, name and badge flickering in, at every return to a library. */
    shown: boolean;
  }
  let { pathsBroken, shown }: Props = $props();

  /** "You are here" inside the zone (SPEC §7.2): the card of the screen on
   * display carries the same left rule as the active rail entry, since the
   * rail's entries do not tell cars from tracks, nor the gallery from the
   * settings. The driver screen marks its own line, in `CarFields`, and the
   * opponents page its own, in `SessionBlock`: never the block with it. */
  const trackHere = $derived(nav.section === "tracks");
  const carHere = $derived(nav.section === "cars");
  const opponentsHere = $derived(nav.section === "race" && sessionNav.page === "opponents");
  const sessionHere = $derived(nav.section === "session" || (nav.section === "race" && !opponentsHere));

  const carSlot = $derived<SlotState>(nav.sessionCar ? "picked" : pathsBroken ? "broken" : "empty");
  const trackSlot = $derived<SlotState>(nav.sessionTrack ? "picked" : pathsBroken ? "broken" : "empty");
  /** Tant que le duo n'est pas complet, il n'y a ni session à paramétrer ni
   * session à lancer (SPEC SESSION§1) — l'app ne choisit pas une voiture à la place de
   * l'utilisateur pour se donner un bouton à activer. */
  const sessionReady = $derived(nav.sessionCar != null && nav.sessionTrack != null);

  // --- Colonne d'intitulés partagée (SPEC SESSION§1) -----------------------------
  //
  // Les champs alignent leurs valeurs sur une même colonne d'intitulé :
  // c'est ce qui fait lire le bloc comme une fiche technique plutôt que comme
  // une pile de menus, et ça disparaît si chaque ligne se dimensionne seule.
  // 60 px conviennent au français ; une autre langue peut demander plus
  // (LACKIERUNG en allemand), d'où une mesure une fois par langue plutôt
  // qu'une constante — plafonnée à 88 px, au-delà l'intitulé tronque.
  const FIELD_LABELS = $derived([
    t("session.fieldLivery"),
    t("session.fieldDriver"),
    t("session.fieldPerformance"),
    t("session.fieldLayout"),
    t("session.fieldTrackSkin"),
    t("launch.opponentsLabel"),
  ]);
  let labelProbe = $state<HTMLElement | null>(null);
  let labelWidth = $state(60);
  $effect(() => {
    // Dépendance explicite : c'est le changement de langue qui doit relancer
    // la mesure, et il ne passe que par le contenu du gabarit caché.
    FIELD_LABELS;
    const el = labelProbe;
    // Hidden, the probe has no width to read — and the language is changed in
    // Settings, precisely where the column is hidden: measure again on return.
    if (!shown || !el) return;
    // `getBoundingClientRect` rend des pixels RÉELS de fenêtre, déjà
    // multipliés par le zoom d'interface, alors que la valeur repart dans un
    // `style` en pixels CSS que le zoom multipliera à son tour — sans cette
    // division, la colonne s'élargirait à chaque cran de zoom.
    const f = zoomFactor();
    let widest = 0;
    for (const child of Array.from(el.children)) {
      widest = Math.max(widest, (child as HTMLElement).getBoundingClientRect().width / f);
    }
    labelWidth = Math.min(88, Math.max(60, Math.ceil(widest)));
  });

  // --- The photos share the height left over (SESSION§1) ---
  let sideEl = $state<HTMLElement | null>(null);
  let sessionEl = $state<HTMLElement | null>(null);
  let photoHeight = $state(160);
  let low = $state(false);
  $effect(() => {
    const side = sideEl;
    const session = sessionEl;
    if (!side || !session) return;
    const measure = () => {
      const f = zoomFactor();
      const height = (el: Element) => el.getBoundingClientRect().height / f;
      const room = height(side);
      if (room === 0) return; // hidden: measured again on return
      const thumbs = [...session.querySelectorAll(".thumb")];
      // A backdrop is out of the flow: it takes no height of its own.
      const taken = thumbs
        .filter((el) => getComputedStyle(el).position !== "absolute")
        .reduce((sum, el) => sum + height(el), 0);
      const layout = photoLayout(room - (height(session) - taken), low);
      low = layout.low;
      photoHeight = layout.height;
    };
    const observer = new ResizeObserver(measure);
    observer.observe(side);
    observer.observe(session);
    return () => observer.disconnect();
  });

  /** The library of that kind, or the gallery of types, is on display with no
   * sheet over it: "Change" has nowhere left to go, and says so by looking
   * pressed. */
  function choosing(section: "cars" | "tracks" | "session"): boolean {
    return nav.section === section && nav.openFull === null;
  }

  /**
   * **One click on the picture opens the sheet; "Change" opens the library**
   * (SESSION§1). Never two gestures on one target: click and double-click used
   * to share the picture, told apart by a timer, and a double-click slower than
   * the timer (Windows allows 500 ms) opened the library instead of the sheet —
   * while making every single click wait.
   */
  function pressSlot(section: "cars" | "tracks", state: SlotState, id: string | null | undefined) {
    if (state === "broken") {
      nav.settingsTab = "paths";
      void requestSection("settings");
    } else if (state === "picked" && id) {
      // `openInSection`, not `requestSection` then `openFull`: the library's
      // list would enter the history as a screen nobody looked at (§7.2bis).
      void openInSection(section, id);
    } else {
      void requestSection(section);
    }
  }

  const trackPrev = $derived(previewSrc(nav.sessionTrack?.preview ?? null));
  const trackOutline = $derived(previewSrc(nav.sessionTrack?.outline ?? null));

  // État d'activation frais du duo de session (§ garde-fou lancement
  // ci-dessous) : jamais déduit de `nav.sessionCar`/`sessionTrack` eux-mêmes
  // (juste id/nom/preview pour l'affichage, persistés tels quels — une donnée
  // d'activation qui y serait figée resterait fausse dès que l'état change
  // ailleurs, ex. désactivé depuis la fiche détail sans repasser par ce
  // sélecteur). Chaque effet est clé sur l'id, ce qui écarte déjà les
  // réponses obsolètes.
  let carDetail = $state<Awaited<ReturnType<typeof getModDetail>>>(null);
  /** The car `carDetail` was answered for — told apart from « not answered
   * yet », which `null` alone cannot say (a mod gone from the base answers
   * `null` too). */
  let carDetailOf = $state<string | null>(null);
  /** The liveries of that same car, read together with its detail. */
  let carSkins = $state<SkinItem[]>([]);
  let trackDetail = $state<Awaited<ReturnType<typeof getModDetail>>>(null);

  $effect(() => {
    const carId = nav.sessionCar?.id ?? null;
    // Dépendance explicite : sans elle, désactiver la voiture de session
    // depuis sa fiche (ou en masse) ne rafraîchirait `carDetail` qu'au
    // prochain changement d'id — l'avertissement resterait faux jusqu'à ce
    // qu'on resélectionne la même voiture.
    libraryVersion();
    if (!carId) {
      carDetail = null;
      carDetailOf = null;
      carSkins = [];
      return;
    }
    const skinsRead = listModSkins(carId).catch((e) => {
      console.warn("liveries not read", carId, e);
      return [];
    });
    Promise.all([getModDetail(carId), skinsRead]).then(([d, skins]) => {
      if (nav.sessionCar?.id === carId) {
        carDetail = d;
        carSkins = skins;
        carDetailOf = carId;
        // The session says which livery runs, and sends that one: written into
        // it when none was picked, or when the car no longer has it.
        const car = nav.sessionCar;
        const skin = drivenSkin(skins, car.skin, getPreferredSkin(carId)?.id ?? null);
        if (skin && skin.id !== car.skin) {
          pickSession("Car", { ...car, skin: skin.id, preview: skin.preview ?? car.preview });
        }
      }
    });
  });

  $effect(() => {
    const trackId = nav.sessionTrack?.id ?? null;
    libraryVersion();
    if (!trackId) {
      trackDetail = null;
      return;
    }
    getModDetail(trackId).then((d) => {
      if (nav.sessionTrack?.id === trackId) trackDetail = d;
    });
  });

  // The session car's picture (GRILLE§5.6): its thumbnail under the preset
  // chosen for it, by the rules of a library card. The detail must be this
  // car's — whether it is stock content or in the showcase decides which
  // thumbnail, if any, it has.
  const sessionPreset = $derived(presetFor("session"));
  const sessionTemplate = $derived(renderTemplate(sessionPreset));
  const carDetailKnown = $derived(nav.sessionCar != null && carDetailOf === nav.sessionCar.id);
  const sessionCarDetail = $derived(carDetailKnown ? carDetail : null);
  const carPrev = $derived(
    previewSrc(
      sessionCarPhoto(
        carDetailKnown ? { skins: carSkins, mod: carDetail?.preview ?? null } : null,
        nav.sessionCar?.skin ?? null,
        nav.sessionCar?.preview ?? null,
      ),
    ),
  );
  const carPic = $derived.by(() => {
    const car = nav.sessionCar;
    if (!car || !gridThumbsOn()) return { src: carPrev, waiting: false };
    // Not known yet: deciding now would show the photo, then swap it.
    if (!carDetailKnown) return { src: null, waiting: true };
    if (!sessionCarDetail) return { src: carPrev, waiting: false };
    return carPicture(sessionPreset, sessionTemplate, sessionCarDetail, car.skin, carPrev);
  });

  $effect(() => {
    // Every dependency read before the first return (CLAUDE.md, `$effect`).
    const on = gridThumbsOn();
    const car = nav.sessionCar;
    const detail = sessionCarDetail;
    const preset = sessionPreset;
    const template = sessionTemplate;
    if (!on || !car || !detail) return;
    // `untrack`: the requests write the thumbnail cache this effect would
    // otherwise follow.
    untrack(() => {
      if (detail.showcase) requestFrozenThumb(preset.id, template, car.id);
      else if (wantsGridThumb(preset, detail)) requestGridThumb(template, car.id, car.skin, car.name);
    });
  });

  // `null` tant que le détail n'est pas encore chargé (juste après une
  // sélection) : pas d'avertissement affiché dans ce court intervalle plutôt
  // que de risquer un faux positif pendant le chargement.
  const carInactive = $derived(
    nav.sessionCar != null && carDetail != null && !carDetail.active && !carDetail.showcase,
  );
  const trackInactive = $derived(
    nav.sessionTrack != null && trackDetail != null && !trackDetail.active && !trackDetail.showcase,
  );
  /** A mod of the session in the showcase, chosen so or gone there since (ESPACE§6):
   * activating it would be refused, so the column says it and the launch
   * waits for its files. */
  const showcased = $derived(
    [carDetail, trackDetail].filter((d): d is NonNullable<typeof d> => d != null && d.showcase),
  );

  /**
   * Le nom de la voiture tel que la colonne l'écrit — sans sa marque, qui est
   * juste au-dessus.
   *
   * Suit le réglage de la bibliothèque plutôt que de trancher dans son coin :
   * c'est la même décision d'affichage, elle n'a pas à se prendre deux fois.
   * `!== "0"` parce que l'option est désormais active par défaut, et
   * `peekUiPref` parce qu'un nom se rend, il ne s'attend pas — la valeur est
   * dans le cache réactif dès que la bibliothèque a chargé ses préférences, et
   * son absence donne le défaut, pas un écran vide.
   */
  const hideBrandPref = $derived(peekUiPref(StorageKey.gridHideBrand) !== "0");
  const sessionCarName = $derived.by(() => {
    const name = nav.sessionCar?.name ?? "";
    return hideBrandPref ? withoutBrand(name, carDetail?.brand ?? null) : name;
  });

  // --- Garde d'activation (§7.4) ---
  //
  // La bibliothèque montre les mods désactivés, Assetto Corsa ne les voit pas :
  // lancer une session qui en contient échoue, et c'est un trou propre à Pit
  // Box — Content Manager ne montre que ce qui est installé.
  //
  // **Une ligne au-dessus du bouton, pas un dialogue au lancement.** C'était
  // un `confirm()` posé au clic : au moment où on l'ouvre, on est déjà parti
  // mentalement, et il ne couvrait que la voiture et le circuit. La ligne
  // couvre les trois, se voit avant de cliquer, et porte son remède ; le
  // bouton reste verrouillé tant qu'elle est là, donc aucune session ne peut
  // partir en échec.
  //
  // **Les doublons comptent pour un** : trois adversaires sur la même voiture
  // inactive font une seule activation, et la ligne annonce un mod, pas trois.
  let opponentDetails = $state<Record<string, Awaited<ReturnType<typeof getModDetail>>>>({});
  $effect(() => {
    const ids = gridMods.carIds;
    for (const id of ids) {
      if (id in untrack(() => opponentDetails)) continue;
      getModDetail(id).then((d) => {
        opponentDetails = { ...untrack(() => opponentDetails), [id]: d };
      });
    }
  });

  const inactiveMods = $derived.by(() => {
    const out = new Map<string, string>();
    if (carInactive && nav.sessionCar) out.set(nav.sessionCar.id, nav.sessionCar.name);
    if (trackInactive && nav.sessionTrack) out.set(nav.sessionTrack.id, nav.sessionTrack.name);
    for (const id of gridMods.carIds) {
      const d = opponentDetails[id];
      if (d && !d.active) out.set(id, d.display_name ?? id);
    }
    return [...out].map(([id, name]) => ({ id, name }));
  });

  let activating = $state(false);
  async function activateInactive() {
    if (activating) return;
    activating = true;
    try {
      for (const m of inactiveMods) await activateMod(m.id);
      // Relit tout de suite l'état frais : la ligne doit disparaître au clic,
      // pas au prochain changement de sélection.
      if (nav.sessionCar) carDetail = await getModDetail(nav.sessionCar.id);
      if (nav.sessionTrack) trackDetail = await getModDetail(nav.sessionTrack.id);
      const fresh: Record<string, Awaited<ReturnType<typeof getModDetail>>> = {};
      for (const id of gridMods.carIds) fresh[id] = await getModDetail(id);
      opponentDetails = fresh;
      bumpLibraryVersion();
    } catch (e) {
      await message(errorText(e), { title: t("session.activateFailedTitle"), kind: "error" });
    } finally {
      activating = false;
    }
  }

  // Bouton rouge « Démarrer la session » : lance directement avec les
  // réglages courants (dernier preset du type de session), sans repasser par
  // l'écran Paramétrage — pose le drapeau consommé par Launch.svelte une fois
  // monté et prêt (mêmes valeurs que si l'écran avait été ouvert normalement).
  //
  // L'activation n'est plus demandée ici : la garde ci-dessus verrouille le
  // bouton tant qu'un mod de la session est inactif, donc ce chemin n'est
  // atteint que sur une session lançable. L'activation reste **explicite** —
  // lancer une course ne doit pas modifier la bibliothèque dans le dos de
  // l'utilisateur, même si les liens durs rendent l'opération réversible.
  /** Opens the fiche of a mod in the showcase, where "Recover the files" is. */
  function openInSession(d: { id_interne: string; kind: string }) {
    void openInSection(d.kind === "Track" ? "tracks" : "cars", d.id_interne);
  }

  async function launchNow() {
    nav.autoLaunch = true;
    if (!(await requestSection("race"))) nav.autoLaunch = false;
  }
</script>

<!-- Zone parcourue par les gâchettes hautes de la manette (§7.4bis), comme
     l'écran actif de l'autre côté. -->
<aside class="side" data-gp-region="sidebar" hidden={!shown} bind:this={sideEl}>
  <!-- La colonne répond à une seule question — « qu'est-ce que je
       lance ? » — et les trois blocs ont la même anatomie : ce qu'on a
       choisi, avec son image, puis ce qu'on règle dessus. Plus de
       traitement d'exception sur le bloc voiture.

       **L'ordre suit celui de la décision** : le circuit, puis la voiture
       qu'on y emmène, puis le genre de séance qu'on y fait — et le bouton
       de lancement tombe juste sous le bloc de la session, le dernier
       choix avant de partir. -->
  <div
    class="session"
    class:low
    style="--sess-lblw:{labelWidth}px; --photo-h:{photoHeight}px"
    bind:this={sessionEl}
  >
    <div class="nsec">
      {t("session.trackTag")}
      {#if trackSlot === "picked"}{@render change("tracks", t("session.changeTrack"))}{/if}
    </div>
    <div class="blk" class:here={trackHere}>
      <SessionSlot
        kind="track"
        slot={trackSlot}
        preview={trackPrev}
        outline={trackOutline}
        name={nav.sessionTrack?.name ?? null}
        year={trackDetail?.year}
        inactive={trackInactive}
        source={nav.sessionTrack?.meta}
        onpress={() => pressSlot("tracks", trackSlot, nav.sessionTrack?.id)}
      />
      {#if nav.sessionTrack}
        <TrackFields {trackDetail} />
      {/if}
    </div>

    <div class="nsec section">
      {t("session.carTag")}
      {#if carSlot === "picked"}{@render change("cars", t("session.changeCar"))}{/if}
    </div>
    <div class="blk" class:here={carHere}>
      <SessionSlot
        kind="car"
        slot={carSlot}
        preview={carPic.src}
        pending={carPic.waiting}
        mat={nav.sessionCar && gridThumbsOn() ? sessionPreset.mat : null}
        name={nav.sessionCar?.name ?? null}
        displayName={sessionCarName}
        badge={carDetail?.badge}
        brand={carDetail?.brand}
        year={carDetail?.year}
        reserve
        inactive={carInactive}
        source={carDetail?.author}
        onpress={() => pressSlot("cars", carSlot, nav.sessionCar?.id)}
      />
      {#if nav.sessionCar}
        <CarFields {carDetail} {carSkins} carName={sessionCarName} />
      {/if}
    </div>

    <div class="nsec section">
      {t("nav.session")}
      {@render change("session", t("session.changeType"))}
    </div>
    <div class="blk" class:here={sessionHere}>
      <SessionBlock {opponentsHere} />
    </div>

    {#each showcased as d (d.id_interne)}
      <div class="warnbox guard">
        <span aria-hidden="true">⚠</span>
        <span class="guard-txt">{t("showcase.sessionBlocked", { name: d.display_name ?? d.id_interne })}</span>
        <button class="guard-btn" type="button" onclick={() => openInSession(d)}>{t("showcase.recover")}</button>
      </div>
    {/each}
    {#if inactiveMods.length}
      <div class="warnbox guard">
        <span aria-hidden="true">⚠</span>
        <span class="guard-txt"
          >{inactiveMods.length === 1
            ? t("session.inactiveOne")
            : t("session.inactiveMany", { count: inactiveMods.length })}</span
        >
        <button class="guard-btn" type="button" disabled={activating} onclick={activateInactive}
          >{t("common.activate")}</button
        >
      </div>
    {/if}
    <!-- Cible du bouton Start de la manette (§7.4bis) : il y amène le
         curseur depuis n'importe quel écran, il ne lance pas lui-même. -->
    <!-- One game at a time (SESSION§2.4): while CM starts it and while it
         runs, the button says so instead of sending a second session. -->
    <button
      class="btn-launch"
      disabled={!sessionReady || inactiveMods.length > 0 || showcased.length > 0 || gameSession.phase !== "idle"}
      title={gameSession.phase === "running" ? t("session.runningTooltip") : undefined}
      {...{ [LAUNCH_BUTTON_ATTR]: "" }}
      onclick={launchNow}
      >{gameSession.phase === "running"
        ? t("session.running")
        : gameSession.phase === "starting"
          ? t("session.starting")
          : t("session.start")}</button
    >
    <!-- Save / Load session… (SESSION§3.5): under the launch button, on both
         pages of the session screen. Only there — the dialog and what it loads
         belong to that screen, which a library does not mount. -->
    {#if nav.section === "race"}
      <div class="saves">
        <button class="save-btn" type="button" onclick={() => (savedSessions.dialog = "save")}
          >{t("launch.saveSession")}</button
        >
        <button class="save-btn" type="button" onclick={() => (savedSessions.dialog = "load")}
          >{t("launch.loadSession")}{#if savedSessions.loadableCount}&nbsp;({savedSessions.loadableCount}){/if}</button
        >
      </div>
    {/if}
    <PersonalBest />
    <!-- La sortie vers Content Manager a rejoint le pied du rail
         (`NavRail`), entre Réglages et À propos : cette colonne n'a plus
         de hauteur à donner à ce qui n'est pas la session. -->
  </div>

  <!-- Gabarit de mesure des intitulés de champ : hors flux, invisible, et
       surtout NON contraint en largeur — c'est la largeur naturelle du
       plus long qui décide de la colonne. -->
  <div class="lbl-probe" aria-hidden="true" bind:this={labelProbe}>
    {#each FIELD_LABELS as l}<span>{l}</span>{/each}
  </div>
</aside>

<!-- In the block's title, whose rule left the room: the column never scrolls
     (SESSION§1), and a line of its own per block would cost it 50 px. -->
{#snippet change(section: "cars" | "tracks" | "session", label: string)}
  <button
    class="change"
    class:on={choosing(section)}
    type="button"
    title={label}
    aria-label={label}
    aria-current={choosing(section) ? "page" : undefined}
    onclick={() => void requestSection(section)}>{t("session.change")}</button
  >
{/snippet}

<style>
  .side {
    background: var(--bg);
    border-right: 1px solid var(--line);
    overflow-y: auto;
    /* **The column never scrolls** (SESSION§1): what gives way is the height of
       the two photos, measured in the script above. */
  }
  /* Titres de section de la colonne : mono, majuscules espacées, séparateur.
     Plus rouges depuis le barème de l'accent (SPEC §7.2ter) : un titre de section est de la
     STRUCTURE, pas un état — et ils sont assez nombreux, répartis sur toute
     la hauteur de la colonne, pour que leur filet mette le seul bouton rouge
     de l'écran (« Démarrer la session ») en concurrence avec quatre titres.
     Les capitales espacées suffisent à les faire lire comme des titres. */
  .nsec {
    color: var(--muted);
    font-size: 9px;
    font-weight: 600;
    letter-spacing: 2px;
    padding: 14px 13px 8px;
    font-family: var(--mono);
    text-transform: uppercase;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .nsec::after {
    content: "";
    flex: 1;
    height: 1px;
    background: var(--line);
  }
  /* After the title's rule (`::after`), hence the `order`. The negative margin
     keeps the title at the height of its text. */
  .change {
    order: 1;
    margin: -6px 0;
    padding: 3px 7px;
    background: var(--panel2);
    border: 1px solid var(--line);
    color: var(--txt2);
    font: inherit;
    letter-spacing: 1px;
    text-transform: inherit;
  }
  .change:hover {
    border-color: var(--faint2);
    color: var(--txt);
  }
  /* Pressed: the library, or the gallery, is on display. Neutral - the red rule of the card
     already says "you are here" (§7.2ter). */
  .change.on {
    background: var(--raised);
    border-color: var(--faint2);
    color: var(--muted);
    cursor: default;
  }

  .session {
    padding: 0 13px 4px;
  }
  .session .nsec {
    padding-left: 0;
    padding-right: 0;
  }
  /* Le second titre suit un champ, pas une marge de bloc : il lui faut un peu
     plus d'air pour que les deux blocs se lisent comme deux blocs. */
  .session .nsec.section {
    padding-top: 18px;
  }
  /* Un bloc = vignette cliquable + champs. Aucune bordure de SÉLECTION : elle
     n'aurait de sens que parmi des pairs, or il n'y a qu'une voiture. Le seul
     trait rouge qu'il peut porter dit autre chose — l'écran affiché, voir
     `.here` plus bas.
     Mais un plan, oui — et le même que la carte de bibliothèque (`--cell` /
     `--cell-line`), puisque les deux montrent désormais la même chose avec le
     même composant. Le `.blk` global posait l'inverse : un fond PLUS SOMBRE
     que la colonne, sans marge intérieure — donc un texte collé au filet, et
     une boîte qui se lisait comme un trou plutôt que comme une carte. Les
     8 px sont ceux de `.card`, pas une valeur de plus à faire diverger. */
  .blk {
    display: block;
    background: var(--cell);
    border-color: var(--cell-line);
    padding: 8px;
    /* The box the photo spans once it turns into a backdrop (low window, see
       `SessionSlot`). No `z-index`: a stacking context here would keep the
       open lists of the track block under the car block. */
    position: relative;
    /* La colonne de session est large de 328 px : le nom y a la place de la
       grille confortable, pas celle de la dense. */
    --ident-size: 12.5px;
  }
  /* **`:global` obligatoire, et ce n'était pas une précaution de style.** Les
     enfants de ce bloc sont des COMPOSANTS (`SessionSlot`,
     `ImageSelectDropdown`, `TrackSkinChecklistDropdown`…) : leur élément
     racine porte le hachage de leur propre fichier, pas celui-ci. Svelte
     compilait donc `.blk > * + *` en
     `.blk.svelte-xxx > :where(.svelte-xxx) + :where(.svelte-xxx)`,
     que le `<div class="isd">` du sélecteur ne satisfait jamais — **la règle
     des cinq pixels n'a donc jamais rien espacé**, et la correction de la
     marge sous le nom, écrite de la même façon, n'a rien corrigé non plus.
     Cherché dans le CSS compilé après un premier essai infructueux ; c'est le
     seul endroit où ça se voit. */
  .blk > :global(* + *) {
    margin-top: 5px;
  }
  /* **Le nom du mod ne touche pas le champ qui suit.** Cinq pixels séparent
     bien deux champs entre eux — ils forment une liste — mais pas une identité
     d'un contrôle : le nom se lisait collé à la liste déroulante « Livrée »,
     comme s'il en était l'étiquette. L'écart marque la frontière entre ce
     qu'on a choisi et ce qu'on règle dessus. */
  .blk > :global(.pick + *) {
    margin-top: 12px;
  }
  /* Champ nommé : l'intitulé est une COLONNE, pas une ligne au-dessus. Coût
     en hauteur : zéro — la ligne reste à 30 px, là où un intitulé posé
     au-dessus aurait coûté 14 px par champ pour le même service. Mêmes
     valeurs que `ImageSelectDropdown` : ces lignes doivent s'aligner au pixel
     avec les siennes.
     `:global` parce que la grammaire appartient à la colonne — c'est elle qui
     mesure la colonne d'intitulé (`--sess-lblw`) — alors que les lignes sont
     posées par ses composants (`CarFields`, `PerformanceFold`). La portée
     reste bornée à `.session`. */
  .session :global(.field) {
    display: flex;
    align-items: center;
    /* 8 px, comme `.isd-trigger.labelled` du sélecteur — qui était resté à
       9 malgré ce commentaire, d'où 2 px d'écart sur le début de la valeur.
       Les deux lignes partagent la colonne d'intitulé et portent chacune une
       vignette de 28 px — un pixel d'écart ici décale la valeur de l'une par
       rapport à l'autre, ce qui se voit d'autant mieux qu'elles sont
       voisines. */
    gap: 8px;
    width: 100%;
    height: 30px;
    padding: 0 9px;
    background: var(--panel2);
    border: 1px solid var(--line);
    color: var(--txt2);
    font-size: 11px;
    text-align: left;
    cursor: pointer;
  }
  .session :global(.field:hover) {
    border-color: var(--faint2);
  }
  /* "You are here" (SPEC §7.2): the card of the screen on display, or the
     driver line on the driver screen, carries the left rule of an active rail
     entry — level 2 of the accent scale (§7.2ter), "what has the focus".
     Border colour plus a 1 px inset shadow, not a wider border: the rule is
     2 px of red, and nothing inside moves when it comes and goes. After the
     hover rule, which would otherwise grey the rule under the pointer.
     The block draws its inner pixel as a last child rather than a shadow: a
     shadow paints with the block's background, under the photo once that
     photo is the backdrop (`SessionSlot`), and the rule fell to 1 px. */
  .blk.here,
  .session :global(.field.here) {
    border-left-color: var(--rosso);
  }
  .session :global(.field.here) {
    box-shadow: inset 1px 0 0 var(--rosso);
  }
  .blk.here::after {
    content: "";
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    width: 1px;
    background: var(--rosso);
    pointer-events: none;
  }
  .session :global(.field .k) {
    flex: 0 0 var(--sess-lblw, 60px);
    max-width: 88px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 8.5px;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .session :global(.field .unit) {
    flex: none;
    font-size: 9px;
    color: var(--muted);
  }
  .session :global(.field .v) {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--txt);
  }
  /* Valeur par défaut : un possessif en italique grise, jamais une négation —
     même formulation que « Celle de la livrée » de l'écran Pilote. */
  .session :global(.field .v.stock) {
    color: var(--muted);
    font-style: italic;
  }
  /* Un réglage posé sur la voiture se voit sans lire la ligne, comme le lest
     dans son champ : rouge au sens du barème (§7.2ter) — un réglage qui change
     la course. */
  .session :global(.field .v.set) {
    color: var(--rosso-bright);
    font-size: 10px;
  }
  .session :global(.field .chev) {
    flex: none;
    color: var(--faint);
    font-size: 9px;
  }
  /* Hors flux et sans contrainte de largeur : sert uniquement à mesurer le
     plus long intitulé de la locale courante. `visibility: hidden` et non
     `display: none` — un élément non rendu n'a pas de largeur à lire. */
  .lbl-probe {
    position: absolute;
    visibility: hidden;
    pointer-events: none;
    font-size: 8.5px;
    letter-spacing: 0.16em;
    text-transform: uppercase;
  }
  .lbl-probe span {
    display: block;
    width: max-content;
    white-space: nowrap;
  }
  .btn-launch {
    width: 100%;
    height: 40px;
    background: var(--rosso);
    color: #fff;
    font-size: 10.5px;
    letter-spacing: 1.5px;
    font-weight: 600;
    font-family: var(--mono);
    /* Set apart from the session block, the last choice before leaving. */
    margin-top: 12px;
  }
  /* L'encadré vient de `.warnbox` (global) : jaune, parce que ce n'est pas une
     erreur mais une condition réparable d'un clic, et parce que le rouge de
     cette colonne appartient au lancement (§7.2ter). Ne reste ici que la mise
     en ligne et le bouton, que `.warnbox` ne connaît pas. */
  .guard {
    display: flex;
    align-items: center;
    gap: 9px;
    margin-bottom: 8px;
    font-size: 10.5px;
  }
  .guard-txt {
    flex: 1;
  }
  .guard-btn {
    background: transparent;
    border: 1px solid currentcolor;
    color: inherit;
    font-size: 9px;
    letter-spacing: 0.09em;
    text-transform: uppercase;
    padding: 5px 9px;
    flex: none;
  }
  .guard-btn:hover:not(:disabled) {
    background: rgb(241 216 60 / 12%);
  }
  /* Two quiet buttons under the launch button: neutral, never red (§7.2ter),
     the same width between them. */
  .saves {
    display: flex;
    gap: 6px;
    margin-top: 6px;
  }
  .save-btn {
    flex: 1;
    min-width: 0;
    background: transparent;
    border: 1px solid var(--line);
    color: var(--muted);
    font-size: 10px;
    letter-spacing: 0.06em;
    padding: 5px 6px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .save-btn:hover {
    background: var(--panel2);
    color: var(--txt2);
  }
  .btn-launch:hover:not(:disabled) {
    background: var(--rosso-bright);
  }
  /* Garde son fond rouge à l'état désactivé, en opacité réduite (SPEC SESSION§1) : il
     reste la destination visible de l'écran, et le griser complètement
     effacerait le but à atteindre. */
  .btn-launch:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  /* Low window: the photo is the backdrop of the block (`SessionSlot`). The
     fields are positioned so that they paint above it, and their plate lets
     it show through — an opaque plate would hide all of it but the band
     behind the name.
     Last in the sheet: it overrides `.field` and the `.pick + *` gap, which
     weigh the same. */
  .session.low {
    .blk > :global(:not(.pick)) {
      position: relative;
    }
    .blk > :global(.pick + *) {
      margin-top: 8px;
    }
    .blk :global(.field),
    .blk :global(.isd-trigger) {
      background: color-mix(in srgb, var(--panel2) 62%, transparent);
    }
  }
</style>
