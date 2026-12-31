<script lang="ts">
  // "Track condition" block of the right rail (SETUP§2.1/SETUP§2.2/§4).
  //
  // **Why it lives next to the weather, and must stay there.** The first entry
  // of the list is `Auto (set by weather)` — it is not a track state but the
  // `WeatherDefined` flag, which hands the decision to the weather. An entry
  // that names its neighbour only reads right while that neighbour is in sight:
  // this block and the weather are adjacent by necessity, not by layout
  // convenience. Nothing goes between them.
  //
  // **A select, not a seven-row list.** Seven named rows down the rail cost the
  // height of the weather block for a setting one picks once; and the four real
  // numbers — the ones that actually decide how the track evolves — had nowhere
  // to be read except a hover tooltip, which is to say nowhere.
  //
  // **Two groups, and the built-ins are never hidden** (§4.1). The user's own
  // Content Manager presets come after them, never in their place: the seven
  // come from the game's own table, they are the names everyone uses, and
  // someone who built themselves a damp green track still wants to be able to
  // pick `Optimum`. The second group is simply absent when there is none —
  // no message, no empty state, that is the nominal case.
  //
  // Read-only, deliberately: whoever wants to compose a state does it in
  // Content Manager and finds it here, which is exactly what this block makes
  // possible.
  import {
    GRIP_WEATHER,
    findTrackState,
    nearestGrip,
    trackStateRefOf,
    type RaceSetup,
    type TrackStateOption,
  } from "$lib/launch/launch";
  import { t } from "$lib/i18n/index.svelte";

  let {
    setup,
    states,
    bare = false,
  }: {
    setup: RaceSetup;
    states: TrackStateOption[];
    /** Rendu comme une rubrique et non comme une carte : depuis le lot 5, ce
     * bloc vit **dans** `CONDITIONS`, dont il partage l'en-tête. Le fichier
     * reste séparé — c'est une pièce à part entière, avec ses règles de
     * résolution — mais il n'a plus de cadre à lui. */
    bare?: boolean;
  } = $props();

  const builtins = $derived(states.filter((s) => s.origin === "builtin"));
  const userStates = $derived(states.filter((s) => s.origin === "cm"));

  /** The option the session references, or `undefined` when it is gone — a
   * preset deleted or renamed in Content Manager (L4§4.7). */
  const matched = $derived(findTrackState(states, setup.track_state));

  /**
   * What the session actually holds.
   *
   * **The preset wins over the memorised values** when the reference is found
   * and the two differ: modifying a preset in Content Manager is an intentional
   * gesture, and one expects sessions to follow. When it is *not* found, the
   * memorised values are applied as they are — the session stays exactly as
   * playable as it was set.
   *
   * A configuration older than this model carries only a grip percentage: the
   * nearest built-in is taken, which is what the previous select did.
   */
  const current = $derived.by(() => {
    if (matched) return matched;
    if (setup.track_state) return null;
    // `Auto` ne se retrouve plus par son grip : ses quatre valeurs sont celles
    // de Green depuis qu'elles partent telles quelles au jeu (L5§4.1), donc
    // `start` ne le distingue plus de Green. C'est la sentinelle du réglage
    // hérité qui tranche, et elle seule.
    if (setup.grip === GRIP_WEATHER) return builtins.find((s) => s.weather_defined) ?? builtins[0];
    const grip = nearestGrip(setup.grip);
    return builtins.find((s) => !s.weather_defined && s.start === grip) ?? builtins[0];
  });

  /** The four values on screen: the matched preset's, or the memorised ones. */
  const shown = $derived(current ?? setup.track_state);
  /** The game's own states are described in English in its files: said in the
   * app's language. A Content Manager preset keeps its author's words. */
  const description = $derived(
    shown?.origin === "builtin"
      ? t(`launch.trackStateAbout.${shown.name}`)
      : ((current?.description || setup.track_state?.description) ?? ""),
  );

  /** Origin and name, since two states may share a name (§4.6). A missing
   * reference keeps its own entry in the select so it stays selectable and
   * readable rather than silently jumping to another state. */
  const keyOf = (o: TrackStateOption) => `${o.origin}\0${o.name}`;
  const selected = $derived(
    matched ? keyOf(matched) : setup.track_state ? `${setup.track_state.origin}\0${setup.track_state.name}` : current ? keyOf(current) : "",
  );

  function pick(key: string) {
    const found = states.find((s) => keyOf(s) === key);
    if (!found) return;
    setup.track_state = trackStateRefOf(found);
    // `grip` suit, pour que ce qui ne connaît que lui reste d'accord — et
    // « Auto » y garde sa sentinelle, qui est justement ce que ce réglage
    // hérité sait dire de lui.
    setup.grip = found.weather_defined ? GRIP_WEATHER : found.start;
  }
