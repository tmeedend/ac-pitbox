<script lang="ts">
  // Corps du rapport d'import (§4.2bis), sans son cadre : rendu à l'identique
  // dans le toast de fin (ImportToasts) et sur l'écran Import, qui garde le
  // dernier rapport consultable. Extrait justement pour ça — deux copies du
  // même balisage auraient divergé dès la première retouche.
  import { nav, requestSection } from "$lib/shell/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import {
    importState,
    openPendingDialog,
    putSoundBack,
    refreshPendingCount,
    soundKey,
  } from "$lib/workshop/importState.svelte";
  import { activateOther } from "$lib/inventory/others";
  import { activateMod, setLayerActive } from "$lib/library/library";
  import { errorText } from "$lib/errors";
  import type { ArchiveResult, SubImported } from "$lib/library/library";
  import { PENDING_ACTION_LABEL, type PendingAction } from "$lib/workshop/pending";

  interface Props {
    report: ArchiveResult[];
    /** Appelé juste avant d'ouvrir une fiche : le toast s'en sert pour se
     * REPLIER, sans quoi il recouvrirait la fiche qu'on vient d'ouvrir. Il se
     * fermait, avant — et on ouvre souvent plusieurs mods du même lot l'un
     * après l'autre, sans aucun chemin pour revenir au rapport. */
    onnavigate?: () => void;
  }
  const { report, onnavigate }: Props = $props();

  // Libellé + classe CSS de la pastille d'issue d'un mod importé.
  function outcomeChip(o: string): { cls: string; label: string } {
    if (o === "UPDATE_REPLACE" || o === "LAYER_REPLACE") return { cls: "upd", label: t("importOverlay.outcomeUpdate") };
    if (o === "LAYER_TWIN") return { cls: "ext", label: t("importOverlay.outcomeTwin") };
    if (o === "DUPLICATE" || o === "LAYER_DUPLICATE") return { cls: "dup", label: t("importOverlay.outcomeDuplicate") };
    if (o === "REHYDRATED" || o === "LAYER_REHYDRATED")
      return { cls: "upd", label: t("importOverlay.outcomeRehydrated") };
    if (o === "EXTENSION") return { cls: "ext", label: t("importOverlay.outcomeExtension") };
    if (o === "UNMANAGED") return { cls: "unm", label: t("importOverlay.outcomeUnmanaged") };
    if (o === "PARKED") return { cls: "ext", label: t("importOverlay.outcomeParked") };
    if (o === "HOST_MISSING" || o === "HOST_UNKNOWN")
      return { cls: "unm", label: t("importOverlay.outcomeHostMissing") };
    return { cls: "new", label: t("importOverlay.outcomeNew") };
  }

  /** Mods back from the showcase activated from this report: `"ok"`, or why
   * not. */
  let activation = $state<Record<string, string>>({});

  async function activateBack(id: string): Promise<void> {
    try {
      await activateMod(id);
      activation = { ...activation, [id]: "ok" };
    } catch (e) {
      activation = { ...activation, [id]: errorText(e) };
    }
  }

  /** Ouvre la fiche d'un contenu. Pour une couche, `id` est déjà celui du
   * contenu de base (§4.4) : c'est donc lui qui s'ouvre. */
  async function openContent(id: string, kind: string): Promise<void> {
    onnavigate?.();
    if (await requestSection(kind === "Track" ? "tracks" : "cars")) nav.openMod = id;
  }

  async function openSection(section: string): Promise<void> {
    onnavigate?.();
    await requestSection(section);
  }

  // --- Composants optionnels (§4.6bis) ------------------------------------
  //
  // Livrés par l'auteur dans une archive à part **et** modifiant le jeu de
  // base : l'app les a rangés sans les activer, parce qu'aucun des deux
  // défauts n'est sûr. La question est posée ici, en fin de lot — jamais
  // pendant, un import de cinquante mods ne doit pas s'interrompre.
  //
  // Ne rien décider est une réponse valable : le composant reste en
  // bibliothèque, activable depuis l'écran « Autres mods » quand on veut.
  type Optional = { id: string; name: string; replaces: number; activate: () => Promise<unknown> };
  const optionals = $derived<Optional[]>(
    report.flatMap((a) => [
      ...(a.others ?? [])
        .filter((o) => o.optional)
        .map((o) => ({ id: o.id, name: o.id, replaces: o.game_files_replaced ?? 0, activate: () => activateOther(o.id) })),
      // A layer its author ships as an option (PITBOX§6.2).
      ...a.mods.flatMap((m) => {
        const layer = m.optional ? m.layer_id : undefined;
        return layer
          ? [{ id: layer, name: m.source_name ?? m.id_interne, replaces: 0, activate: () => setLayerActive(layer, true) }]
          : [];
      }),
    ]),
  );

  /** État local par composant — le rapport vit en mémoire, ces choix aussi. */
  let settled = $state<Record<string, "installed" | "skipped">>({});
  let installing = $state<string | null>(null);
  let optionalError = $state<string | null>(null);

  async function install(o: Optional) {
    installing = o.id;
    optionalError = null;
    try {
      await o.activate();
      settled = { ...settled, [o.id]: "installed" };
    } catch (e) {
      optionalError = errorText(e);
    } finally {
      installing = null;
    }
  }

  // --- Dossiers proposés (§4.6ter) ----------------------------------------
  //
  // Le rapport n'en garde qu'un bandeau : la décision se prend dans une modale
  // (`PendingDialog`), parce qu'elle demande un titre, une description libre,
  // une notice, un avertissement et jusqu'à quatre réponses — de quoi rendre
  // la pile de notifications, large de 380 px, illisible.
  //
  // Le compte vit dans `importState`, partagé avec la modale : deux compteurs
  // locaux avaient divergé dès le premier arbitrage.
  $effect(() => {
    void report;
    void refreshPendingCount();
  });

  /** Folders given the answer from a previous import instead of a question,
   * one line per folder name and answer across the batch: twenty cars
   * keeping their `Wallpapers/` is one line, not twenty. Applied without
   * asking, so it has to be read somewhere (§4.6). */
  const reapplied = $derived.by(() => {
    const lines = new Map<string, { name: string; action: PendingAction; count: number }>();
    for (const r of report.flatMap((a) => a.reapplied ?? [])) {
      const key = `${r.name.toLowerCase()}|${r.action}`;
      const line = lines.get(key) ?? { name: r.name, action: r.action, count: 0 };
      line.count++;
      lines.set(key, line);
    }
    return [...lines.values()];
  });

  /** Skins et sons regroupés par contenu parent : un pack de quarante livrées
   * ferait déborder le rapport à raison d'une ligne chacune, alors qu'il n'y a
   * qu'une seule fiche à ouvrir au bout. */
  function subsByParent(
    subs: SubImported[],
  ): { id: string; kind: string; skins: number; sounds: number; orphan: boolean }[] {
    const groups = new Map<string, { id: string; kind: string; skins: number; sounds: number; orphan: boolean }>();
    // Un sous-élément en attente de décision n'a **rien** rangé : le compter
    // ferait annoncer au rapport une livrée qui n'existe nulle part. Il vit
    // dans la fenêtre d'arbitrage, pas ici.
    for (const s of subs.filter((x) => !x.awaiting_decision && x.change === "added")) {
      const g = groups.get(s.parent_id) ?? {
        id: s.parent_id,
        kind: s.sub_type === "TRACK_SKIN" ? "Track" : "Car",
        skins: 0,
        sounds: 0,
        // Hôte absent (§4.3bis) : rangé sous l'id visé, mais rien n'est posé
        // dans le jeu. C'était le cas le plus silencieux de l'import — le
        // backend le savait, aucun écran ne le disait.
        orphan: false,
      };
      if (s.sub_type === "SOUND") g.sounds++;
      else g.skins++;
      if (!s.parent_known) g.orphan = true;
      groups.set(s.parent_id, g);
    }
    return [...groups.values()];
  }
