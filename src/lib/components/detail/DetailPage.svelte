<script lang="ts">
  // Full-page detail sheet of a car or a track (§6.3): header, three tabs, and
  // the sheets that open over it (a layer, an attached mod).
  //
  // This component owns the data and the gestures — loading, reloading when
  // the library or the deployed content changes, what gets remembered and
  // pushed to the session. The gestures of the ⋮ menu and of the version
  // history — activate, delete, reinstall, export — are `DetailActions`'s
  // (`$lib/detail/actions.svelte.ts`); the engine sounds and the track skins
  // are `SheetSounds`'s and `SheetTrackSkins`'s. The cards it lays out (`DetailHero`, `PickerCard`,
  // `EngineSoundBlock`, `TrackSkinsBlock`, `DescriptionCard`…) only draw what
  // they are given: most of them are unmounted on every tab switch, and state
  // kept there would be reloaded, or lost, each time.
  import { carEmblem } from "$lib/library/brandLogos.svelte";
  import {
    getModDetail,
    listLibrary,
    listModResources,
    listModExtras,
    previewSrc,
    setFavorite,
    setManualTags,
    setModField,
    setModBrand,
    listCarBrands,
    type ModCard,
    type ModDetail,
    type ModKind,
    type LayoutItem,
    type LayerRow,
    layerLayoutOrigins,
    type LayoutOrigin,
  } from "$lib/library/library";
  import { listMediaScreenshots, listMediaReplays, listMediaBackgrounds } from "$lib/detail/media";
  import { listModSkins, type SkinItem } from "$lib/launch/launch";
  import Tabs from "$lib/components/ui/Tabs.svelte";
  import { getWikiPanel, setWikiLang, wikiLang, type WikiPanel } from "$lib/wiki/wiki";
  import FicheHeader from "./FicheHeader.svelte";
  import { usageLine } from "$lib/detail/odometer";
  import { setEntityNote } from "$lib/detail/userMeta";
  import { saveTechSheet } from "$lib/detail/techSheet";
  import { applyCategoryOp, listCategoryChoices, type CategoryOp } from "$lib/library/categoryDecision";
  import { className, shownClass, trackLevelLabel } from "$lib/library/carClasses.svelte";
  import { classIdOfName } from "$lib/library/carClasses";
  import type { FicheIdentity, IdentityPatch } from "$lib/detail/identityEdit";
  import LayerDetail from "./LayerDetail.svelte";
  import { listAttached, type InventoryRow } from "$lib/inventory/inventory";
  import { listOtherMods, type OtherModRow } from "$lib/inventory/others";
  import { tick, untrack } from "svelte";
  import { focusGamepadElement, isGamepadDriving } from "$lib/shell/gamepadNav";
  import { DetailActions } from "$lib/detail/actions.svelte";
  import { SheetSounds } from "$lib/detail/sheetSounds.svelte";
  import { SheetTrackSkins } from "$lib/detail/sheetTrackSkins.svelte";
  import { nav, pickSession, requestSection } from "$lib/shell/nav.svelte";
  import { onLibraryChange } from "$lib/library/libraryVersion.svelte";
  import {
    getPreferredSkin,
    setPreferredSkin,
    getPreferredLayout,
    setPreferredLayout,
    getThumbnailSkin,
    setThumbnailSkin,
  } from "$lib/preferred";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { trackLength } from "$lib/detail/trackLength";
  import LayersBlock from "./LayersBlock.svelte";
  import MyTimes from "$lib/components/results/MyTimes.svelte";
  import ResourcesBlock from "./ResourcesBlock.svelte";
  import DecisionsBlock from "./DecisionsBlock.svelte";
  import ExtrasBlock from "./ExtrasBlock.svelte";
  import HistoryBlock from "./HistoryBlock.svelte";
  import UpdateBanner from "./UpdateBanner.svelte";
  import CorrectionsBlock from "./CorrectionsBlock.svelte";
  import ShowcaseBanner from "./ShowcaseBanner.svelte";
  import ProvenanceBlock from "./ProvenanceBlock.svelte";
  import TagsBlock from "./TagsBlock.svelte";
  import MediaScreenshots from "./MediaScreenshots.svelte";
  import MediaThumbnails from "./MediaThumbnails.svelte";
  import MediaReplays from "./MediaReplays.svelte";
  import MediaBackgrounds from "./MediaBackgrounds.svelte";
  import DetailHero from "./DetailHero.svelte";
  import CarSpecsBlock from "./CarSpecsBlock.svelte";
  import EngineSoundBlock from "./EngineSoundBlock.svelte";
  import PickerCard from "./PickerCard.svelte";
  import TrackInfoBlock from "./TrackInfoBlock.svelte";
  import TrackOnline from "$lib/components/online/TrackOnline.svelte";
  import TrackSkinsBlock from "./TrackSkinsBlock.svelte";
  import { shownDescription } from "$lib/detail/description";
  import DescriptionCard, { type TextTab } from "./DescriptionCard.svelte";
  import AttachedBlock from "./AttachedBlock.svelte";
  import AttachedModSheet from "./AttachedModSheet.svelte";

  import { errorText } from "$lib/errors";
  interface Props {
    id: string;
    kind: ModKind;
    onclose: () => void;
    onchange?: () => void;
  }
  let { id, kind, onclose, onchange }: Props = $props();
  const isCar = $derived(kind === "Car");

  let detail = $state<ModDetail | null>(null);
  // Onglets de premier niveau de la fiche (§6.1) — réinitialisé à "fiche" à
  // chaque changement d'entité (voir le $effect suivant `id`).
  /** Trois onglets (REFONTE§7.1) : ce que l'objet EST, ce qu'il a produit ou
   * apporté, et ce que son installation a fait. Les six d'avant exposaient la
   * mécanique — Ressources et Ajouts au jeu étaient vides la plupart du temps,
   * et il fallait cliquer pour le découvrir. */
  type DetailTab = "content" | "media" | "install";
  let activeTab = $state<DetailTab>("content");
  /** Grille de vignettes du sélecteur dépliée (§7.3). **Repliée à chaque
   * ouverture de fiche**, sans persistance : la fiche s'ouvre sur l'aperçu et
   * ses données, pas sur une grille de trente livrées. */
  let pickerOpen = $state(false);
  /** Right click on a livery of the unfolded grid. */
  let skinMenu = $state<{ x: number; y: number; index: number } | null>(null);

  /** The menu of a livery, its values taken **now**. The menu closes before
   * it runs the action, and an action reading the livery through the open
   * menu found nothing left to read: « Use for the thumbnails » did nothing
   * (reported on screen). */
  function skinMenuItems(index: number) {
    const sk = skins[index];
    const carId = id;
    if (!sk) return [];
    return [
      {
        label: t("detail.useForThumbnails"),
        disabled: sk.id === thumbSkinId,
        onclick: () => setThumbnailSkin(carId, { id: sk.id, name: sk.name, preview: sk.preview }),
      },
    ];
  }
  /** Fiche d'une couche ouverte par-dessus celle de l'hôte (REFONTE§8.4) : la fermer
   * y ramène, au lieu de renvoyer à la liste — même règle que la fiche d'un
   * pack. Le nombre de couches sœurs voyage avec elle : la carte Ordre n'a de
   * sens qu'à partir de deux. */
  let openLayer = $state<{ layer: LayerRow; siblings: number } | null>(null);
  /** Ce qui est greffé sur ce mod (§4.3) : livrées, sons, couches, configs CSP,
   * polices, notices. Relu à chaque recomposition — activer une couche change
   * la réponse.
   *
   * C'est la contrepartie de l'inventaire du côté de l'hôte, et la raison pour
   * laquelle une déduction de rattachement peut se tromper sans dommage : au
   * pire il manque un raccourci ici, le mod restant listé là-bas. */
  let attached = $state<InventoryRow[]>([]);
  /** Les documents rattachés : ceux dont tout le contenu est une annexe
   * (§4.5.2). Ils ont leur place dans l'onglet Médias **et** dans le bloc
   * « Posé sur ce mod » — l'un pour les lire, l'autre pour les gérer. */
  const attachedDocs = $derived(attached.filter((a) => a.kind === "DOCUMENT"));

  /** Fiche d'un mod greffé, ouverte par-dessus celle de l'hôte — comme celle
   * d'une couche, et pour la même raison : on y est arrivé DEPUIS ce mod. */
  let openAttached = $state<OtherModRow | null>(null);
  $effect(() => {
    const current = id;
    void contentRevision;
    listAttached(current)
      .then((rows) => {
        if (current === id) attached = rows;
      })
      .catch(() => {
        if (current === id) attached = [];
      });
  });

  /** La ligne complète d'un mod « autre », chargée à la demande : elle coûte un
   * parcours de fichiers qu'on ne paie qu'en ouvrant la fiche. */
  async function openAttachedFiche(row: InventoryRow) {
    if (!row.uid.startsWith("OTHER:")) return;
    try {
      const all = await listOtherMods();
      openAttached = all.find((o) => o.id === row.id) ?? null;
    } catch (e) {
      actionError = errorText(e);
    }
  }
  /** Tracés apportés par une couche active (REFONTE§7.7). La carte des tracés montre
   * l'état **composé** — celui du lancement — et « 2 tracés » y est exact tout
   * en étant trompeur quand l'un des deux vient d'une extension.
   * Relu à chaque recomposition (`contentRevision`) : activer une couche change
   * la réponse. */
  let layoutOrigins = $state<LayoutOrigin[]>([]);
  $effect(() => {
    const current = id;
    void contentRevision;
    if (isCar) {
      layoutOrigins = [];
      return;
    }
    layerLayoutOrigins(current, "Track")
      .then((o) => {
        if (current === id) layoutOrigins = o;
      })
      .catch(() => {
        // Best-effort : sans cette mention, la carte reste juste, elle est
        // seulement moins bavarde.
        if (current === id) layoutOrigins = [];
      });
  });
  const originOf = $derived((layoutId: string) => layoutOrigins.find((o) => o.layout === layoutId) ?? null);
  /** Sub-tab of the text block (§7.4), back on the description whenever
   * another mod is opened. */
  let textTab = $state<TextTab>("desc");

  /** Ce que l'onglet Wikipédia affiche (§7). `null` = la recherche tourne
   * encore, ce que l'onglet dit lui-même — un onglet absent ne se distinguait
   * ni d'un chargement ni d'une fonctionnalité inexistante, d'où l'écart
   * assumé avec la §7.1 : **l'onglet est permanent**. */
  let wikiPanel = $state<WikiPanel | null>(null);

  /** Charge l'article à l'ouverture de la fiche, et à chaque changement de mod.
   *
   * Deux pièges du projet évités ici, tous deux documentés dans CLAUDE.md :
   * l'identifiant est lu **en tête**, avant toute sortie, sans quoi l'effet ne
   * s'abonnerait à rien au premier passage ; et `wikiLang()` passe par
   * `peekUiPref`, dont le cache est un `$state` global — le lire sans
   * `untrack` abonnerait cet effet à *toutes* les préférences de l'app, et
   * bouger un curseur de l'aperçu 3D relancerait la requête réseau. */
  $effect(() => {
    const key = detail?.id_interne ?? null;
    wikiPanel = null;
    if (!key) return;
    const lang = untrack(() => wikiLang());
    let cancelled = false;
    void getWikiPanel(key, lang).then((p) => {
      if (!cancelled) wikiPanel = p;
    });
    return () => {
      cancelled = true;
    };
  });

  /** Recharge l'onglet : changement de langue de lecture (WIKI§5.4, mémorisée
   * globalement et non par mod), ou article associé à la main (WIKI§7.6). */
  async function reloadWiki(lang?: string) {
    const key = detail?.id_interne;
    if (!key) return;
    if (lang) await setWikiLang(lang);
    wikiPanel = null;
    wikiPanel = await getWikiPanel(key, lang);
  }
  // Chiffres affichés entre parenthèses sur les onglets Médias/Ressources —
  // mêmes appels que ceux faits à l'ouverture de l'onglet (media.rs parcourt
  // en direct `screens/`/`replay/`, potentiellement coûteux), mais lancés ici
  // en tâche de fond dès l'ouverture de la fiche : `null` tant que la réponse
  // n'est pas là (onglet affiché sans chiffre plutôt que fiche retardée),
  // silencieux en cas d'échec (juste un indice visuel, pas une action).
  let screenshotsCount = $state<number | null>(null);
  let replaysCount = $state<number | null>(null);
  let resourcesCount = $state<number | null>(null);
  let extrasCount = $state<number | null>(null);
  let backgroundsCount = $state<number | null>(null);
  let skins = $state<SkinItem[]>([]);
  /** The livery of this car's grid thumbnails (GRILLE§5.4): chosen for them,
   * or the default one — the first of `skins/`, as the backend resolves it. */
  const thumbSkinId = $derived(
    getThumbnailSkin(id)?.id ?? skins.map((sk) => sk.id).sort()[0] ?? null,
  );
  let previewSkin = $state(0);
  let previewLayout = $state(0);
  let actionError = $state("");
  /** Sounds of a car, skins of a track (§8.3, §8): `$lib/detail/sheetSounds`, `sheetTrackSkins`. */
  const subsHost = {
    get id() {
      return id;
    },
    get loadedId() {
      return detail?.id_interne ?? null;
    },
    setError: (message: string) => (actionError = message),
  };
  const sounds = new SheetSounds(subsHost);
  const trackSkins = new SheetTrackSkins(subsHost);
  // Provenance / pack d'origine (§4.4).
  let siblings = $state<ModCard[]>([]);

  /** Décompte de l'onglet Médias : la **somme** des quatre blocs qu'il réunit
   * (REFONTE§7.8). `null` tant qu'aucun n'a répondu — afficher « (0) » avant de savoir
   * est un mensonge qui dure une seconde ; un seul bloc connu suffit en
   * revanche à donner un chiffre, les autres s'y ajoutent en arrivant. */
  const mediaCount = $derived.by(() => {
    const parts = [screenshotsCount, replaysCount, resourcesCount, isCar ? null : backgroundsCount];
    const known = parts.filter((n): n is number => n !== null);
    if (!known.length) return null;
    // Les documents rattachés comptent pour un chacun : ils rejoignent la
    // liste des ressources, et leur livraison ne contient qu'eux — c'est le
    // cas qui les définit (§4.5.2).
    return known.reduce((a, b) => a + b, 0) + attachedDocs.length;
  });

  const tabItems = $derived.by(() => {
    const count = (n: number | null) => (n !== null ? ` (${n})` : "");
    return [
      { id: "content", label: isCar ? t("detail.tabCar") : t("detail.tabTrack") },
      { id: "media", label: t("detail.tabMedia") + count(mediaCount) },
      // Pas de décompte sur Installation : l'onglet n'est pas une collection
      // mais une section — origine, couches, étiquettes, ajouts au jeu. Y
      // afficher le seul nombre d'ajouts au jeu donnait un « (0) » qui avait
      // l'air de dire que l'onglet était vide (signalé).
      { id: "install", label: t("detail.tabInstall") },
    ];
  });

  // Image héros : voiture → skin sélectionné ; circuit → preview du layout
  // sélectionné ; sinon preview par défaut du mod.
  /**
   * Compteur de recomposition de `content/`.
   *
   * Activer, déplacer ou supprimer une **couche** remplace des fichiers sans
   * changer un seul chemin : le `.kn5` de la voiture et ses `skins/<nom>/
   * preview.jpg` gardent leur nom. La liste des skins se relisait donc bien
   * (le nombre changeait), mais les images restaient celles d'avant — le
   * navigateur les sert par URL — et l'aperçu 3D continuait de montrer le
   * modèle précédent, faute de voir bouger la voiture ou le skin dont il
   * dépend. Ce compteur est la seule chose qui bouge dans ces cas-là, et il
   * suffit à les rafraîchir tous les deux. Bug réel remonté sur
   * `ks_toyota_ae86_tuned`, dont la couche change le modèle **et** les skins.
   */
  let contentRevision = $state(0);

  const heroImg = $derived.by(() => {
    if (isCar && skins[previewSkin]?.preview) return previewSrc(skins[previewSkin].preview, contentRevision);
    const lay = detail?.track?.layouts[previewLayout];
    if (!isCar && lay?.preview) return previewSrc(lay.preview, contentRevision);
    return previewSrc(detail?.preview ?? null, contentRevision);
  });

  async function filterByPack() {
    if (!detail?.source_pack) return;
    if (await requestSection(detail.kind === "Track" ? "tracks" : "cars")) {
      nav.search = detail.source_pack;
    }
  }

  // Ouvre la fiche du pack (§4.4). La fiche du mod reste dessous : la fermer
  // y ramène, ce qui est le seul chemin par lequel on arrive ici.
  function openPack() {
    if (detail?.source_pack) nav.openPack = detail.source_pack;
  }

  async function openSibling(c: ModCard) {
    if (await requestSection(c.kind === "Track" ? "tracks" : "cars")) {
      nav.openMod = c.id_interne;
    }
  }

  /** Le menu ⋮ et l'historique des versions (§6.3, §10) : `$lib/detail/actions`. */
  const actions = new DetailActions({
    get id() {
      return id;
    },
    get detail() {
      return detail;
    },
    get isCar() {
      return isCar;
    },
    get packSiblings() {
      return siblings.length;
    },
    activeSound() {
      const on = isCar ? sounds.list.find((s) => s.is_active) : undefined;
      return on ? { id: on.id, name: on.display_name_user ?? on.name } : null;
    },
    async showroomSkin() {
      // Attend que le skin sélectionné soit connu (sinon course possible avec
      // le chargement de la fiche → showroom ouvert sans skin, voiture blanche).
      await skinsLoadPromise;
      return skins[previewSkin]?.id ?? null;
    },
    reload,
    refresh: refreshEntity,
    changed: () => onchange?.(),
    close: () => onclose(),
    setError: (message) => (actionError = message),
  });
  const menuItems = $derived(actions.menu());

  /** Recharge la fiche + les couches + les ressources (après compositing/
   * import) en préservant le layout sélectionné : activer une couche ajoute
   * souvent des layouts (§4.4). */
  /** Enregistre une surcharge (§5bis.3) puis recharge la fiche. `null` =
   * renoncer et revenir à ce qu'annonce le fichier du mod. La bibliothèque est
   * prévenue (`bumpLibraryVersion`, via `onchange`) : un nom change aussi la
   * liste et le bloc SESSION, pas seulement cette page. */
  async function saveOverride(field: "display_name_user" | "description_user", value: string | null) {
    try {
      await setModField(id, field, value);
      await refreshEntity();
      onchange?.();
    } catch (e) {
      actionError = errorText(e);
    }
  }

  /** The header form (name, brand, categories, year): each changed field is saved where its
   * decision lives, then the sheet and the library reload once. None of it
   * touches the mod's files (golden rule 1). The year goes through the tech
   * sheet's decisions (FICHE§8) for cars and tracks alike: one place says what
   * the year is, and the library already reads it there. */
  async function saveIdentity(patch: IdentityPatch) {
    actionError = "";
    try {
      if (patch.name !== undefined) await setModField(id, "display_name_user", patch.name);
      if (patch.brand !== undefined) await setModBrand(id, patch.brand);
      if (patch.category !== undefined) {
        // The form holds a class by its name; the decision is written by id.
        const tag =
          patch.category === null ? null : classIdOfName(patch.category, await listCategoryChoices("Car"), t);
        await applyCategoryOp([id], tag === null ? { op: "reset" } : { op: "force", tag });
      }
      for (const tag of patch.categories?.remove ?? []) await applyCategoryOp([id], { op: "remove", tag });
      for (const tag of patch.categories?.add ?? []) await applyCategoryOp([id], { op: "add", tag });
      if (patch.year !== undefined) {
        await saveTechSheet(
          id,
          patch.year === null ? [{ field: "year", value: null, revert: true }] : [{ field: "year", value: patch.year }],
        );
      }
    } catch (e) {
      actionError = errorText(e);
    }
    // Reloaded even when a write failed: the ones before it are saved, and the
    // page must show them rather than the state it had.
    try {
      await refreshEntity();
      onchange?.();
    } catch (e) {
      actionError ||= errorText(e);
    }
  }

  /** A gesture on the category (REGLES§3 level 4): the decision is written in
   * the base, then the sheet and the library reload. */
  async function categoryOp(op: CategoryOp) {
    actionError = "";
    try {
      await applyCategoryOp([id], op);
    } catch (e) {
      actionError = errorText(e);
    }
    try {
      await refreshEntity();
      onchange?.();
    } catch (e) {
      actionError ||= errorText(e);
    }
  }

  /** What the header form starts from. The year's original is the tech sheet's
   * fallback for a car (a table can give one the files do not), the file's own
   * otherwise. */
  function identityOf(d: ModDetail): FicheIdentity {
    const sheetYear = d.tech?.fallback.year?.value;
    return {
      name: { value: d.display_name ?? d.id_interne, original: d.display_name_file, overridden: !!d.display_name_user },
      brand: isCar
        ? {
            value: d.brand,
            original: d.brand_auto,
            overridden: !!d.brand_user,
            suggestions: listCarBrands,
          }
        : undefined,
      category: isCar
        ? {
            value: d.class_id ? className(d.class_id) : null,
            original: d.class_auto ? className(d.class_auto) : null,
            overridden: d.category_source === "manual",
            suggestions: async () => (await listCategoryChoices("Car")).map(className),
          }
        : undefined,
      categories: isCar
        ? undefined
        : {
            value: d.categories,
            original: d.categories_auto,
            overridden: d.categories_added.length > 0 || d.categories_removed.length > 0,
            suggestions: () => listCategoryChoices("Track"),
          },
      year: {
        value: d.year,
        original: typeof sheetYear === "number" ? sheetYear : d.year_file,
        overridden: d.year_edited,
      },
      onsave: (patch) => void saveIdentity(patch),
    };
  }

  /** The tech sheet was corrected (FICHE§8): the page reloads, and so does the
   * library — its spec columns, year and country follow the sheet. */
  async function techSaved() {
    await refreshEntity();
    onchange?.();
  }

  /** Note libre (§9). Passe par la commande commune à tous les types plutôt
   * que par `setModField` : c'est la même colonne sur les cinq tables, et le
   * même geste. */
  async function saveNote(value: string | null) {
    try {
      await setEntityNote("MOD", id, value ?? "");
      await refreshEntity();
      onchange?.();
    } catch (e) {
      actionError = errorText(e);
    }
  }

  async function refreshEntity() {
    const current = id;
    const d = await getModDetail(current);
    if (current !== id) return;
    if (d) {
      const prevLayoutId = detail?.track?.layouts[previewLayout]?.id;
      detail = d;
      if (!isCar && d.track) {
        const li = d.track.layouts.findIndex((l) => l.id === prevLayoutId);
        previewLayout = li >= 0 ? li : Math.min(previewLayout, Math.max(0, d.track.layouts.length - 1));
        resyncStaleSessionLayout(current, d.track.layouts);
      }
    }
    if (isCar) {
      // Le skin regardé se retrouve **par son identité**, jamais par son rang :
      // une couche qui va et vient ajoute ou retire des skins, et un index
      // conservé tel quel désigne alors une autre livrée — ou plus rien. Même
      // règle que le layout d'un circuit, quelques lignes plus haut.
      const prevSkinId = skins[previewSkin]?.id;
      const s = await listModSkins(current);
      if (current === id) {
        skins = s;
        const si = s.findIndex((sk) => sk.id === prevSkinId);
        previewSkin = si >= 0 ? si : Math.min(previewSkin, Math.max(0, s.length - 1));
      }
      // Les sons aussi : importer un mod de son pendant que la fiche de sa
      // voiture est ouverte doit le faire apparaître dans la liste. Ils
      // manquaient ici, et seuls un aller-retour hors de la fiche ou une
      // activation les rechargeaient.
      await sounds.load(current);
    } else {
      await trackSkins.load(current);
    }
  }


  // The in-app 3D preview lives in `DetailHero`, next to the photo it replaces.
  /** Panneau de réglages posé sur l'aperçu. Ouvert, il garde la barre d'outils
   * visible même quand la souris s'en va — sinon régler un curseur la ferait
   * disparaître sous les doigts. */
  let preview3dPanel = $state(false);

  // Résolu une fois les skins de la fiche courante chargés (§skin sélectionné) —
  // le showroom l'attend pour ne jamais ouvrir avant de connaître le skin
  // sélectionné (sinon SKIN= part vide → voiture toute blanche au 1er affichage,
  // course entre le chargement de `detail` et celui de `skins`).
  let skinsLoadResolve: (() => void) | null = null;
  let skinsLoadPromise: Promise<void> = Promise.resolve();

  // A tab asked for while this very sheet is already open: the opening effect
  // below does not run again for the same car, so nothing would consume the
  // request — the tab stayed put, and the request came out at the next sheet
  // opened. On a change of car the opening effect takes it instead: the
  // loaded detail is still the previous car's, which this one checks.
  $effect(() => {
    const wanted = nav.openTab;
    const current = id;
    if (!wanted) return;
    untrack(() => {
      if (detail?.id_interne !== current) return;
      activeTab = wanted;
      nav.openTab = null;
    });
  });

  $effect(() => {
    const current = id;
    actionError = "";
    // The tab a link asked for, consumed like `openSkin` below: a one-off
    // intention, not a dependency of this effect.
    activeTab = untrack(() => {
      const wanted = nav.openTab;
      nav.openTab = null;
      return wanted ?? "content";
    });
    pickerOpen = false;
    textTab = "desc";
    siblings = [];
    previewLayout = 0;
    trackSkins.loading = true;
    getModDetail(current).then((d) => {
      if (current !== id) return;
      detail = d;
      // Autres entités du même pack (§4.4).
      if (d?.source_pack) {
        listLibrary().then((all) => {
          if (current !== id) return;
          siblings = all.filter((c) => c.source_pack === d.source_pack && c.id_interne !== d.id_interne);
        });
      }
      // Circuit : restaure le layout mémorisé pour cette entité.
      if (d && !isCar && d.track) {
        const savedLayout = getPreferredLayout(current);
        const li = d.track.layouts.findIndex((l) => l.id === savedLayout?.id);
        previewLayout = li >= 0 ? li : 0;
        resyncStaleSessionLayout(current, d.track.layouts);
      }
    });
    if (isCar) {
      skinsLoadPromise = new Promise((resolve) => {
        skinsLoadResolve = resolve;
      });
      // `untrack` obligatoire, et pas par précaution : `getPreferredSkin` lit
      // le cache de `ui_prefs.json`, qui est un `$state`. Lu à découvert dans
      // le corps de cet effet, il l'abonne à **toutes** les préférences de
      // l'app — si bien qu'un curseur de l'aperçu 3D, en écrivant sa valeur,
      // relançait le chargement complet de la fiche : skins rechargés, skin
      // sélectionné réinitialisé, donc aperçu 3D remonté et retour à la photo.
      // C'est une restauration ponctuelle à l'ouverture, jamais une dépendance.
      const savedSkin = untrack(() => getPreferredSkin(current));
      // Livrée demandée par l'inventaire (§4.2). Lue en `untrack` comme la
      // préférence juste au-dessus : c'est une intention ponctuelle, pas une
      // dépendance de cet effet — et elle est consommée, donc remise à `null`.
      const wanted = untrack(() => {
        const w = nav.openSkin;
        nav.openSkin = null;
        return w;
      });
      listModSkins(current)
        .then((s) => {
          if (current !== id) return;
          skins = s;
          // La demande l'emporte sur la préférence enregistrée : on vient de
          // cliquer cette livrée-là.
          const wi = wanted ? s.findIndex((x) => x.id === wanted) : -1;
          const pi = wi >= 0 ? wi : s.findIndex((x) => x.id === savedSkin?.id);
          previewSkin = pi >= 0 ? pi : 0;
          // Venir voir une livrée vaut la choisir : `selectSkin` la mémorise et
          // met à jour le duo de session, exactement comme un clic dans le
          // sélecteur. C'est la convention de l'app — la bibliothèque met déjà
          // la voiture en session dès qu'on la sélectionne — et s'en écarter
          // ici laisserait l'utilisateur sans moyen évident de choisir ce qu'il
          // a sous les yeux.
          if (wi >= 0) selectSkin(wi);
        })
        .finally(() => skinsLoadResolve?.());
      sounds.load(current);
    } else {
      trackSkins.load(current);
    }

    screenshotsCount = null;
    replaysCount = null;
    resourcesCount = null;
    extrasCount = null;
    listMediaScreenshots(current)
      .then((f) => {
        if (current === id) screenshotsCount = f.length;
      })
      .catch(() => {});
    listMediaReplays(current)
      .then((f) => {
        if (current === id) replaysCount = f.length;
      })
      .catch(() => {});
    listModResources(current)
      .then((f) => {
        if (current === id) resourcesCount = f.length;
      })
      .catch(() => {});
    listModExtras(current)
      .then((f) => {
        if (current === id) extrasCount = f.length;
      })
      .catch(() => {});
  });

  // Curseur manette à l'ouverture de la fiche (§7.4bis). Sans point de départ
  // désigné, `moveFocus` part du premier élément focusable de la page — le
  // bouton « retour » — et rejoindre les skins demandait une dizaine d'appuis.
  // La grille de skins (ou de layouts) est ce qu'on vient régler ici, donc
  // c'est là que le curseur se pose, sur la vignette **sélectionnée** : par
  // défaut la première, celle mémorisée sinon.
  //
  // Une seule fois par mod ouvert : le curseur appartient à l'utilisateur dès
  // qu'il l'a bougé, le lui reprendre à chaque rechargement de la fiche serait
  // pire que de ne rien faire.
  let cursorPlacedFor: string | null = null;
  $effect(() => {
    const current = id;
    // Dépendances explicites : le curseur ne se pose qu'une fois les vignettes
    // rendues, donc après l'arrivée des skins (voiture) ou de la fiche (circuit).
    const ready = isCar ? skins.length > 0 : !!detail?.track?.layouts.length;
    if (!ready || cursorPlacedFor === current || !isGamepadDriving()) return;
    cursorPlacedFor = current;
    tick().then(() => {
      if (current !== id) return;
      focusGamepadElement(document.querySelector<HTMLElement>(".skin.preview"));
    });
  });

  // Chiffre de l'onglet Backgrounds (circuits seulement) : dépend en plus du
  // layout sélectionné (même filtrage que MediaBackgrounds), donc effet
  // séparé plutôt que mêlé au chargement de la fiche ci-dessus.
  const currentLayoutId = $derived(!isCar ? (detail?.track?.layouts[previewLayout]?.id ?? null) : null);
  $effect(() => {
    if (isCar) return;
    const current = id;
    const layout = currentLayoutId;
    backgroundsCount = null;
    listMediaBackgrounds(current, layout)
      .then((f) => {
        if (current === id && layout === currentLayoutId) backgroundsCount = f.length;
      })
      .catch(() => {});
  });

  // Un import, une activation ou une suppression peuvent survenir depuis
  // n'importe quel écran (§4.2/§ resynchronisation) et concerner le mod
  // ouvert (ex. une extension importée, désactivée depuis le panneau
  // compact). Dès que la bibliothèque change, recharger la fiche — hors du
  // suivi réactif : ne dépend pas de `id` (évite un double rechargement à la
  // navigation).
  onLibraryChange(() => queueMicrotask(() => void refreshEntity()));

  async function reload() {
    detail = await getModDetail(id);
  }

  // Sélectionner un skin (SESSION§1/§8.3) : mémorisé par voiture ET poussé dans
  // le duo de session (visible dans le menu). Remplace l'ancienne « étoile ».
  function selectSkin(i: number) {
    previewSkin = i;
    if (!detail) return;
    const sk = skins[i];
    if (sk) setPreferredSkin(detail.id_interne, sk);
    // In the showcase too (ESPACE§6): the session column then says what is
    // missing, as for a click in the library.
    // Marque et année seulement (SPEC SESSION§1) : la livrée a sa propre ligne
    // dans la colonne de session.
    const meta = [detail.brand, detail.year].filter(Boolean).join(" · ");
    pickSession("Car", {
      id: detail.id_interne,
      name: detail.display_name ?? detail.id_interne,
      meta,
      preview: sk?.preview ?? detail.preview,
      layout: null,
      skin: sk?.id ?? null,
      outline: null,
    });
    // Un showroom déjà ouvert garde le skin avec lequel il a été lancé : il
    // n'a pas de mécanisme connu pour en changer à chaud (pas d'IPC vers
    // acShowroom.exe, voir docs/showroom-3d-preview-research.md). Le prochain
    // clic sur « Aperçu 3D » prendra le nouveau skin.
  }

  // Sélectionner un layout de circuit : mémorisé + poussé dans le duo de session
  // (photo + tracé en surimpression dans le menu).
  /** Si le layout mémorisé comme choix de session (SESSION§1) pour cette entité a
   * disparu (couche retirée/réordonnée, §4.4) alors qu'il s'agit bien de
   * l'entité de la fiche courante, le resynchronise — sinon un layout fantôme
   * reste affiché dans la barre latérale et proposé au lancement, alors qu'il
   * n'existe plus sur le disque. Suppose `detail` déjà à jour à l'appel. */
  function resyncStaleSessionLayout(trackId: string, layouts: LayoutItem[]): void {
    if (nav.sessionTrack?.id !== trackId || !nav.sessionTrack.layout) return;
    if (layouts.some((l) => l.id === nav.sessionTrack?.layout)) return;
    selectLayout(previewLayout);
  }

  function selectLayout(i: number) {
    previewLayout = i;
    if (!detail?.track) return;
    const l = detail.track.layouts[i];
    if (l) setPreferredLayout(detail.id_interne, l);
    // L'auteur seul : le tracé a sa propre ligne, le nom est juste au-dessus.
    const meta = detail.author ?? "";
    pickSession("Track", {
      id: detail.id_interne,
      name: detail.display_name ?? detail.id_interne,
      meta,
      preview: l?.preview ?? detail.preview,
      layout: l?.id ?? null,
      skin: null,
      outline: l?.outline ?? detail.outline,
    });
  }

  async function toggleFav() {
    if (!detail) return;
    detail.is_favorite = !detail.is_favorite;
    await setFavorite(detail.id_interne, detail.is_favorite);
    onchange?.();
  }

  async function addManual(tag: string) {
    if (!detail || detail.tags_manual.includes(tag)) return;
    detail.tags_manual = [...detail.tags_manual, tag];
    await setManualTags(detail.id_interne, detail.tags_manual);
    onchange?.();
  }

  async function removeManual(tag: string) {
    if (!detail) return;
    detail.tags_manual = detail.tags_manual.filter((x) => x !== tag);
    await setManualTags(detail.id_interne, detail.tags_manual);
    onchange?.();
  }

  /** Sous-titre de l'en-tête (§6.1) : ce qui identifie l'objet en une ligne,
   * auteur compris — c'est une propriété du mod, elle n'a rien à faire en bas
   * de colonne. Les parties absentes ne laissent pas de séparateur orphelin. */
  const subtitle = $derived.by(() => {
    const d = detail;
    if (!d) return "";
    // Un circuit n'a ni marque ni classe : sa ligne d'identité se réduisait à
    // son auteur. Ce qui l'identifie, c'est sa longueur, le nombre de tracés
    // qu'il porte (maquette écran 7) et son année quand on la connaît. Le
    // décompte ne s'affiche qu'à partir de deux — « 1 tracé » n'apprend rien,
    // et c'est aussi ce qui évite un pluriel que l'i18n ne sait pas accorder.
    const layouts = d.track?.layouts ?? [];
    const parts = isCar
      ? [d.brand, d.year ? String(d.year) : null, d.car_class ? d.car_class.toUpperCase() : null]
      : [
          trackLength(layouts[previewLayout]?.length),
          d.track_level ? trackLevelLabel(d.track_level) : null,
          layouts.length > 1 ? t("detail.layoutCount", { count: layouts.length }) : null,
          d.year ? String(d.year) : null,
        ];
    parts.push(d.author ? t("detail.byAuthor", { author: d.author }) : null);
    return parts.filter(Boolean).join(" · ");
  });

