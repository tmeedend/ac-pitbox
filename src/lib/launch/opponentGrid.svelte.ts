// The opponents grid of the session screen: the pool it draws from, the
// liveries it has looked up, and every gesture that changes its rows.
//
// It lives here rather than in `Launch.svelte` because it is the part of that
// screen that moves most, and the part whose bugs were subtle (two identical
// drivers on one grid, a draw landing after the user had imposed opponents).
// The screen keeps what is the screen's: the dialogs, the messages, and `setup` itself — whose `opponents` this class reads and writes
// through the host, since a loaded session replaces the whole object.
import { untrack } from "svelte";
import { withCountryLabels } from "$lib/flags.svelte";
import { classAliases, withClassLabels } from "$lib/library/carClasses.svelte";
import { hasOwnDriver } from "$lib/driver/driverOverride.svelte";
import {
  buildCardIndex,
  buildPredicate,
  filterDefs,
  parseFilters,
  serializeFilters,
  type FilterMap,
} from "$lib/library/filters";
import { matchesQuery } from "$lib/library/cardSearch";
import type { ModCard } from "$lib/library/library";
import { getPreferredSkin } from "$lib/preferred";
import type { OpponentsAction } from "$lib/shell/nav.svelte";
import { centerSpreadOf } from "$lib/launch/aiBand";
import { listModSkins, type RaceSetup, type SkinItem } from "$lib/launch/launch";
import {
  AI_LEVEL_MAX,
  AI_LEVEL_MIN,
  clampAggression,
  clampAiLevel,
  newOpponent,
  type Opponent,
} from "$lib/launch/opponent";
import { defaultGridFilters } from "$lib/launch/opponentPool";
import {
  gridModeOf,
  outsidePool,
  withoutOutside,
  modeAfter,
  onPoolChange,
  type GridMode,
  type GridSnapshot,
} from "$lib/launch/gridMode";
import { showRedrawToast, type RedrawReason } from "$lib/launch/gridRedrawToast.svelte";
import { DEFAULT_OPPONENT_COUNT } from "$lib/launch/typePresets";
import type { SavedGrid } from "$lib/launch/savedGrids";
import {
  hasDuplicateDrivers,
  markTaken,
  migrateTabPool,
  newTaken,
  pickCars,
  pickSkin,
  restoreOpponent,
  type SavedPool,
  type TakenIdentities,
} from "$lib/launch/gridRules";

/** What the grid needs from the screen that owns it. Getters, not values:
 * `setup` is replaced wholesale when a saved session is loaded. */
export interface GridHost {
  readonly setup: RaceSetup;
  /** The whole car library, the car being driven included. */
  readonly carPool: ModCard[];
}

export class OpponentGrid {
  // Assigned by the constructor, after the field initialisers: the derived
  // fields below that read it go through `$derived.by`, whose function runs
  // only when the value is first read.
  #host: GridHost;
  // Jeton de génération du plateau (§6.3ter) : `fill` est asynchrone
  // (résolution des skins par IPC) et peut encore être « en vol » quand
  // `impose` prend la main — sans garde, son résultat arrive après coup et
  // écrase les adversaires qu'on vient d'imposer. Tout tirage capture le jeton
  // courant et n'applique son résultat que s'il n'a pas été invalidé
  // entre-temps par un appel plus récent.
  #gen = 0;

  /** How many opponents the grid is meant to have. */
  count = $state(DEFAULT_OPPONENT_COUNT);