</script>

<svelte:element this={bare ? "div" : "section"} class={bare ? "bare" : "blk"}>
  {#if !bare}
    <header class="blk-h"><span class="blk-t">{t("launch.trackConditionLabel")}</span></header>
  {/if}
  <div class={bare ? "bare-b" : "blk-b"}>
    <select class="input" value={selected} onchange={(e) => pick(e.currentTarget.value)}>
      {#if setup.track_state && !matched}
        <!-- La référence a disparu : elle garde son entrée, suffixée, plutôt
             que de sauter en silence sur un autre état. La session reste
             jouable — ce sont ses quatre valeurs qui partent. -->
        <option value={`${setup.track_state.origin}\0${setup.track_state.name}`}>
          {setup.track_state.name} {t("launch.trackStateMissing")}
        </option>
      {/if}
      <optgroup label={t("launch.trackStateBuiltIn")}>
        {#each builtins as s (keyOf(s))}<option value={keyOf(s)}>{s.weather_defined ? t("championship.cond.trackStateDefault") : s.name}</option>{/each}
      </optgroup>
      {#if userStates.length}
        <optgroup label={t("launch.trackStateFromCm")}>
          {#each userStates as s (keyOf(s))}<option value={keyOf(s)}>{s.name}</option>{/each}
        </optgroup>
      {/if}
    </select>

    {#if shown}
      <!-- The four values of `cfg/templates/tracks.ini`, in Content Manager's
           own vocabulary: someone who set a track state there must recognise
           what they are reading here. -->
      <p class="vals mono">
        {t("launch.initialGrip")}&nbsp;{shown.start}%&nbsp; · &nbsp;{t("launch.gripTransfer")}&nbsp;{shown.transfer}%&nbsp;
        · &nbsp;{t("launch.randomization")}&nbsp;{shown.randomness}%&nbsp; · &nbsp;{t("launch.lapGain")}&nbsp;{shown.lap_gain}
        {t("launch.lapsUnit")}
      </p>
      {#if description && !shown.weather_defined}
        <!-- Sans-serif : c'est de la prose, et pour un preset utilisateur ce
             sont ses propres mots — exactement ce qui manquait pour départager
             deux états proches. Absente, rien : pas de texte de remplacement.

             **Jamais sur l'entrée « Auto »** : la description que le jeu lui
             donne (« Track state specified by weather, or Green, in case
             weather doesn't specify track state ») dit mot pour mot ce que la
             mention de repli dit juste en dessous. Deux phrases pour le même
             repli, dont une en blanc, se lisaient comme deux règles. -->
        <p class="desc">{description}</p>
      {/if}
      {#if shown.weather_defined}
        <!-- Not a warning: nothing is wrong and nothing is to be done. It says
             what the four numbers above mean for this entry — they are Green's,
             and Green is where the game lands when the weather says nothing. -->
        <p class="fallback">{t("launch.gripWeatherFallback")}</p>
      {/if}
    {/if}
  </div>
</svelte:element>

<style>
  .blk-b select,
  .bare-b select {
    width: 100%;
  }
  /* Mono and the readable grey: these are data, and they are meant to be read,
     not glanced past. Wrapping is expected in a rail this narrow — the
     separators carry the grouping so a wrapped line stays legible. */
  .vals {
    margin-top: 8px;
    font-size: 9px;
    line-height: 1.6;
    color: var(--muted);
  }
  /* De la prose, donc sans-serif et dans le gris lisible — pas le gris éteint,
     qui dit « vide ou inactif ». */
  .desc {
    margin-top: 6px;
    font-size: 11px;
    line-height: 1.5;
    color: var(--muted);
  }
  .fallback {
    margin-top: 6px;
    font-size: 10.5px;
    line-height: 1.45;
    color: var(--muted);
  }
</style>
