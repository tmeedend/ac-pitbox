<script lang="ts">
  // Hero of the detail page: the photo, or the in-app 3D preview of a car, with
  // its hover tools; for a track, the layout outline over the photo.
  //
  // Aperçu 3D maison (KN5 → glTF → three.js, docs/SPEC-preview-3d-kn5.md) :
  // il **coexiste** avec le showroom natif, il ne le remplace pas. Les deux ne
  // rendent pas le même service : celui-ci est inline et manipulable dans la
  // fiche, l'autre donne le rendu fidèle du jeu.
  // La bascule et les réglages de cadrage vivent dans `preview3dPrefs` : le
  // même réglage se change aussi depuis l'écran Réglages, et les deux doivent
  // rester d'accord sans qu'aucun des deux écrans n'ait à être remonté.
  import CarPreview3D from "./CarPreview3D.svelte";
  import {
    preview3dPrefs,
    resetPreview3dView,
    savePreview3dPrefs,
    setPreview3dEnabled,
  } from "$lib/preview3d/preview3dPrefs.svelte";
  import { nav } from "$lib/shell/nav.svelte";
  import { cockpitSeatAvailable, interiorView, setInteriorView } from "$lib/detail/interiorView.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    car: boolean;
    /** Mod id: the car the 3D preview loads. */
    modId: string;
    /** Alt text of the photo. */
    name: string;
    /** Photo: the selected skin of a car, the selected layout of a track. */
    image: string | null;
    skinId: string | null;
    carClass: string | null;
    /** Content revision of the page — see `contentRevision` in DetailPage. */
    revision: number;
    /** Layout outline drawn over a track photo. */
    outline: string | null;
    /** The native showroom is starting: a small spinner in the corner. */
    showroomBusy: boolean;
    /** Settings panel open over the preview. Owned by the page so that it
     * survives a round trip through another tab, as it always has. */
    panelOpen: boolean;
    /** In the showcase (ESPACE§6): the model left with the files — the photo
     * alone, and the sentence that says why. */
    freed?: boolean;
  }
  let {
    car,
    modId,
    name,
    image,
    skinId,
    carClass,
    revision,
    outline,
    showroomBusy,
    panelOpen = $bindable(),
    freed = false,
  }: Props = $props();

  const preview3d = $derived(preview3dPrefs().enabled);
  const inside = $derived(interiorView());

  /** Raccourci vers Réglages → Aperçu, qui porte l'aperçu 3D et les treize
   * réglages. Passe par `nav.settingsTab` : l'onglet actif est un état interne
   * de `Settings.svelte`, et le lui demander avant de naviguer évite de sortir
   * cet état de son composant pour un seul appelant. */
  function openPreviewSettings() {
    nav.settingsTab = "preview";
    nav.section = "settings";
  }

  // **Pas de bouton « refaire la vignette » ici**, et c'est un retrait, pas un
  // oubli. Il a existé, pour le cas d'un rendu abîmé sans que le mod y soit
  // pour rien — contexte WebGL perdu, textures non arrivées. Le contrôle de
  // plausibilité qui refuse ces images avant de les écrire
  // (`gridThumbs.svelte.ts`) est censé rendre le cas impossible ; on le vérifie
  // à l'usage plutôt que de garder un bouton de dépannage sur un écran qui n'en
  // a pas besoin. `regenerateGridThumb` reste, un `{#if}` de le ramener.

  // **The wheel scrolls the page, Ctrl + wheel zooms the camera**
  // (REFONTE§7.2). The scene now spans the sheet: a wheel that zoomed the car
  // whenever the pointer crossed it stopped the page dead halfway down. The
  // plain wheel is stopped here, in the capture phase, before it reaches the
  // canvas — the orbit controls and the cockpit's field of view then never
  // see it, and the page scrolls as it would anywhere else. Nothing is
  // cancelled, so the listener stays passive.
  let hero = $state<HTMLDivElement | null>(null);
  $effect(() => {
    const el = hero;
    if (!el) return;
    const wheel = (e: WheelEvent) => {
      if (!e.ctrlKey) e.stopPropagation();
    };
    el.addEventListener("wheel", wheel, { capture: true, passive: true });
    return () => el.removeEventListener("wheel", wheel, { capture: true });
  });

  function togglePreview3d() {
    setPreview3dEnabled(!preview3d);
    // Enregistré sur-le-champ, contrairement aux curseurs de l'écran Réglages :
    // c'est un interrupteur, pas un formulaire. Personne ne s'attend à devoir
    // aller valider ailleurs pour qu'une bascule d'un clic tienne.
    void savePreview3dPrefs().catch((e) => console.error("save_ui_prefs", e));
  }