  // --- The pool (CIBLE§3.3) ---------------------------------------------------
  //
  // **The filter defines the pool; what the pool does to the grid depends on
  // who owns the grid** (SESSION§3.1). In AUTO the grid is the pool's own
  // draw, so any change of the pool redraws it (once typing has settled, and
  // with an `Undo`). The first edit of a row makes it MANUAL: the grid is then
  // the user's, a change of the pool leaves it alone, and the rows that no
  // longer match are marked instead (`outside`) — redrawing someone's carefully
  // built grid under them is the one thing the pool must never do.
  //
  // The tabs this replaced (`Same car` / `By category` / `Free`) were a poorer
  // copy of the filter bar: they could not combine `#gt3` AND 2010-2016 AND
  // "except Kunos", which chips make trivial.
  //
  // The whole car library comes in — including the car being driven. No hidden
  // "except mine" rule: a rule the chips do not show is exactly the kind of
  // reconciliation this refactor exists to delete, and the `Same car` chip
  // needs the car to be in there anyway.
  readonly defs = withClassLabels(withCountryLabels(filterDefs("Car")));
  filters = $state<FilterMap>(defaultGridFilters());
  // Aucun filtre épinglé : la barre s'ouvre sur son champ de recherche et son
  // menu, et les trois puces sont ce qui la remplit en un clic.
  pinned = $state<string[]>([]);
  query = $state("");
  readonly index = $derived.by(() =>
    buildCardIndex(this.#host.carPool, this.defs, true, hasOwnDriver, this.#host.setup.car_id),
  );
  readonly #matches = $derived(buildPredicate(this.defs, this.filters, this.index.ctx));
  readonly pool = $derived.by(() => this.#host.carPool.filter((c) => this.#matches(c) && matchesQuery(c, this.query)));

  /** AUTO: the grid follows the pool. MANUAL: the user edited it. Starts
   * MANUAL — what a file from before the mode reads as — and a draw makes it
   * AUTO (`fill`). */
  mode = $state<GridMode>("manual");

  /** Rows whose car left the pool, in a MANUAL grid. Empty while the library is
   * still loading: an empty pool then means "not known yet", not "nothing
   * matches". */
  readonly outside = $derived.by(() =>
    this.mode === "manual" && this.#host.carPool.length
      ? outsidePool(this.#opponents, new Set(this.pool.map((c) => c.id_interne)))
      : [],
  );

  // --- Skins par voiture (cache, SESSION§3.3) : chargés à la demande pour
  // assigner un skin à chaque adversaire, et réutilisés par la popup. ---
  skinsByCarId = $state<Record<string, SkinItem[]>>({});

  /** Calculé ici et non dans le plateau depuis que l'alerte doit **remonter sur
   * l'entrée de navigation** (L5§1.3) : une alerte sur une page qu'on ne
   * regarde pas ne vaut pas mieux que pas d'alerte. */
  readonly duplicateDrivers = $derived.by(() => hasDuplicateDrivers(this.#host.setup.opponents, (o) => this.skinOf(o)));

  constructor(host: GridHost) {
    this.#host = host;
    // The one place that watches the pool: whoever changes it — a chip, a token
    // in the bar, the search box, the picker's own bar — the grid reacts to the
    // pool, not to the gesture. Must be built while the screen initialises.
    $effect(() => {
      const sig = serializeFilters(this.query, this.filters);
      void this.pinned.length;
      untrack(() => this.#onPoolEffect(sig));
    });
  }

  // --- Following the pool (AUTO) ---------------------------------------------
  //
  // `#poolSig` is the pool as the grid last saw it. Anything that loads a pool
  // (`restorePool`, `restore`) writes it at the same time, so that only a change
  // the USER made reads as one — a preset applied on a type switch must not redraw
  // the grid under it.
  #poolSig: string | null = null;
  /** The filters as of the previous run of the effect: what `Undo` goes back to,
   * since the effect only sees the new ones. */
  #stable: Pick<GridSnapshot, "filters" | "query" | "pinned"> | null = null;
  /** The state before the first change of a burst of typing. */
  #burst: GridSnapshot | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** Settled typing: the search box would otherwise redraw at every key. */
  static readonly REDRAW_DELAY_MS = 350;

  #capture(): GridSnapshot {
    return {
      opponents: $state.snapshot(this.#opponents),
      count: this.count,
      mode: this.mode,
      filters: $state.snapshot(this.filters),
      query: this.query,
      pinned: $state.snapshot(this.pinned),
    };
  }

  #syncPool() {
    this.#poolSig = serializeFilters(this.query, this.filters);
    this.#stable = {
      filters: $state.snapshot(this.filters),
      query: this.query,
      pinned: $state.snapshot(this.pinned),
    };
    this.#cancelPending();
  }

  #cancelPending() {
    clearTimeout(this.#timer);
    this.#burst = null;
  }

  #onPoolEffect(sig: string) {
    const before = this.#stable;
    const changed = this.#poolSig !== null && sig !== this.#poolSig;
    this.#poolSig = sig;
    this.#stable = {
      filters: $state.snapshot(this.filters),
      query: this.query,
      pinned: $state.snapshot(this.pinned),
    };
    if (!changed || this.mode !== "auto" || !before) return;
    // Only AUTO gets here; the rule itself (`onPoolChange`) is decided when the
    // typing has settled, against the pool as it is then.
    this.#burst ??= { ...this.#capture(), ...before };
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => {
      const burst = this.#burst;
      this.#burst = null;
      if (burst && onPoolChange(this.mode, this.pool.length) === "redraw") void this.redraw("pool", burst);
    }, OpponentGrid.REDRAW_DELAY_MS);
  }

  /** Throws the grid away and draws it again from the pool, back to AUTO — the
   * `Redraw` button, `Follow the pool again`, and the pool changing under an
   * AUTO grid. `before` is what `Undo` restores. */
  async redraw(reason: RedrawReason, before: GridSnapshot = this.#capture()) {
    this.#cancelPending();
    if (await this.fill()) showRedrawToast(reason, () => this.restore(before));
  }

  /** Puts a snapshot back: the grid and the pool that drew it. */
  restore(s: GridSnapshot) {
    this.#gen++;
    this.query = s.query;
    this.filters = s.filters;
    this.pinned = s.pinned;
    this.#syncPool();
    this.#opponents = s.opponents;
    this.count = s.count;
    this.mode = s.mode;
  }

  /** `Remove them`: drops the rows that left the pool. The grid stays the
   * user's. */
  removeOutside() {
    const ids = new Set(this.pool.map((c) => c.id_interne));
    this.#opponents = withoutOutside(this.#opponents, ids);
    this.count = this.#opponents.length;
  }

  /** Every edit of a row is the user taking the grid over (SESSION§3.1). */
  #edited() {
    this.mode = modeAfter(this.mode, "edit");
    this.#cancelPending();
  }

