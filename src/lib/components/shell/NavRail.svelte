<script lang="ts">
  // Navigation rail (SPEC §7.2): the first of the three territories. The rail
  // carries what does not belong to the session; the session column IS the
  // session, and its parts are destinations in their own right (track card,
  // car card, driver line, session block) — which is why the rail only has the
  // zone's two doors, `Cars & tracks` and `Session`, and no entry for the parts.
  // The title bar carries the shape of the window. The split must stay
  // watertight: any new entry belongs to one of the three.
  //
  // Apps and Extras are entries of their own, not tabs of an "Add-ons" screen:
  // they ALREADY have their own facets or tabs, and grouping them would stack
  // two identical rows of horizontal tabs with nothing to say which one drives
  // the other. Sorting and Files, on the contrary, gather tools that have no
  // sub-section — the only reason those groupings are legitimate.
  import {
    requestSection,
    openLibrary,
    railSection,
    LIBRARY_SCREENS,
    SESSION_SCREENS,
    SORTING_TABS,
    FILES_TABS,
  } from "$lib/shell/nav.svelte";
  import { openContentManager } from "$lib/launch/launch";
  import { bigPictureState, exitBigPicture } from "$lib/shell/bigpicture.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { storyUnlocked } from "$lib/story/access";
  import { FEATURE_CHAMPIONSHIPS } from "$lib/features";

  type Entry = {
    /** Section ouverte par un clic. */
    target: string;
    labelKey: string;
    /** Sections that make the entry active — the library covers two, the
     * session five, Sorting and Files one per tab. */
    sections?: readonly string[];
    /** Opens the entry when it is not simply `target`. */
    open?: () => void;
    /** Filet de séparation AVANT cette entrée. */
    sep?: boolean;
    /** Pousse l'entrée (et ses suivantes) en pied de rail. */
    foot?: boolean;
    /** The entry opens no screen but **leaves** — the application (Content
     * Manager) or Big Picture mode. It is therefore never active and carries
     * no `aria-current`. */
    exit?: () => void;
    /** Shown only while this holds: a way out toward something that is not
     * there has no business taking a line. */
    when?: () => boolean;
  };

  let {
    alerts = {},
    inGame = null,
    cmAvailable = false,
  }: {
    /** Rubriques qui réclament l'attention, par section. Pas de compteur : le
     * nombre exact ne change pas la décision d'aller voir. */
    alerts?: Record<string, boolean>;
    /** The section whose start is in the game (CHAMP§14.4): a beating mark. */
    inGame?: string | null;
    /** Content Manager détecté au chemin configuré (`validate_config`). */
    cmAvailable?: boolean;
  } = $props();

  const ENTRIES: Entry[] = [
    // **Two doors for the session zone** (SPEC §7.2): the library, where mods
    // are managed, and the session, where one is prepared. They were one entry,
    // and each name it was given hid the other trade: labelled `Session`, users
    // did not find their mods; labelled `Cars & tracks`, they did not find the
    // session. The first returns to the last library consulted, the second
    // always opens the gallery of session types. Tracks, Cars and Driver get no
    // entry of their own: the column's cards open them and say more.
    { target: "library", labelKey: "nav.library", sections: LIBRARY_SCREENS, open: () => void openLibrary() },
    { target: "session", labelKey: "nav.session", sections: SESSION_SCREENS },
    // Championships, right under them (CHAMP§14.1): a season is run one round at
    // a time, each one a session. Hidden in a built installer while it waits
    // for its release (`features.ts`).
    { target: "championships", labelKey: "nav.championships", when: () => FEATURE_CHAMPIONSHIPS },
    // Online sits with the session, above the rule: it is the other way to
    // drive, not an installation screen (SPEC-play-online.md). It keeps the
    // session column hidden — its own panel picks the car and joins.
    { target: "online", labelKey: "nav.online" },
    // Story, the third way to drive: stories told between races. A long
    // work in progress, hidden in a built installer until it is turned on
    // from the command line (CLAUDE.md, « Chantiers longs derrière un
    // drapeau »).
    { target: "story", labelKey: "nav.story", when: storyUnlocked },
    // Les deux écrans d'add-ons ont disparu : ils classaient par mécanique de
    // pose, et leur contenu est dans l'inventaire (REFONTE§3.1).
    { target: "apps", labelKey: "nav.apps", sep: true },
    { target: "others", labelKey: "nav.others" },
    // The former Workshop, split in two (DOSSIER§3.1): how the library is
    // sorted, and what is on the disk. Each opens on its first tab.
    { target: SORTING_TABS[0], labelKey: "nav.sorting", sections: SORTING_TABS },
    { target: FILES_TABS[0], labelKey: "nav.files", sections: FILES_TABS },
    // Second filet : détache le pied.
    { target: "settings", labelKey: "nav.settings", sep: true, foot: true },
    // **Ouvrir Content Manager vit ici**, entre les deux entrées du pied. Ce
    // n'est toujours pas une destination — CM ne reçoit ni la voiture ni le
    // circuit, il s'ouvre sur son propre état — mais le pied du rail ne porte
    // déjà plus des lieux qu'on parcourt : il porte ce qu'on ouvre à part, et
    // l'autre outil de la chaîne y a sa place mieux que dans une colonne dont
    // la hauteur est comptée. Décidé avec l'utilisateur.
    // Libellé court : le rail fait 74 px, « Ouvrir Content Manager » y tenait
    // sur trois lignes quand toutes les autres entrées en font deux. L'icône —
    // la flèche qui sort du cadre — porte le « ouvrir », le nom suffit.
    // Content Manager absent, l'entrée n'est pas rendue du tout — ni grisée,
    // ni suivie d'un message d'erreur au clic.
    {
      target: "cm",
      labelKey: "nav.openCmShort",
      exit: () => void openContentManager().catch((err) => console.error(err)),
      when: () => cmAvailable,
    },
    { target: "about", labelKey: "nav.about" },
    // **The way out of Big Picture** (full screen, no OS chrome, no title
    // bar). It lived at the foot of the session column, which is now hidden
    // outside the session zone: on Apps or Settings, Esc would have been the
    // only way out left. The rail is on every screen, and its foot already
    // holds what is not a place.
    {
      target: "bigpicture",
      labelKey: "nav.exitBigPicture",
      exit: () => void exitBigPicture(),
      when: () => bigPictureState.active,
    },
  ];

  const shown = $derived(ENTRIES.filter((e) => !e.when || e.when()));

  function isActive(e: Entry): boolean {
    if (e.exit) return false;
    return (e.sections ?? [e.target]).includes(railSection());
  }

  function activate(e: Entry) {
    if (e.exit) e.exit();
    else if (e.open) e.open();
    else void requestSection(e.target);
  }
  function hasAlert(e: Entry): boolean {
    return (e.sections ?? [e.target]).some((s) => alerts[s]);
  }

  /** Flèches haut/bas pour circuler dans le rail : c'est ce qu'un utilisateur
   * au clavier attend d'une barre de navigation verticale, et sans ça il faut
   * neuf tabulations pour atteindre « À propos ». `Entrée` reste le clic
   * natif du bouton, rien à faire pour lui. Boucle aux deux extrémités —
   * remonter depuis la première entrée est plus court que huit descentes. */
  function onKeydown(ev: KeyboardEvent) {
    if (ev.key !== "ArrowDown" && ev.key !== "ArrowUp") return;
    const rail = ev.currentTarget as HTMLElement;
    const items = Array.from(rail.querySelectorAll<HTMLButtonElement>("button.entry"));
    const here = items.indexOf(document.activeElement as HTMLButtonElement);
    if (here < 0) return;
    ev.preventDefault();
    const next = (here + (ev.key === "ArrowDown" ? 1 : -1) + items.length) % items.length;
    items[next].focus();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<nav class="rail" data-entries={shown.length} data-gp-region="rail" aria-label={t("nav.railLabel")} onkeydown={onKeydown}>
  {#each shown as e (e.target)}
    {#if e.foot}<div class="spacer"></div>{/if}
    {#if e.sep}<div class="sep"></div>{/if}
    {@const active = isActive(e)}
    {@const alert = hasAlert(e)}
    <button
      class="entry"
      class:on={active}
      type="button"
      aria-current={active ? "page" : undefined}
      aria-label={alert ? `${t(e.labelKey)}, ${t("nav.alertLabel")}` : undefined}
      onclick={() => activate(e)}
    >
      <span class="ic">
        <svg viewBox="0 0 20 20" aria-hidden="true">
          {#if e.target === "library"}
            <!-- A car: what the library is mostly made of. -->
            <path d="M4.2 14.4H2.4v-3.6l2.4-1 2.3-3.4h5.4l2.9 3.4 2.2.8v3.8h-1.8M7.8 14.4h4.4" />
            <circle cx="6" cy="14.4" r="1.8" />
            <circle cx="14" cy="14.4" r="1.8" />
          {:else if e.target === "session"}
            <!-- Le drapeau à damier : ce qu'on prépare ici part en piste. -->
            <path d="M4.5 17.5V2.8" />
            <path d="M4.5 3.3h11.5v8.4H4.5" />
            <path d="M8.3 3.3v8.4M12.2 3.3v8.4M4.5 7.5h11.5" />
          {:else if e.target === "championships"}
            <!-- A cup: a season is run for its standings. -->
            <path d="M6 3.2h8v4.2a4 4 0 0 1-8 0z" />
            <path d="M6 4.6H3.6v1.2A2.6 2.6 0 0 0 6.2 8.4M14 4.6h2.4v1.2a2.6 2.6 0 0 1-2.6 2.6" />
            <path d="M10 11.4v3.2M6.8 16.8h6.4M7.8 14.6h4.4v2.2H7.8z" />
          {:else if e.target === "online"}
            <!-- A globe: the servers of everyone else. -->
            <circle cx="10" cy="10" r="7.4" />
            <path d="M2.6 10h14.8" />
            <path d="M10 2.6c2.1 2.2 3 4.7 3 7.4s-.9 5.2-3 7.4c-2.1-2.2-3-4.7-3-7.4s.9-5.2 3-7.4z" />
          {:else if e.target === "story"}
            <!-- An open book: a story, whatever frame tells it. -->
            <path d="M10 5.2C8.4 4 6 3.5 2.8 3.6v11.6c3.2-.1 5.6.4 7.2 1.6 1.6-1.2 4-1.7 7.2-1.6V3.6C14 3.5 11.6 4 10 5.2z" />
            <path d="M10 5.2v11.6" />
          {:else if e.target === "apps"}
            <path d="M3.2 3.2h5.4v5.4H3.2zM11.4 3.2h5.4v5.4h-5.4zM3.2 11.4h5.4v5.4H3.2z" />
            <path d="M14.1 11.4v5.4M11.4 14.1h5.4" />
          {:else if e.target === "others"}
            <path d="M2.6 6.4 10 3.1l7.4 3.3-7.4 3.3z" />
            <path d="M2.6 6.4v7.2l7.4 3.3 7.4-3.3V6.4" />
            <path d="M10 9.7v7.2" />
          {:else if e.target === SORTING_TABS[0]}
            <!-- A label: what sorts the library is what it is tagged with. -->
            <path d="M3 4.2v5.1l7.9 7.9a1.2 1.2 0 0 0 1.7 0l4.6-4.6a1.2 1.2 0 0 0 0-1.7L9.3 3H4.2A1.2 1.2 0 0 0 3 4.2z" />
            <path d="M6.9 6.9v.1" />
          {:else if e.target === FILES_TABS[0]}
            <!-- A folder: what is on the disk. -->
            <path d="M2.8 5.2a1 1 0 0 1 1-1h4l1.8 2h6.6a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H3.8a1 1 0 0 1-1-1z" />
          {:else if e.target === "cm"}
            <!-- La flèche qui sort du cadre : on quitte l'application. -->
            <path d="M10.6 3.5h5.9v5.9" />
            <path d="M16.5 3.5 9.4 10.6" />
            <path d="M13.8 12.2v3.5a.8.8 0 0 1-.8.8H4.3a.8.8 0 0 1-.8-.8V7a.8.8 0 0 1 .8-.8h3.5" />
          {:else if e.target === "bigpicture"}
            <!-- Quatre coins qui rentrent : on quitte le plein écran. -->
            <path d="M7.5 3v4.5H3M12.5 3v4.5H17M7.5 17v-4.5H3M12.5 17v-4.5H17" />
          {:else if e.target === "settings"}
            <circle cx="10" cy="10" r="2.6" />
            <path d="M10 1.9v2.2M10 15.9v2.2M18.1 10h-2.2M4.1 10H1.9M15.7 4.3l-1.5 1.5M5.8 14.2l-1.5 1.5M15.7 15.7l-1.5-1.5M5.8 5.8 4.3 4.3" />
          {:else}
            <circle cx="10" cy="10" r="7.4" />
            <path d="M10 9v4.6" />
            <path d="M10 6.3v.1" />
          {/if}
        </svg>
        {#if inGame && (e.sections ?? [e.target]).includes(inGame)}
          <span class="dot live" title={t("championship.live.rail")}></span>
        {:else if alert}<span class="dot"></span>{/if}
      </span>
      <span class="name">{t(e.labelKey)}</span>
    </button>
  {/each}
</nav>

<style>
  .rail {
    display: flex;
    flex-direction: column;
    /* Une SURFACE, pas une découpe (voir `--rail` dans `global.css`). Le rail
       partageait la valeur du fond de contenu et de la barre de titre : rien
       ne le posait sur l'écran. Il monte donc d'un ton — et perd son filet
       droit du même coup, parce que relief et trait font le même travail et
       que les cumuler surcharge un bord qu'on longe en permanence. */
    background: var(--rail);
    overflow-y: auto;
    padding: 8px 0;
    container: rail / size;
  }
  /* **Tightened when the entries on display do not fit** (SPEC §7.2): `--tight`
     takes back the second line kept under every label, and part of the margins.
     Nothing moves or hides; scrolling remains the last resort.
     A container query, not a media one: the window ignores the interface zoom.
     It cannot read a variable, hence one threshold per number of entries, from 9
     (no Content Manager, nothing behind a flag) to 13: 64.75 px each, plus the
     42 px of the two rules and the spacer. An entry added here adds a line. */
  @container rail (height < 624.75px) {
    [data-entries="9"] > * {
      --tight: 1;
    }
  }
  @container rail (height < 689.5px) {
    [data-entries="10"] > * {
      --tight: 1;
    }
  }
  @container rail (height < 754.25px) {
    [data-entries="11"] > * {
      --tight: 1;
    }
  }
  @container rail (height < 819px) {
    [data-entries="12"] > * {
      --tight: 1;
    }
  }
  @container rail (height < 883.75px) {
    [data-entries="13"] > * {
      --tight: 1;
    }
  }
  .spacer {
    flex: 1;
    /* Jamais moins que la respiration d'un filet : à fenêtre basse, le pied
       se colle au reste plutôt que de disparaître sous le bord. */
    min-height: 12px;
  }
  .sep {
    height: 1px;
    background: var(--line);
    margin: calc(7px - 4px * var(--tight, 0)) 14px;
  }
  .entry {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    padding: calc(8px - 4px * var(--tight, 0)) 4px;
    background: none;
    color: var(--muted);
    text-align: center;
  }
  .ic {
    position: relative;
    display: block;
    width: 20px;
    height: 20px;
    /* Le repos n'est pas éteint, il est en retrait : l'icône reste lisible,
       c'est l'écart avec l'entrée active qui porte l'information. */
    opacity: 0.72;
  }
  .ic svg {
    width: 20px;
    height: 20px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  /* **`.name` et non `.lbl` : `.lbl` est une classe GLOBALE** (une rubrique de
     formulaire, `global.css`), que le rail attrapait sans le vouloir. Elle lui
     imposait trois choses non désirées — capitales, `--muted` en dur, qui
     annulait l'éclaircissement de l'entrée active, et 8 px de marge basse. */
  .name {
    /* Le rail n'est PAS iconographique seul : « Add-ons voiture » contre
       « Compléments » n'est pas une distinction qu'une icône peut porter, et
       un rail muet se paie en infobulles pour un gain de largeur sans valeur
       ici. D'où deux lignes autorisées.
       Casse normale : c'est de la NAVIGATION, elle se lit d'un coup d'œil, et
       les capitales espacées se paient en vitesse de lecture. Elles gardent
       tout leur sens sur les titres de section, plus courts et plus rares. Un
       demi-point de plus qu'avant compense la bas-de-casse, dont la hauteur
       d'x est plus petite que celle des capitales qu'elle remplace. */
    font-size: 9.5px;
    line-height: 1.25;
    /* **Deux lignes réservées pour TOUTES les entrées**, pas seulement pour
       celles qui en ont besoin : sinon « Add-ons voiture » (deux lignes) et
       « Apps » (une) donnent deux hauteurs de bloc, et l'espacement des
       icônes sautille sur toute la colonne. Dans un rail, c'est l'alignement
       des icônes ENTRE ELLES qu'on lit — l'inverse d'une carte, où c'est le
       haut du bloc qui compte.
       Given up when the rail is too short for its entries (`--tight`). */
    min-height: calc(2.5em - 1.25em * var(--tight, 0));
    /* Une locale peut poser un mot plus large que les 66 px utiles du rail
       (« Einstellungen ») : il se coupe plutôt qu'il ne déborde. */
    overflow-wrap: break-word;
  }
  .entry:hover {
    color: var(--txt2);
  }
  .entry:hover .ic {
    opacity: 0.9;
  }
  /* Seule apparition du rouge dans le rail — niveau 2 du barème (SPEC
     §7.2ter) : un filet gauche, pas un fond ni un libellé coloré. */
  .entry.on {
    color: var(--txt);
  }
  .entry.on .ic {
    opacity: 1;
  }
  .entry.on::before {
    content: "";
    position: absolute;
    left: 0;
    top: 5px;
    bottom: 5px;
    width: 2px;
    background: var(--rosso);
  }
  /* Pastille d'alerte : une rubrique réclame l'attention. Pas d'agrégat sur
     une entrée parente et pas de compteur — il faut voir LAQUELLE aller
     regarder, et le nombre exact ne change pas cette décision. */
  .dot {
    position: absolute;
    top: -2px;
    right: -3px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--orange);
    /* La bordure est la couleur du rail, pas une couleur en plus : elle
       détache la pastille du trait de l'icône qu'elle chevauche. */
    border: 1.5px solid var(--rail);
  }
  /* In the game: the round's own mark, the rosso point that beats. */
  .dot.live {
    background: var(--rosso);
    animation: beat 1.4s ease-in-out infinite;
  }
  @keyframes beat {
    50% {
      opacity: 0.35;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .dot.live {
      animation: none;
    }
  }
</style>