</script>

{#if importState.pendingCount}
  <!-- Une ligne, pas une section : la question se pose dans la modale, qui
       s'ouvre toute seule en fin de lot. Cette ligne sert à y revenir. -->
  <button class="pend-bar" type="button" onclick={openPendingDialog}>
    <span class="pend-bar-l">{t("importOverlay.pendingBarLine", { count: importState.pendingCount })}</span>
    <span class="pend-bar-a">{t("importOverlay.pendingOpen")}</span>
  </button>
{/if}

{#each reapplied as r (`${r.name}|${r.action}`)}
  <div class="r-line shared">
    {t("importOverlay.reappliedLine", { name: r.name, count: r.count, action: t(PENDING_ACTION_LABEL[r.action]) })}
  </div>
{/each}

{#if optionals.length}
  <!-- En tête du rapport : c'est la seule chose qui attend une réponse. -->
  <section class="opt">
    <div class="opt-h">{t("importOverlay.optionalTitle")}</div>
    <p class="opt-note">{t("importOverlay.optionalNote")}</p>
    {#each optionals as o (o.id)}
      <div class="opt-row">
        <span class="opt-nm mono">{o.name}</span>
        {#if o.replaces}<span class="opt-n">{t("importOverlay.optionalReplaces", { count: o.replaces })}</span>{/if}
        {#if settled[o.id] === "installed"}
          <span class="opt-done">{t("importOverlay.optionalInstalled")}</span>
        {:else if settled[o.id] === "skipped"}
          <span class="opt-skip">{t("importOverlay.optionalSkipped")}</span>
        {:else}
          <button class="btn" type="button" disabled={installing === o.id} onclick={() => install(o)}>
            {t("importOverlay.optionalInstall")}
          </button>
          <button
            class="btn ghost"
            type="button"
            onclick={() => (settled = { ...settled, [o.id]: "skipped" })}
          >
            {t("importOverlay.optionalSkip")}
          </button>
        {/if}
      </div>
    {/each}
    {#if optionalError}<p class="opt-err">{optionalError}</p>{/if}
  </section>
{/if}

{#each report as a}
  {#if a.error}
    <div class="r-line err">⚠ {a.archive} — {errorText(a.error)}</div>
  {/if}
  {#each a.mods as m}
    {@const chip = outcomeChip(m.outcome)}
    <!-- Un mod resté AMBIGU n'a rien écrit (§4.4) : il n'y a pas de fiche à
         ouvrir tant que l'utilisateur n'a pas tranché. Même chose pour un
         fragment (§4.3bis) : écarté, il n'a rien écrit ; gardé en attente, la
         fiche qu'il faudrait ouvrir est celle d'un mod qui n'existe pas encore. -->
    {@const openable = !["AMBIGUOUS", "PARKED", "HOST_MISSING", "HOST_UNKNOWN"].includes(m.outcome)}
    <div class="r-line">
      <span class="r-out {chip.cls}">{chip.label}</span>
      {#if openable}
        <button class="r-open" type="button" onclick={() => openContent(m.id_interne, m.kind)}>
          {m.display_name ?? m.id_interne}
        </button>
      {:else}
        {m.display_name ?? m.id_interne}
      {/if}
      {#if m.outcome === "DUPLICATE"}
        <span class="r-conflict">{t("importOverlay.duplicateNote")}</span>
      {:else if m.outcome === "LAYER_DUPLICATE"}
        <span class="r-conflict">{t("importOverlay.layerDuplicateNote")}</span>
      {:else if m.outcome === "EXTENSION" && m.twin}
        <span class="r-conflict">{t("importOverlay.twinKeptNote", { layer: m.twin.name, shared: m.twin.shared, total: m.twin.total })}</span>
      {:else if m.outcome === "EXTENSION" && m.source_name}
        <!-- Fragment rattaché (§4.3bis) : la décision a été prise sans rien
             demander, elle doit donc se lire ici — quoi, et sur quoi. -->
        <span class="r-conflict">{t("importOverlay.extensionFromNote", { source: m.source_name, added: m.added_count ?? 0, overwritten: m.overwritten_count ?? 0 })}</span>
      {:else if m.outcome === "EXTENSION"}
        <span class="r-conflict">{t("importOverlay.extensionNote", { added: m.added_count ?? 0, overwritten: m.overwritten_count ?? 0 })}</span>
      {:else if m.outcome === "LAYER_REPLACE" && m.source_name}
        <span class="r-conflict">{t("importOverlay.layerReplacedFromNote", { source: m.source_name, added: m.added_count ?? 0, overwritten: m.overwritten_count ?? 0 })}</span>
      {:else if m.outcome === "LAYER_REPLACE"}
        <span class="r-conflict">{t("importOverlay.layerReplacedNote", { added: m.added_count ?? 0, overwritten: m.overwritten_count ?? 0 })}</span>
      {:else if m.outcome === "UNMANAGED"}
        <span class="r-conflict">{t("importOverlay.unmanagedNote")}</span>
      {:else if m.outcome === "PARKED"}
        <span class="r-conflict">{t("importOverlay.parkedNote", { host: m.host_id ?? "" })}</span>
      {:else if m.outcome === "HOST_MISSING" || m.outcome === "HOST_UNKNOWN"}
        <span class="r-conflict">{t("importOverlay.hostMissingNote")}</span>
      {:else if m.outcome === "REHYDRATED"}
        <!-- Back from the showcase (ESPACE§7.3): not laid in the game on its
             own — the button does it, in one click. -->
        {#if m.missing_files}
          <span class="r-conflict">{t("importOverlay.rehydratedMissing", { count: m.missing_files })}</span>
        {/if}
        {#if activation[m.id_interne] === "ok"}
          <span class="r-conflict">{t("common.active")}</span>
        {:else}
          <button class="r-open" type="button" onclick={() => activateBack(m.id_interne)}>{t("common.activate")}</button>
          {#if activation[m.id_interne]}<span class="r-conflict">{activation[m.id_interne]}</span>{/if}
        {/if}
      {:else if m.fragment && (m.outcome === "IMPORT" || m.outcome === "UPDATE_REPLACE")}
        <!-- Filed as a mod of its own although it has no geometry: the only
             case where the entry may give nothing in game. A fragment laid as
             a layer (EXTENSION, LAYER_*) sits on a complete host and must not
             get this warning. -->
        <span class="r-conflict">{t("importOverlay.fragmentImportedNote")}</span>
      {/if}
    </div>
    {#if m.sound_off}
      <!-- The update took the car's sound mod off (§8.3): said here for every
           import, bulk included, where no question was asked. -->
      {@const off = m.sound_off}
      {@const done = importState.soundsPutBack[soundKey(m.id_interne, off)]}
      <div class="r-line shared">
        {#if done === "ok"}
          {t("importOverlay.soundPutBackDone", { sound: off.name })}
        {:else}
          {t("importOverlay.soundOffLine", { sound: off.name })}
          <button class="r-open" type="button" onclick={() => putSoundBack(m.id_interne, off)}>
            {t("importOverlay.soundPutBack", { sound: off.name })}
          </button>
          {#if done}<span class="r-conflict">{done}</span>{/if}
        {/if}
      </div>
    {/if}
  {/each}
  {#each subsByParent(a.subs ?? []) as g}
    <div class="r-line shared">
      {t("importOverlay.subsAttached", {
        parts: `${g.skins ? t("importOverlay.skinCount", { count: g.skins }) : ""}${g.skins && g.sounds ? " · " : ""}${g.sounds ? t("importOverlay.soundCount", { count: g.sounds }) : ""}`,
      })}
      {#if g.orphan}
        <!-- Pas de fiche à ouvrir : l'hôte n'est pas dans la bibliothèque. -->
        <span class="mono">{g.id}</span>
        <span class="r-conflict">{t("importOverlay.subHostMissingNote")}</span>
      {:else}
        <button class="r-open" type="button" onclick={() => openContent(g.id, g.kind)}>{g.id}</button>
      {/if}
    </div>
  {/each}
  {#each a.app_layers ?? [] as l}
    <!-- Une couche d'app n'est pas un ajout au jeu : ces fichiers vont DANS
         l'app, pas à côté d'elle. D'où sa propre ligne (§8.4). -->
    <div class="r-line shared">
      {t("importOverlay.appLayerAdded", { name: l.name, app: l.app_id, count: l.files })}
      {#if !l.host_known}
        <span class="r-conflict">{t("importOverlay.subHostMissingNote")}</span>
      {/if}
      {#if l.replaces_main_script}
        <span class="r-warn">{t("importOverlay.appLayerReplacesMain")}</span>
      {/if}
    </div>
  {/each}

  {#each a.apps ?? [] as app}
    <!-- An update keeps what the app wrote in its folder (§8.4): said here,
         since nothing was asked — or only about the files both sides changed. -->
    {#if app.settings_kept?.length}
      <div class="r-line shared">
        {t("importOverlay.appSettingsKept", { name: app.name, files: app.settings_kept.join(", ") })}
      </div>
    {/if}
    {#if app.settings_replaced?.length}
      <div class="r-line shared">
        {t(
          app.previous_recycled === false
            ? "importOverlay.appSettingsReplacedDeleted"
            : "importOverlay.appSettingsReplaced",
          { name: app.name, files: app.settings_replaced.join(", ") },
        )}
      </div>
    {/if}
    {#if app.settings_asked?.length}
      <div class="r-line shared">
        {t("importOverlay.appSettingsAsked", { name: app.name, files: app.settings_asked.join(", ") })}
      </div>
    {/if}
  {/each}

  <!-- What came back from the showcase (ESPACE§5.6) is counted apart from
       what is new: one app recovered is not also "one app imported". -->
  {@const newApps = (a.apps ?? []).filter((x) => !x.rehydrated).length}
  {@const newOthers = (a.others ?? []).filter((x) => !x.rehydrated && !x.updated && !x.already_here).length}
  {#if newApps}
    <div class="r-line shared">
      <button class="r-open" type="button" onclick={() => openSection("apps")}>
        {t("importOverlay.appsImported", { count: newApps })}
      </button>
    </div>
  {/if}
  {#if newOthers}
    <div class="r-line shared">
      <button class="r-open" type="button" onclick={() => openSection("others")}>
        {t("importOverlay.othersImported", { count: newOthers })}
      </button>
    </div>
  {/if}
  {@const addonsBack = [...(a.apps ?? []), ...(a.others ?? [])].filter((x) => x.rehydrated).length}
  {@const addonsUpdated =
    (a.subs ?? []).filter((s) => s.change === "updated").length + (a.others ?? []).filter((o) => o.updated).length}
  {@const addonsSame =
    (a.subs ?? []).filter((s) => s.change === "already_here").length + (a.others ?? []).filter((o) => o.already_here).length}
  {#if addonsUpdated}
    <div class="r-line shared">{t("importOverlay.addonsUpdated", { count: addonsUpdated })}</div>
  {/if}
  {#if addonsSame}
    <div class="r-line shared">{t("importOverlay.addonsSame", { count: addonsSame })}</div>
  {/if}
  {#if addonsBack}
    <!-- Back in their own rows: names and notes kept. -->
    <div class="r-line shared">{t("importOverlay.addonsRehydrated", { count: addonsBack })}</div>
  {/if}
  {@const resExtracted =
    a.mods.reduce((acc, m) => acc + (m.resources_extracted ?? 0), 0) +
    (a.subs ?? []).reduce((acc, s) => acc + (s.resources_extracted ?? 0), 0) +
    (a.apps ?? []).reduce((acc, s) => acc + (s.resources_extracted ?? 0), 0) +
    (a.others ?? []).reduce((acc, s) => acc + (s.resources_extracted ?? 0), 0)}
  {#if resExtracted > 0}
    <div class="r-line shared">{t("importOverlay.resourcesExtracted", { count: resExtracted })}</div>
  {/if}
  {@const extras = a.extras ?? 0}
  {#if extras > 0}
    <div class="r-line shared">{t("importOverlay.extrasAttached", { count: extras })}</div>
  {/if}
{/each}

<style>
  /* Dossiers proposés (§4.6ter) : un bandeau, pas une section. Bleu comme
     partout ailleurs pour l'information — ce n'est ni une alerte ni une
     erreur, c'est une question qui attend. */
  .pend-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    padding: 8px 10px;
    margin-bottom: 10px;
    background: var(--raised);
    border: 1px solid var(--blue-border);
    font: inherit;
    cursor: pointer;
    text-align: left;
  }
  .pend-bar:hover,
  .pend-bar:focus-visible {
    border-color: var(--blue);
  }
  .pend-bar-l {
    font-size: 11.5px;
    color: var(--txt2);
  }
  .pend-bar-a {
    font-size: 11px;
    color: var(--blue);
    white-space: nowrap;
  }

  /* Composants optionnels (§4.6bis). Jaune = alerte : ce n'est ni une erreur
     ni une action destructive, c'est la seule chose du rapport qui attend une
     réponse. Encadré plutôt que fondu dans les lignes, sans quoi la question
     se lirait comme un compte rendu de plus. */
  .opt {
    border: 1px solid var(--yellow);
    background: var(--raised);
    padding: 9px 11px;
    margin-bottom: 10px;
  }
  .opt-h {
    font-size: 10px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--yellow);
    margin-bottom: 4px;
  }
  .opt-note {
    font-size: 11px;
    color: var(--muted);
    margin-bottom: 8px;
  }
  .opt-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    padding: 3px 0;
  }
  .opt-nm {
    flex: 1;
    min-width: 0;
    font-size: 11px;
    color: var(--txt2);
    overflow-wrap: anywhere;
  }
  .opt-n {
    font-size: 10.5px;
    color: var(--yellow);
    white-space: nowrap;
  }
  .opt-done,
  .opt-skip {
    font-size: 10.5px;
    white-space: nowrap;
  }
  .opt-done {
    color: var(--green);
  }
  .opt-skip {
    color: var(--muted2);
  }
  .opt-err {
    margin-top: 6px;
    font-size: 11px;
    color: var(--rosso-bright);
  }
  .r-line {
    padding: 2px 0;
    color: var(--txt2);
  }
  .r-line.err {
    color: var(--rosso-bright);
  }
  .r-line.shared {
    color: var(--muted);
    font-size: 11px;
    padding-top: 4px;
  }
  .r-out {
    font-size: 9px;
    letter-spacing: 0.5px;
    padding: 1px 5px;
    border: 1px solid var(--line);
    margin-right: 6px;
  }
  .r-out.new {
    color: var(--green);
    border-color: var(--green-border);
  }
  .r-out.upd {
    color: var(--yellow);
    border-color: #4a4426;
  }
  .r-out.dup {
    color: var(--muted);
    border-color: var(--line);
  }
  .r-out.ext {
    color: var(--green);
    border-color: var(--green-border);
  }
  /* Rien n'a été écrit : le gris des mods non gérés, pas le vert de ce qui a
     été rangé quelque part. */
  .r-out.unm {
    color: var(--muted);
    border-color: var(--line);
  }
  .r-conflict {
    color: var(--yellow);
    margin-left: 6px;
    font-size: 11px;
  }
  /* Orange et non jaune : ce n'est pas « on n'a rien fait », c'est « on l'a
     fait, et tu dois le savoir » — une couche qui remplace le script principal
     d'une app change ce que l'app est (§8.4). */
  .r-warn {
    color: var(--orange);
    margin-left: 6px;
    font-size: 11px;
  }
  /* Nom cliquable : ouvre la fiche du contenu. Bouton et non `<span onclick>` —
     le rapport doit rester atteignable au clavier et à la manette. */
  .r-open {
    background: none;
    border: none;
    padding: 0;
    font: inherit;
    color: var(--txt);
    text-align: left;
    cursor: pointer;
    text-decoration: underline;
    text-decoration-color: var(--line);
    text-underline-offset: 2px;
  }
  .r-open:hover,
  .r-open:focus-visible {
    color: var(--rosso-bright);
    text-decoration-color: currentColor;
  }
  .r-line.shared .r-open {
    color: var(--muted);
    font-size: 11px;
  }
  .r-line.shared .r-open:hover,
  .r-line.shared .r-open:focus-visible {
    color: var(--rosso-bright);
  }
</style>