  get #opponents(): Opponent[] {
    return this.#host.setup.opponents;
  }
  set #opponents(value: Opponent[]) {
    this.#host.setup.opponents = value;
  }

  async ensureSkins(carId: string): Promise<SkinItem[]> {
    const cached = this.skinsByCarId[carId];
    if (cached) return cached;
    let skins: SkinItem[];
    try {
      skins = await listModSkins(carId);
    } catch {
      skins = [];
    }
    this.skinsByCarId = { ...this.skinsByCarId, [carId]: skins };
    return skins;
  }

  /** La livrée d'une ligne, quand elle est connue — et par elle, le pilote que
   * le jeu nommera. */
  skinOf(opp: Opponent): SkinItem | undefined {
    return opp.car_skin ? this.skinsByCarId[opp.car_id]?.find((sk) => sk.id === opp.car_skin) : undefined;
  }

  /** Le registre de ce que le plateau courant porte déjà : une ligne ajoutée
   * après coup doit éviter les mêmes pilotes que le tirage initial. `skip`
   * exclut la ligne qu'on est en train de remplacer, qui ne se fait pas
   * concurrence à elle-même. */
  async #takenFromGrid(skip = -1): Promise<TakenIdentities> {
    const taken = newTaken();
    for (const [i, o] of this.#opponents.entries()) {
      if (i === skip || !o.car_skin) continue;
      const sk = (await this.ensureSkins(o.car_id)).find((x) => x.id === o.car_skin);
      if (sk) markTaken(taken, sk);
      else taken.skins.add(o.car_skin);
    }
    return taken;
  }

  async #skinFor(carId: string, taken: TakenIdentities): Promise<string | null> {
    return pickSkin(await this.ensureSkins(carId), taken);
  }

  /** Génère `n` adversaires tirés dans le vivier (`pickCars`), chacun avec sa
   * livrée. */
  async #generate(n: number, excludeCarIds: Set<string>): Promise<Opponent[]> {
    const { carPool, setup } = this.#host;
    const picks = pickCars(this.pool, n, excludeCarIds, Math.random, carPool.find((c) => c.id_interne === setup.car_id) ?? null);
    const taken = newTaken();
    const out: Opponent[] = [];
    for (const c of picks) out.push(newOpponent(c.id_interne, await this.#skinFor(c.id_interne, taken)));
    return out;
  }

  /** Tire N voitures dans le vivier et **remplace** le plateau, qui redevient
   * AUTO. Rend `false` quand une action plus récente a pris le dessus. */
  async fill(): Promise<boolean> {
    const gen = ++this.#gen;
    const opponents = await this.#generate(this.count, new Set());
    // Une action plus récente (nouveau tirage, ou adversaires imposés
    // depuis la bibliothèque) a pris le dessus entre-temps : ne pas écraser.
    if (gen !== this.#gen) return false;
    this.#opponents = opponents;
    this.mode = modeAfter(this.mode, "draw");
    return true;
  }

  async setCount(raw: number) {
    const n = Math.max(0, Math.min(30, Math.round(raw) || 0));
    this.count = n;
    const current = this.#opponents;
    if (n < current.length) {
      this.#opponents = current.slice(0, n);
    } else if (n > current.length) {
      const exclude = new Set(current.map((o) => o.car_id));
      const extra = await this.#generate(n - current.length, exclude);
      this.#opponents = [...current, ...extra];
    }
  }

  remove(index: number) {
    this.#edited();
    this.#opponents = this.#opponents.filter((_, i) => i !== index);
    this.count = this.#opponents.length;
  }

  /** Une cellule d'une ligne du plateau (§4.1/§4.2). `null` sur un texte, et
   * `null` sur la force, valent **`Auto`** : la ligne n'a pas de surcharge et
   * le jeu décide. C'est ce que fait un champ vidé — le geste naturel pour dire
   * « je ne décide pas », et la raison pour laquelle aucun menu de ligne n'est
   * nécessaire pour y revenir. Le lest et la bride n'ont pas d'`Auto` : « rien »
   * s'y dit par 0, comme dans le preset. */
  setCell(index: number, patch: Partial<Opponent>) {
    this.#edited();
    const opponents = [...this.#opponents];
    opponents[index] = { ...opponents[index], ...patch };
    this.#opponents = opponents;
  }

  /** Force d'une ligne, indépendante de la fourchette globale qui ne sert qu'à
   * la génération. `null` = la cellule repasse en `Auto` — c'est ce que
   * fait un champ vidé, le geste naturel pour dire « je ne décide pas ». */
  setLevel(index: number, raw: number | null) {
    this.#edited();
    const opponents = [...this.#opponents];
    opponents[index] = { ...opponents[index], ai_level: raw == null ? null : clampAiLevel(raw) };
    this.#opponents = opponents;
  }

  /** Aggression of a row, the same way: `null` gives it back to the global
   * band, a value is clamped into CM's 0-100. */
  setAggression(index: number, raw: number | null) {
    this.setCell(index, { aggression: raw == null ? null : clampAggression(raw) });
  }

  /** Ajoute la même voiture qu'un adversaire existant, avec un skin différent
   * (pas encore pris par un autre adversaire de ce mod dans le plateau) —
   * rebouclé sur les skins déjà pris si tous sont épuisés (`pickSkin`, même
   * logique que la génération initiale). Insérée juste après la ligne source. */
  async duplicate(index: number) {
    this.#edited();
    const source = this.#opponents[index];
    const skin = await this.#skinFor(source.car_id, await this.#takenFromGrid());
    const clone: Opponent = { ...source, car_skin: skin };
    this.#opponents = [...this.#opponents.slice(0, index + 1), clone, ...this.#opponents.slice(index + 1)];
    this.count = this.#opponents.length;
  }

  /** Adversaires envoyés depuis la sélection groupée de la bibliothèque
   * voitures (§6.3ter). « set » remplace entièrement la liste ; « add » la
   * complète. Le jeton est incrémenté pour invalider toute génération DÉJÀ en
   * vol (ex. si le type de session était déjà "course" à l'arrivée sur cet
   * écran, le montage en a lancé une) : sans ça, son résultat arrive après
   * coup et écrase les adversaires qu'on vient d'imposer. */
  impose(action: OpponentsAction) {
    this.#gen++;
    this.#edited();
    const additions: Opponent[] = action.carIds.map((carId) =>
      newOpponent(carId, getPreferredSkin(carId)?.id ?? null),
    );
    this.#opponents = action.mode === "set" ? additions : [...this.#opponents, ...additions];
    this.count = this.#opponents.length;
  }

  /** Remplacement d'une ligne : la force est celle de la ligne, le skin est
   * tiré dans ceux de la nouvelle voiture (SESSION§3). */
  async replace(index: number, carId: string) {
    this.#edited();
    const skin = await this.#skinFor(carId, await this.#takenFromGrid(index));
    const opponents = [...this.#opponents];
    opponents[index] = { ...opponents[index], car_id: carId, car_skin: skin };
    this.#opponents = opponents;
  }

  /** Ajout en fin de plateau, dans l'ordre de la liste. Skin et force suivent
   * les règles déjà en place — rien de neuf ici. */
  async add(carIds: string[]) {
    this.#edited();
    const additions: Opponent[] = [];
    const taken = await this.#takenFromGrid();
    for (const carId of carIds) additions.push(newOpponent(carId, await this.#skinFor(carId, taken)));
    if (!additions.length) return;
    this.#opponents = [...this.#opponents, ...additions];
    this.count = this.#opponents.length;
  }

  /** Rétablit le vivier d'un preset ou d'une session enregistrée, **ou le
   * reconstruit** depuis les champs de l'époque des onglets (`migrateTabPool`).
   * `player` is the car being driven, which the old `same car` tab meant. */
  restorePool(p: SavedPool, player: ModCard | null) {
    this.mode = gridModeOf(p.grid_auto);
    if (p.grid_filters) {
      const snap = parseFilters(p.grid_filters, this.defs, classAliases());
      this.query = snap.query;
      this.filters = snap.filters;
      this.pinned = p.grid_pinned ?? [];
    } else {
      this.query = "";
      this.filters = migrateTabPool(p, player, classAliases());
      this.pinned = [];
    }
    this.#syncPool();
  }

  /** The pool as presets and saved sessions store it; the mode goes next to it
   * (`mode`). */
  serializedPool(): string {
    return serializeFilters(this.query, this.filters);
  }

  // --- Grilles enregistrées (§5) -------------------------------------------
  //
  // Une grille n'est PAS une session : elle ne porte que les adversaires et ce
  // qui fait le caractère du plateau (fourchette de force, agressivité), donc
  // la charger dans une session déjà configurée ne touche ni à la météo, ni à
  // l'heure, ni au type de session. C'est le cas réel : le même plateau GT3 sur
  // dix circuits.

  /** The grid as it is saved under `name`. */
  toSaved(name: string): SavedGrid {
    const setup = this.#host.setup;
    return {
      name,
      savedAt: new Date().toISOString(),
      // Une **copie**, jamais un lien (CIBLE§5.1) : sans `$state.snapshot`, c'est
      // le proxy réactif du plateau courant qui partirait au backend, et
      // modifier le plateau changerait la grille enregistrée.
      opponents: $state.snapshot(setup.opponents),
      // Les grilles gardent les bornes : c'est le vocabulaire de Content
      // Manager, d'où viennent les grilles importées. La conversion se fait
      // ici, à la frontière, plutôt que deux vocabulaires dans le modèle.
      aiLevelMin: Math.max(AI_LEVEL_MIN, setup.ai_level - setup.ai_spread),
      aiLevelMax: Math.min(AI_LEVEL_MAX, setup.ai_level + setup.ai_spread),
      aggression: setup.aggression,
    };
  }

  /** Charge une grille : **seuls les adversaires changent**, plus ce qui fait
   * le caractère du plateau. Une voiture disparue de la bibliothèque depuis
   * l'enregistrement est retirée — the caller says so —, jamais en échouant :
   * une grille survit à des années de bibliothèque remaniée. */
  loadSaved(grid: SavedGrid): { kept: number; missing: number } {
    const setup = this.#host.setup;
    const known = new Set(this.#host.carPool.map((c) => c.id_interne));
    const kept = grid.opponents.filter((o) => known.has(o.car_id)).map(restoreOpponent);
    this.#gen++;
    this.#edited();
    setup.opponents = kept;
    this.count = kept.length;
    const band = centerSpreadOf(clampAiLevel(grid.aiLevelMin), clampAiLevel(grid.aiLevelMax));
    setup.ai_level = band.center;
    setup.ai_spread = band.spread;
    setup.aggression = Math.max(0, Math.min(100, grid.aggression));
    return { kept: kept.length, missing: grid.opponents.length - kept.length };
  }
}