</script>

<div class="hero" bind:this={hero}>
  <!-- Photo et aperçu 3D partagent le même cadre (§ correctif marge) :
       la photo est un enfant normal, `CarPreview3D` se pose en absolu
       `inset:0` — sans ce conteneur commun, chacun résolvait sa marge
       contre un ancêtre différent (`.hero` avec son padding pour l'un,
       `.hero` sans aucun pour l'autre), d'où le décalage constaté entre
       les deux vues. -->
  <div class="hero-inner">
    <!-- **Rien sous l'aperçu 3D.** La photo est un enfant normal et
         l'aperçu se pose par-dessus en absolu : tant que le modèle n'est
         pas prêt, son canevas est transparent et c'est donc la photo
         qu'on voyait — celle du premier skin, derrière le témoin de
         chargement. Quand l'aperçu 3D tient la zone, il la tient
         entièrement ; c'est lui qui remet la photo, entière, s'il ne peut
         pas aboutir (`fallbackSrc`). -->
    {#if !(car && preview3d && !freed)}
      {#if image}
        <img src={image} alt={name} />
      {:else}
        <div class="hero-icon">{car ? "🚗" : "🏁"}</div>
      {/if}
    {/if}
    {#if car && preview3d && !freed}
      <CarPreview3D carId={modId} {skinId} fallbackSrc={image} {carClass} {revision} cockpit />
    {/if}
  </div>
  {#if car && freed}
    <div class="hero-freed">{t("showcase.no3d")}</div>
  {:else if car}
    <!-- Commandes de l'aperçu : révélées au survol de la zone héros, pour
         qu'elles ne mangent pas l'image le reste du temps. Le focus
         clavier les révèle aussi (`:focus-within`), sans quoi elles
         seraient inatteignables autrement qu'à la souris. -->
    <div class="hero-tools" class:open={panelOpen}>
      <button
        class="hero-btn"
        type="button"
        onclick={togglePreview3d}
        title={preview3d ? t("detail.preview3dShowPhoto") : t("detail.preview3dShow3d")}
        aria-label={preview3d ? t("detail.preview3dShowPhoto") : t("detail.preview3dShow3d")}
      >
        {#if preview3d}
          <!-- Retour à la photo : un cadre et sa montagne. -->
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <rect x="1.5" y="3.5" width="13" height="9" rx="1" />
            <path d="M2.5 11 L6 7.5 L8.5 10 L10.5 8.5 L13.5 11.5" fill="none" />
            <circle cx="5.5" cy="6" r="1" />
          </svg>
        {:else}
          <!-- Passage en 3D : un volume en perspective. -->
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d="M8 1.8 L14 5 V11 L8 14.2 L2 11 V5 Z" fill="none" />
            <path d="M2 5 L8 8.2 L14 5" fill="none" />
            <path d="M8 8.2 V14.2" fill="none" />
          </svg>
        {/if}
      </button>
      {#if preview3d}
        <button
          class="hero-btn"
          type="button"
          onclick={resetPreview3dView}
          title={t("detail.preview3dReplace")}
          aria-label={t("detail.preview3dReplace")}
        >
          <!-- Replacer et relancer : une flèche qui reboucle. -->
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d="M13.2 8 A5.2 5.2 0 1 1 11.4 4.1" fill="none" />
            <path d="M11.9 1.2 V4.5 H8.6" fill="none" />
          </svg>
        </button>
        <button
          class="hero-btn"
          class:on={panelOpen}
          type="button"
          onclick={() => (panelOpen = !panelOpen)}
          title={t("detail.preview3dSettings")}
          aria-label={t("detail.preview3dSettings")}
          aria-expanded={panelOpen}
        >
          <!-- Réglages : deux curseurs. -->
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d="M2 5.5 H14" fill="none" />
            <path d="M2 10.5 H14" fill="none" />
            <circle cx="6" cy="5.5" r="1.8" />
            <circle cx="10.5" cy="10.5" r="1.8" />
          </svg>
        </button>
        <!-- Interior view (PREVIEW§15.1), in the corner: the same switch as the
             one beside the engine sounds, so the sound follows. Off when the
             car does not say where its driver sits. -->
        <button
          class="hero-btn"
          class:on={inside}
          type="button"
          onclick={() => setInteriorView(!inside)}
          disabled={!inside && !cockpitSeatAvailable()}
          title={inside ? t("detail.viewLeaveCockpit") : t("detail.viewEnterCockpit")}
          aria-label={inside ? t("detail.viewLeaveCockpit") : t("detail.viewEnterCockpit")}
          aria-pressed={inside}
        >
          <!-- Un volant. -->
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <circle cx="8" cy="8" r="6" />
            <circle cx="8" cy="8" r="1.6" />
            <path d="M2.2 7 L6.4 7.6 M13.8 7 L9.6 7.6 M8 9.6 V14" fill="none" />
          </svg>
        </button>
      {/if}
    </div>
    {#if preview3d && panelOpen && !freed}
      <!-- Les curseurs vivaient ici, en version compacte. Ils sont
           partis dans Réglages → Aperçu, qui porte désormais son
           propre aperçu 3D : on y règle en voyant le résultat, sur les
           treize réglages et non sur les cinq qui tenaient dans ce
           panneau. Reste le raccourci. -->
      <div class="hero-panel">
        <p class="hero-panel-t">{t("detail.preview3dSettingsMoved")}</p>
        <button class="btn" type="button" onclick={openPreviewSettings}>
          {t("detail.preview3dSettingsOpen")}
        </button>
      </div>
    {/if}
  {/if}
  {#if showroomBusy}
    <!-- Lancement d'acShowroom : pastille discrète le temps que le
         process démarre, il s'affichera ensuite par-dessus l'app. -->
    <div class="hero-loading" title={t("detail.showroomLoading")}>
      <span class="spinner"></span>
    </div>
  {/if}
  {#if !car && outline}<img class="hero-outline" src={outline} alt="" />{/if}
</div>

<style>
  /* The scene (REFONTE§7.2): as wide as the sheet, and as tall as a share of
     the WINDOW, not of its own width. A 16:9 frame sized by its width filled
     the window at 150 % zoom and sent the picker two screens down; sized by
     the window's height, it leaves the picker and the key figures in view at
     every zoom. Bounded both ways: a squat window keeps a picture worth
     looking at, a tall one does not hand it the whole page. No background:
     the page lays the blurred picture behind the scene (`DetailMainTab`). */
  .hero {
    position: relative;
    height: clamp(240px, calc(42 * var(--vh)), 620px);
    overflow: hidden;
  }
  /* Photo and 3D preview share this frame: the photo is a normal child, the
     preview lies over it at `inset: 0` — with a frame of their own each, the
     two views ended up offset from each other. The lower edge fades out, so
     the scene melts into the blurred backdrop under the picker rather than
     ending on a hard line. The tools are outside this frame, so they never
     fade with it. */
  .hero-inner {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    mask-image: linear-gradient(to bottom, #000 80%, transparent);
  }
  .hero img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  /* Bascule photo / 3D, en bas à droite pour ne pas gêner le badge d'état de
     l'aperçu ni la pastille de lancement du showroom, tous deux en haut. */
  /* The showcase's sentence (ESPACE§6): on the media, like the preview's
     controls and for the same reason — posed on the frame's border band it
     straddled the photo's edge. Same translucent black as `.hero-btn`. */
  .hero-freed {
    position: absolute;
    left: 10px;
    bottom: 10px;
    z-index: 4;
    padding: 4px 8px;
    background: rgba(6, 6, 9, 0.82);
    border: 1px solid var(--muted2);
    color: var(--txt2);
    font-size: 11px;
  }
  .hero-tools {
    position: absolute;
    /* **Sur le média**, à dix pixels de son bord : leur fond est un noir
       translucide, qui a besoin de l'image derrière lui pour se détacher.
       Posées sur la bande de fond du cadre, elles devenaient quasi invisibles
       — retour utilisateur. */
    right: 10px;
    bottom: 10px;
    display: flex;
    gap: 6px;
    z-index: 4;
    /* Effacées tant qu'on ne survole pas la zone : l'aperçu est là pour être
       regardé, pas pour montrer ses commandes. */
    opacity: 0;
    transition: opacity 0.15s ease;
  }
  .hero:hover .hero-tools,
  .hero:focus-within .hero-tools,
  .hero-tools.open {
    opacity: 1;
  }
  .hero-btn {
    width: 26px;
    height: 26px;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    /* Assez opaque pour se détacher d'une carrosserie claire comme d'un fond
       noir, et une bordure plus franche que `--line`, qui disparaissait sur
       les deux. */
    background: rgba(6, 6, 9, 0.82);
    border: 1px solid var(--muted2);
    color: var(--txt);
    cursor: pointer;
  }
  .hero-btn:hover {
    border-color: var(--rosso);
    color: var(--txt);
  }
  .hero-btn:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .hero-btn:disabled:hover {
    border-color: var(--muted2);
  }
  .hero-btn.on {
    border-color: var(--rosso);
    color: var(--rosso-bright);
  }
  .hero-btn svg {
    width: 14px;
    height: 14px;
    /* Tracé plutôt que remplissage, comme les boutons de la barre de titre :
       une seule couleur à piloter, et un rendu net à cette taille. */
    fill: none;
    stroke: currentColor;
    stroke-width: 1.3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .hero-panel {
    position: absolute;
    right: 10px;
    bottom: 44px;
    /* Bornée à la largeur disponible : le panneau porte maintenant une phrase
       et un bouton, et une largeur fixe le faisait déborder sur une fiche
       étroite. */
    width: min(240px, calc(100% - 20px));
    padding: 10px 12px 12px;
    background: rgba(8, 8, 12, 0.9);
    border: 1px solid var(--line);
    z-index: 4;
  }
  .hero-panel-t {
    margin: 0 0 10px;
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--txt2);
  }
  /* Pastille de lancement de l'aperçu 3D : petite, en haut à droite, sans
     assombrir l'image — le showroom s'ouvrira par-dessus l'app. */
  .hero-loading {
    position: absolute;
    top: 10px;
    right: 10px;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    background: rgba(8, 8, 12, 0.6);
    border: 1px solid var(--line);
    z-index: 3;
  }
  .hero-loading .spinner {
    width: 15px;
    height: 15px;
    border: 2px solid var(--line);
    border-top-color: var(--rosso);
    border-radius: 50%;
    animation: hero-spin 0.8s linear infinite;
  }
  @keyframes hero-spin {
    to {
      transform: rotate(360deg);
    }
  }
  /* Tracé du layout superposé à la photo du circuit (§6.1). */
  .hero img.hero-outline {
    position: absolute;
    inset: 0;
    object-fit: contain;
    padding: 24px;
  }
  .hero-icon {
    font-size: 90px;
    opacity: 0.5;
  }
</style>
