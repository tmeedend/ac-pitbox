<script lang="ts">
  // En-tête de fiche, le même pour TOUS les types (REFONTE§6.1), sauf la voiture
  // et le circuit, dont le nom est dans la scène (REFONTE§7.2) et l'état dans
  // la barre d'onglets.
  //
  // Avant lui, cinq fiches, cinq anatomies : la fiche voiture avait une tuile,
  // un nom éditable, un sous-titre et un menu ⋮ ; celles d'app, de mod
  // « autre », de son et de pack affichaient un **nom de fichier en
  // monospace** suivi d'une rangée de boutons. Le titre d'une fiche y était
  // donc l'identifiant technique — `policeman__ext_config.ini` — c'est-à-dire
  // la seule chose qu'on ne cherche pas en ouvrant une fiche.
  //
  // Trois règles que ce composant impose par construction :
  //
  //  1. **La tuile montre la chose réelle** quand elle existe (badge de marque,
  //     tracé, vignette) et un pictogramme de TYPE sinon. Jamais deux lettres
  //     tirées du nom : « PO » pour `policeman` n'apprend rien et ressemble à
  //     un badge de marque qui n'existe pas.
  //  2. **Le nom est repris à la main sur tous les types**, pas seulement les
  //     voitures (§5bis.3 étendu) — ce sont justement les autres qui en ont le
  //     plus besoin.
  //  3. **Un seul vocabulaire d'état** (§12), rendu ici et nulle part ailleurs.
  //
  // Les actions passent dans le ⋮, comme la fiche voiture l'a fait avant les
  // autres (§6.3) : une rangée de boutons dans un en-tête coûte toute la
  // largeur du titre pour des gestes qu'on fait une fois par mod.
  import type { Snippet } from "svelte";
  import InlineEdit from "$lib/components/ui/InlineEdit.svelte";
  import FicheActions, { type FicheAction, type FicheDeployment } from "./FicheActions.svelte";
  import { t } from "$lib/i18n/index.svelte";

  export interface FicheRename {
    /** Nom tel que l'annonce le fichier, pour proposer d'y revenir. */
    original: string | null;
    overridden: boolean;
    onsave: (value: string | null) => void;
  }

  interface Props {
    onback: () => void;
    /** Infobulle du ← : « Retour aux apps », « Retour à la bibliothèque ». */
    backLabel: string;
    /** Pictogramme du type, montré quand il n'y a pas d'image. */
    glyph: string;
    /** La chose réelle : badge de marque, tracé, vignette. */
    image?: string | null;
    imageAlt?: string;
    /** Nom d'affichage. Jamais l'identifiant technique (§6.1). */
    name: string;
    /** Sous-titre lisible : marque · année · par auteur. */
    subtitle?: string;
    rename?: FicheRename;
    deployment?: FicheDeployment;
    favorite?: { on: boolean; ontoggle: () => void };
    actions?: FicheAction[];
    /** Le **seul** contrôle qu'une fiche peut garder visible dans son en-tête,
     * quand il est la raison d'être de l'écran : la clé de contact d'un mod de
     * son. Tout le reste passe par le ⋮ — deux exceptions, et l'en-tête
     * redevient la rangée de boutons qu'on vient d'en retirer. */
    control?: Snippet;
  }

  let {
    onback,
    backLabel,
    glyph,
    image,
    imageAlt,
    name,
    subtitle,
    rename,
    deployment,
    favorite,
    actions,
    control,
  }: Props = $props();

</script>

<header class="head">
  <button class="back" type="button" onclick={onback} title={backLabel} aria-label={backLabel}>←</button>
  {#if image}
    <img class="tile tile-img" src={image} alt={imageAlt ?? ""} />
  {:else}
    <span class="tile" aria-hidden="true">{glyph}</span>
  {/if}
  <div class="title">
    <div class="t-name">
      <span class="t-name-txt">{name}</span>
      {#if rename}
        <!-- Le repère montré pendant l'édition est le nom du FICHIER : `name`
             porte déjà la surcharge quand il y en a une, il ne dirait donc pas
             à quoi on reviendrait. -->
        <InlineEdit
          value={name}
          original={rename.overridden ? rename.original : null}
          overridden={rename.overridden}
          label={t("detail.renameLabel")}
          onsave={rename.onsave}
        />
      {/if}
    </div>
    {#if subtitle}<div class="t-meta mono">{subtitle}</div>{/if}
  </div>
  <div class="actions">
    {#if control}{@render control()}{/if}
    <FicheActions {deployment} {favorite} {actions} />
  </div>
</header>

<style>
  .head {
    display: flex;
    align-items: center;
    gap: 12px;
    padding-bottom: 12px;
    border-bottom: 1px solid var(--line);
    margin-bottom: 14px;
  }
  .back {
    background: transparent;
    color: var(--muted);
    font-size: 18px;
    line-height: 1;
    padding: 2px 8px;
  }
  .back:hover {
    color: var(--txt);
  }
  .tile {
    width: 30px;
    height: 30px;
    background: var(--rosso);
    display: flex;
    align-items: center;
    justify-content: center;
    color: #fff;
    font-size: 15px;
    line-height: 1;
    flex: none;
  }
  .tile-img {
    background: var(--panel2);
    border: 1px solid var(--line);
    object-fit: contain;
    padding: 3px;
  }
  .title {
    min-width: 0;
    /* Prend la place disponible : en édition, le champ de saisie a besoin
       d'une largeur utile plutôt que de la seule largeur du nom. */
    flex: 1;
  }
  .t-name {
    font-size: 14px;
    font-weight: 600;
    /* 1.2 et pas 1.1 : à 1.1 la boîte de ligne est plus courte que la fonte,
       et les jambages descendants se font rogner en bas (le « g » de
       « Mugello » — retour utilisateur direct). */
    line-height: 1.2;
    /* Le crayon se pose au bout du nom, sur la même ligne de base. En édition,
       `InlineEdit` remplace le crayon par son champ : la colonne du titre
       s'élargit alors au lieu de pousser le nom hors cadre. */
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .t-name-txt {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .t-meta {
    color: var(--muted);
    font-size: 10px;
    margin-top: 2px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .actions {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 10px;
  }
</style>