</script>

<div class="page">
  <!-- Fiches posées PAR-DESSUS celle du mod : une couche (REFONTE§8.4), un mod greffé
       (§4.3). La fermer ramène ici, ce qui est le chemin par lequel on y est
       arrivé — même disposition que la fiche d'un pack. -->
  {#if openLayer}
    <div class="sheet-wrap">
      <LayerDetail
        layer={openLayer.layer}
        hostName={detail?.display_name ?? null}
        siblingCount={openLayer.siblings}
        onclose={() => (openLayer = null)}
        onchanged={() => {
          contentRevision += 1;
          void refreshEntity();
        }}
      />
    </div>
  {:else if openAttached}
    <div class="sheet-wrap">
      <AttachedModSheet
        bind:row={openAttached}
        hostId={id}
        onattached={(rows) => (attached = rows)}
        onerror={(m) => (actionError = m)}
      />
    </div>
  {:else if !detail}
    <div class="empty">{t("common.loading")}</div>
  {:else}
    {@const d = detail}
    {@const emblem = isCar ? carEmblem(d.badge, d.brand) : null}
    <FicheHeader
      flush
      onback={onclose}
      backLabel={t("detail.backTooltip")}
      glyph={isCar ? "▤" : "◠"}
      image={emblem ? previewSrc(emblem.path) : null}
      imageAlt={d.brand ?? ""}
      imagePlaque={emblem?.plaque ?? false}
      name={d.display_name ?? d.id_interne}
      {subtitle}
      usage={isCar ? usageLine(d) : undefined}
      category={shownClass(d)}
      categoryEdit={isCar
        ? {
            choices: () => listCategoryChoices("Car"),
            current: d.class_id,
            labelOf: className,
            parseNew: (draft, ids) => classIdOfName(draft, ids, t),
            forced: d.category_source === "manual",
            computed: d.class_auto ? className(d.class_auto) : null,
            onpick: (tag) => void categoryOp({ op: "force", tag }),
            onreset: () => void categoryOp({ op: "reset" }),
          }
        : undefined}
      identity={identityOf(d)}
      deployment={{ active: d.active, stock: d.is_stock, unmanaged: d.is_unmanaged, showcase: d.showcase }}
      favorite={{ on: d.is_favorite, ontoggle: toggleFav }}
      actions={menuItems}
    />

    <Tabs flush tabs={tabItems} active={activeTab} onselect={(v) => (activeTab = v as DetailTab)} />

    <UpdateBanner kind={isCar ? "Car" : "Track"} id={d.id_interne} />
    <CorrectionsBlock id={d.id_interne} />
    {#if d.showcase}
      <ShowcaseBanner
        kind={isCar ? "Car" : "Track"}
        id={d.id_interne}
        name={d.display_name ?? d.id_interne}
        onrecovered={() => {
          contentRevision += 1;
          void refreshEntity();
          onchange?.();
        }}
      />
    {/if}

    {#if actionError}<div class="errbox">{actionError}</div>{/if}
    {#if actions.reinstallOk}<div class="export-ok">{t("detail.reinstallSuccess")}</div>{/if}
    {#if actions.versionNotice}<div class="export-ok">{actions.versionNotice}</div>{/if}
    {#if actions.exportResult}
      <div class="export-ok">
        {t("detail.exportSuccess", { count: actions.exportResult.included.length })}
        {#if actions.exportResult.warnings.length}
          <ul class="export-warn">{#each actions.exportResult.warnings as w}<li>⚠ {w}</li>{/each}</ul>
        {/if}
      </div>
    {/if}

    {#if activeTab === "content"}
    <!-- RANGÉE HAUTE : héros + panneau données -->
    <div class="row top" class:track={!isCar}>
      <!-- Colonne principale (§7.2) : l'aperçu, le sélecteur qui le pilote,
           puis le bloc textuel en dernier — sa longueur est imprévisible, il ne
           doit donc rien repousser. Le sélecteur est un FRÈRE du héros et non
           son enfant : `.hero` est un conteneur flex centré à ratio fixe, un
           second enfant s'y retrouvait posé au milieu de l'image (signalé). -->
      <div class="maincol">
        <DetailHero
          car={isCar}
          modId={d.id_interne}
          name={d.display_name ?? d.id_interne}
          image={heroImg}
          skinId={skins[previewSkin]?.id ?? null}
          carClass={d.car_class}
          revision={contentRevision}
          outline={isCar ? null : previewSrc(d.track?.layouts[previewLayout]?.outline ?? null)}
          freed={d.showcase}
          showroomBusy={actions.showroomBusy}
          bind:panelOpen={preview3dPanel}
        />
      </div>

      <div class="data">
        {#if isCar}
          <!-- Keyed on the car: another car opened under an open edit form
               closes it, rather than carrying one car's draft onto the next. -->
          {#key d.id_interne}<CarSpecsBlock detail={d} onchanged={techSaved} />{/key}
          <EngineSoundBlock
            modId={d.id_interne}
            sounds={sounds.list}
            busy={sounds.busy}
            freed={d.showcase}
            onpick={(subId) => sounds.pick(subId)}
            onlisten={(subId) => sounds.listen(subId)}
          />
          <PickerCard
            title={t("detail.skinsLabel")}
            items={skins.map((sk) => ({
              id: sk.id,
              name: sk.name,
              // `livery.png` — couleurs et motif de la livrée seule — et non la
              // photo de la voiture entière : à 20 px dans une liste déroulante,
              // celle-ci ne montre plus rien. Même choix que le sélecteur de la
              // colonne de session, et la convention de CM. La photo reprend ses
              // droits dans la grille dépliée, où elle a la place.
              thumb: previewSrc(sk.livery ?? sk.preview, contentRevision),
              image: previewSrc(sk.preview, contentRevision),
              livery: previewSrc(sk.livery, contentRevision),
              mark: sk.id === thumbSkinId ? t("detail.thumbnailSkin") : null,
            }))}
            index={previewSkin}
            onpick={selectSkin}
            oncontext={(index, e) => (skinMenu = { x: e.clientX, y: e.clientY, index })}
            expanded={pickerOpen}
            ontoggle={() => (pickerOpen = !pickerOpen)}
            emptyText={t("detail.noSkins")}
            cellTitle={t("detail.chooseSkinTooltip")}
          />
          <!-- The car as driven (RESULTAT§10): with its data, under the skins. -->
          <MyTimes modId={d.id_interne} isCar={true} />
        {:else}
          <TrackInfoBlock
            detail={d}
            layout={d.track?.layouts[previewLayout]}
            addedLayouts={layoutOrigins.length}
          />
          <TrackSkinsBlock
            skins={trackSkins.list}
            active={trackSkins.active}
            loading={trackSkins.loading}
            busy={trackSkins.busy}
            ontoggle={(name) => trackSkins.toggle(name)}
          />
          <!-- Même carte que le sélecteur de livrée, et même raison : il vit
               parmi les cartes de la colonne, il en prend le cadre. -->
          <PickerCard
            title={t("detail.layoutsLabel")}
            fit="contain"
            items={d.track?.layouts.map((l, i) => {
              const from = originOf(l.id);
              const outline = previewSrc(l.outline);
              return {
                id: l.id || String(i),
                name: l.name,
                thumb: outline,
                image: outline,
                origin: from
                  ? {
                      label: t("detail.layoutFromLayer"),
                      title: t("detail.layoutFromLayerTip", { layer: from.layer_name }),
                    }
                  : null,
              };
            }) ?? null}
            index={previewLayout}
            onpick={selectLayout}
            expanded={pickerOpen}
            ontoggle={() => (pickerOpen = !pickerOpen)}
            emptyText={t("detail.singleLayout")}
            cellTitle={t("detail.chooseLayoutTooltip")}
            note={trackLength(d.track?.layouts[previewLayout]?.length) ?? undefined}
          />
          <MyTimes
            modId={d.id_interne}
            isCar={false}
            layoutNames={Object.fromEntries((d.track?.layouts ?? []).map((l) => [l.id, l.name]))}
          />
          <TrackOnline trackId={d.id_interne} layouts={d.track?.layouts.map((l) => l.id) ?? []} />
        {/if}
      </div>
    </div>

    <!-- ZONE 2 — le bloc de lecture, pleine largeur mais **contenu centré sur
         une largeur de mesure**. Il occupait jusqu'ici le bas de la colonne de
         gauche, où une description de trois mots laissait la colonne de droite
         courir seule sur toute la hauteur de la page. Sorti de la rangée, il la
         laisse se refermer sur la hauteur de l'aperçu, et gagne au passage une
         ligne lisible : un paragraphe qui court sur 900 px se relit mal, l'œil
         perdant le début de la ligne suivante. -->
    {@const description = shownDescription(d, i18n.locale)}
    <DescriptionCard
      car={isCar}
      modKey={d.id_interne}
      text={description.text}
      original={description.original}
      overridden={!!d.description_user}
      notes={d.notes_user ?? null}
      {wikiPanel}
      bind:tab={textTab}
      ondescription={(v) => saveOverride("description_user", v)}
      onnote={saveNote}
      onreloadwiki={reloadWiki}
    />

    {:else if activeTab === "media"}
      <!-- Quatre blocs, deux groupes (REFONTE§7.8) : ce que TU as produit (captures,
           replays), puis ce qui est LIVRÉ avec le mod (ressources, fonds).
           Aucun n'est masqué quand il est vide : ses actions « Ouvrir le
           dossier » et « Lier un fichier… » sont la seule voie pour y ajouter
           quelque chose. -->
      <div class="tab-body stack">
        {#if isCar && detail}
          {@const thumbSkin = skins.find((sk) => sk.id === thumbSkinId)}
          <MediaThumbnails
            carId={id}
            name={detail.display_name ?? detail.id_interne}
            skin={getThumbnailSkin(id)?.id ?? null}
            photo={previewSrc(thumbSkin?.preview ?? detail.preview, contentRevision)}
            photoLabel={detail.is_stock ? t("detail.thumbnailOriginalGame") : t("detail.thumbnailOriginalMod")}
            skinName={thumbSkin?.name ?? null}
          />
        {/if}
        <MediaScreenshots modId={id} onerror={(m) => (actionError = m)} oncount={(n) => (screenshotsCount = n)} />
        <MediaReplays modId={id} onerror={(m) => (actionError = m)} oncount={(n) => (replaysCount = n)} />
        <!-- Les documents livrés AVEC ce mod mais rangés à part (REFONTE§7.8) — une
             notice, un manuel, des notes de version — rejoignent la liste des
             ressources plutôt que d'ouvrir une carte chacun : trois cartes
             au-dessus d'une carte « Ressources » annonçant « aucun fichier
             annexe » disaient le contraire de la vérité. -->
        <ResourcesBlock
          modId={id}
          extras={attachedDocs.map((doc) => ({ id: doc.id, source: "other" as const, label: doc.name }))}
          onerror={(m) => (actionError = m)}
        />
        {#if !isCar}
          <MediaBackgrounds
            modId={id}
            layoutId={d.track?.layouts[previewLayout]?.id ?? null}
            onerror={(m) => (actionError = m)}
          />
        {/if}
      </div>
    {:else}
      <!-- Installation : d'où vient ce mod, ce que l'app en a fait, et ce qu'il
           a posé dans le jeu. Les étiquettes y sont aussi (REFONTE§7.5) : elles sont la
           matière première d'où la catégorie est dérivée, et on les ouvre au
           moment précis où la dérivation s'est trompée — c'est-à-dire en même
           temps que l'origine et les décisions d'import. -->
      <div class="tab-body install">
        <div class="col">
          <AttachedBlock rows={attached} onopen={(a) => void openAttachedFiche(a)} />
          <ExtrasBlock modId={id} ongamefolder={() => actions.showInGameFolder()} />
          <DecisionsBlock modId={id} />
        </div>
        <div class="col">
          <ProvenanceBlock
            detail={d}
            {siblings}
            busy={actions.packBusy}
            onfilterbypack={filterByPack}
            onopenpack={openPack}
            onopensibling={openSibling}
            onuninstallpack={() => void actions.uninstallPack()}
          />
          <HistoryBlock
            detail={d}
            busy={actions.busy}
            onactivateversion={(vid) => void actions.activate(vid)}
            ondeleteversion={(vid) => void actions.deleteVersion(vid)}
          />
          <LayersBlock
            modId={id}
            onchanged={() => {
              // Le contenu déployé vient de changer sous les mêmes chemins :
              // relire ne suffit pas, il faut aussi le dire (voir
              // `contentRevision`).
              contentRevision += 1;
              void refreshEntity();
            }}
            onerror={(m) => (actionError = m)}
            hostName={d.display_name}
            onopen={(layer, siblings) => (openLayer = { layer, siblings })}
          />
          <TagsBlock detail={d} onaddtag={addManual} onremovetag={removeManual} oncategory={categoryOp} />
          {#if d.csp_features.length}
            <!-- Les extensions CSP ont quitté les étiquettes (REFONTE§7.5) : elles
                 décrivent l'installation, pas le contenu. Une ligne grise
                 suffit — on ne les compose pas, on les constate. -->
            <section class="blk">
              <header class="blk-h">
                <span class="blk-t">{t("columns.csp")}</span>
                <span class="blk-n">{d.csp_features.length}</span>
              </header>
              <div class="blk-b csp-row">{#each d.csp_features as f}<span class="csp">{f}</span>{/each}</div>
            </section>
          {/if}
        </div>
      </div>
    {/if}
  {/if}
</div>


{#if skinMenu}
  <ContextMenu
    x={skinMenu.x}
    y={skinMenu.y}
    items={skinMenuItems(skinMenu.index)}
    onclose={() => (skinMenu = null)}
  />
{/if}

<style>
  .page {
    margin: -28px -32px;
    min-height: 100%;
    background: var(--card);
    /* Conteneur de référence des requêtes ci-dessous : c'est cette largeur-là,
       celle qui reste à la fiche, qui décide de la mise en colonnes. Also
       the container of `DescriptionCard`'s reading widths. */
    container: detail / inline-size;
  }
  .empty {
    color: var(--muted);
    text-align: center;
    padding: 80px 0;
  }
  /* Onglets : `Tabs.svelte` (variante `flush`), partagé avec Réglages,
     Add-ons et Règles de tags — plus de style local ici. */
  /* Fiche posée par-dessus celle du mod : même respiration que le corps d'un
     onglet, puisqu'elle en occupe la place. */
  .sheet-wrap {
    padding: 18px;
  }
  .tab-body {
    padding: 18px;
  }
  /* Médias : quatre blocs l'un sous l'autre, pleine largeur. Une grille de
     colonnes y mettrait côte à côte une galerie de vignettes et une liste de
     replays, qui n'ont ni la même largeur utile ni le même rythme. */
  .tab-body.stack {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  /* Installation : deux colonnes. À gauche ce que le mod a posé (souvent long
     — 34 dossiers pour une seule voiture), à droite d'où il vient et ce que
     l'app en a fait. */
  .tab-body.install {
    display: grid;
    grid-template-columns: 1.2fr 1fr;
    gap: 14px;
    align-items: start;
  }
  .tab-body.install .col {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-width: 0;
  }
  .errbox {
    margin: 10px 18px 0;
  }
  .export-ok {
    margin: 10px 18px 0;
    padding: 8px 10px;
    background: var(--green-dim);
    border: 1px solid var(--green-border);
    color: var(--green);
    font-size: 11.5px;
    line-height: 1.5;
  }
  .export-warn {
    list-style: none;
    margin-top: 6px;
    color: var(--yellow);
    font-size: 11px;
  }

  .row {
    display: grid;
    gap: 1px;
    /* Fond de page (`.page`, plus bas), pas une couleur de carte : c'est ce
       qui se voit dans l'interligne de 1px entre héros et panneau de
       données, et sous le héros lui-même quand celui-ci (16:9, jamais
       étiré — voir `.hero` dans DetailHero) est plus court que sa ligne. `--line`
       y ressortait comme un gris clair qui ne se voyait nulle part ailleurs
       (bug réel signalé). */
    background: var(--card);
  }
  .row.top {
    grid-template-columns: 1.4fr 1fr;
    /* **La rangée se referme sur son contenu.** Par défaut une colonne de
       grille s'étire à la hauteur de la plus haute, et le panneau de données —
       qui porte un fond — courait donc jusqu'en bas de la page alors qu'il
       n'avait de contenu que sur un tiers. Le vide se voyait surtout sur un
       circuit, dont la colonne est la plus maigre. Avec `start`, chaque colonne
       s'arrête où son contenu s'arrête, et le cas inverse — une colonne de
       droite plus haute que l'aperçu, un circuit à vingt habillages — se règle
       du même coup : elle s'allonge, l'aperçu reste aligné en haut, et rien ne
       casse la rangée. */
    align-items: start;
  }
  /* Une seule colonne quand la place manque : l'aperçu, puis le panneau.
     **Requête de conteneur et non de média** : la fiche ne voit pas la fenêtre
     mais ce qui lui reste une fois le rail et la colonne de session pris — et
     le zoom d'interface (un `zoom` CSS sur `<html>`, §13) déplace le seuil
     d'une requête de média sans déplacer la largeur réellement disponible. */
  @container detail (max-width: 1100px) {
    .row.top,
    .row.top.track {
      grid-template-columns: 1fr;
    }
  }
  .row.track {
    grid-template-columns: 1fr 1fr;
  }

  /* Colonne principale : le héros garde son ratio et sa taille propres, le
     sélecteur et le bloc textuel s'empilent dessous. */
  .maincol {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    /* `align-self` appartient désormais à la colonne, plus au héros : c'est
       elle qui est l'élément de grille. Sur le héros, dans une colonne flex,
       il ne voudrait plus dire « ne t'étire pas en hauteur » mais « ne t'étire
       pas en largeur » — et un héros de voiture, dont le média est en absolu,
       n'a pas de largeur propre : il se réduirait à rien. */
    align-self: start;
  }
  .data {
    background: var(--card);
    padding: 14px;
    min-width: 0;
  }
  /* La rangée se refermant sur son contenu, la marge basse de la dernière
     carte se lirait comme un reste de l'ancien fond qui courait jusqu'en bas.
     `:global` because the cards are now child components, whose root elements
     do not carry this component's scoping class. */
  .data > :global(:last-child) {
    margin-bottom: 0;
  }
  .csp-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .csp {
    font-size: 10px;
    color: var(--green);
    border: 1px solid var(--green-border);
    padding: 2px 8px;
  }

  .col {
    background: var(--card);
    padding: 14px;
  }
</style>
