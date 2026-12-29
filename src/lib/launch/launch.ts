// Pont typé vers le lancement de session (L4, §8).
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import { PAUSE_SESSION, pauseGridThumbs } from "$lib/gridthumbs/gridThumbs.svelte";
import type {
  LiveWeather,
  PureStartOptions,
  WeatherArchive,
  WeatherCondition,
  WeatherPlanRef,
} from "$lib/weather/weather";
import type { Opponent } from "./opponent";

export type SessionType = "practice" | "hotlap" | "race" | "trackday";

/** Départ en Practice (SESSION§3) : "pit"/"track"/"hotlap" → `StartType` du preset
 * Quick Drive ("PIT"/"TRACK"/"HOTLAP_START", voir `PracticeStart` côté Rust). */
export type PracticeStart = "pit" | "track" | "hotlap";

/** Niveau d'une aide au pilotage — les trois états d'Assetto Corsa lui-même
 * (`0,1,2` en face de `Off,Factory,On` dans le launcher du jeu, voir
 * `AssistLevel` côté Rust). `factory` garde l'équipement réel de la voiture,
 * et c'est pourquoi `on` ne peut rien ajouter à une voiture qui n'a pas
 * l'aide. */
export type AssistLevel = "off" | "factory" | "on";

// The opponent and its strength bounds live in `opponent.ts`, the recalibration
// rules of a saved setting in `setupRules.ts` — both loadable by Vitest, and
// re-exported here so that the screens keep one import.
export {
  AI_LEVEL_MIN,
  AI_LEVEL_MAX,
  AGGRESSION_MIN,
  AGGRESSION_MAX,
  clampAiLevel,
  clampAggression,
  AUTO_CELL,
  newOpponent,
  type Opponent,
} from "./opponent";
export { TRACK_GRIPS, GRIP_WEATHER, nearestGrip, START_MODES, assistLevelFrom } from "./setupRules";

/** Un état de piste tel que l'écran le lit (SETUP§2.2) : **un objet nommé porteur
 * de quatre valeurs**, jamais un cas d'énumération. C'est ce qui permettra d'y
 * ajouter des états d'une autre provenance sans que l'écran ait à changer —
 * ce ne sera qu'une entrée de plus dans la liste. */
export interface TrackStateOption {
  /** `"builtin"` (table du jeu) ou `"cm"` (preset utilisateur de Content
   * Manager). **Le nom seul ne distingue pas** : rien n'empêche d'appeler son
   * preset « Green », et c'est le couple origine + nom qu'une session retient
   * (§4.6). */
  origin: TrackStateOrigin;
  /** Grip de départ, en pourcentage : il sert d'identifiant parce que c'est le
   * seul des quatre que le réglage retient. */
  start: number;
  name: string;
  transfer: number;
  randomness: number;
  lap_gain: number;
  description: string;
  /** L'entrée « Auto », qui n'est pas un état mais le drapeau `WeatherDefined` :
   * ses quatre valeurs sont celles de Green, en repli. */
  weather_defined: boolean;
}

export type TrackStateOrigin = "builtin" | "cm";

/** Ce qu'une session retient d'un état de piste (L4§4.7) : sa référence **et**
 * ses quatre valeurs.
 *
 * Ce qui part au jeu, ce sont les nombres — le nom n'est qu'une étiquette. Les
 * mémoriser est ce qui fait qu'un preset supprimé ou renommé dans Content
 * Manager ne modifie jamais en silence une session déjà enregistrée : elle
 * reste jouable telle qu'elle a été réglée, et l'écran dit seulement que la
 * référence a disparu. */
export interface TrackStateRef {
  origin: TrackStateOrigin;
  name: string;
  start: number;
  transfer: number;
  randomness: number;
  lap_gain: number;
  weather_defined: boolean;
  description: string | null;
}

/** L'état d'une option de la liste, ramené à ce qu'une session en retient. */
export function trackStateRefOf(o: TrackStateOption): TrackStateRef {
  return {
    origin: o.origin,
    name: o.name,
    start: o.start,
    transfer: o.transfer,
    randomness: o.randomness,
    lap_gain: o.lap_gain,
    weather_defined: o.weather_defined,
    description: o.description || null,
  };
}

/**
 * Retrouve dans la liste courante l'option que la session référence.
 *
 * **Par origine ET par nom** : le nom seul confondrait un `Green` maison avec
 * celui du jeu. `undefined` quand la référence a disparu — un preset supprimé
 * dans CM —, ce que l'écran dit sans rien bloquer.
 */
export function findTrackState(states: TrackStateOption[], ref: TrackStateRef | null): TrackStateOption | undefined {
  if (!ref) return undefined;
  return states.find((s) => s.origin === ref.origin && s.name === ref.name);
}

/** Une nationalité offerte par le jeu, et son drapeau (§4.2).
 *
 * **Ce n'est pas un champ libre** : Assetto Corsa en tient la liste — 221
 * entrées dans `launcher/themes/.base/ac.utils.js`, toutes pourvues d'un
 * drapeau dans `content/gui/NationFlags/<CODE>.png`. Ce qui est **stocké** est
 * le nom entier, jamais le code : c'est ce que dit `ui_skin.json`, et ce que
 * porte le tableau `Nationalities` d'un preset de grille CM. */
export interface Nationality {
  /** ISO 3166-1 alpha-3 — sert à trouver le drapeau, jamais à stocker. */
  code: string;
  name: string;
  /** Chemin du PNG, à passer à `previewSrc`. `null` si le fichier manque. */
  flag: string | null;
  /** ISO 3166-1 alpha-2, what the name is translated from; `null` for the
   * British nations (`nationalities.rs`). */
  iso2: string | null;
}

/** Liste vide quand l'installation du jeu n'est pas lisible : la cellule
 * retombe alors sur la saisie libre plutôt que d'offrir un menu vide. */
export function nationalities(): Promise<Nationality[]> {
  return invoke<Nationality[]>("nationalities");
}

/** La liste des états, lue côté Rust dans la table du jeu. */
export function trackStates(): Promise<TrackStateOption[]> {
  return invoke<TrackStateOption[]>("track_states");
}

/** Saison optionnelle associée à une session (SESSION§3.3) — influence la
 * température recommandée et, best-effort côté CSP, le rendu (arbres,
 * neige). "" = aucune saison choisie. */
export type Season = "" | "spring" | "summer" | "autumn" | "winter";

/** Position de départ du joueur (SETUP§2.6), **course uniquement**. Résolue côté
 * Rust, où la taille du plateau est connue pour de bon. `random` est le défaut,
 * et le seul des quatre qui ne fixe rien. */
export type StartMode = "random" | "first" | "second" | "last";

/** Agressivité de l'IA (§4.4). Défaut **0**, celui de CM — à ne pas
 * « améliorer » : c'est la valeur avec laquelle des milliers d'heures de course
 * ont été réglées. Pas de 5, comme la tolérance de performance. Ses bornes
 * vivent dans `opponent.ts`, avec celles de la force. */
export const AGGRESSION_STEP = 5;

/** Les quatre pièces telles que le backend les nomme — `model` est le corps,
 * comme `driver3d.ini` l'appelle. */
export interface DriverChoice {
  model: string | null;
  suit: string | null;
  gloves: string | null;
  helmet: string | null;
}

export interface RaceSetup {
  car_id: string;
  car_skin: string | null;
  /** Le pilote choisi pour cette voiture, posé dans son dossier juste avant le
   * lancement (`driverapply` côté Rust). `null` = cette voiture n'a rien de
   * particulier, et ce qui avait été posé pour elle est retiré. */
  driver: DriverChoice | null;
  track_id: string;
  track_layout: string | null;
  session_type: SessionType;
  /** Plateau d'adversaires (mode course uniquement), chacun avec son niveau IA. */
  opponents: Opponent[];
  /** Force de l'IA : un **centre et un écart** (SETUP§2.9), pas un minimum et un
   * maximum. Le geste fréquent est de monter tout le plateau de quelques
   * points sans en changer la dispersion, et il ne doit pas demander deux
   * manipulations. Les deux bornes en sont déduites, bornées, à la frontière
   * du preset. */
  ai_level: number;
  ai_spread: number;
  /** Agressivité de l'IA, même modèle. */
  aggression: number;
  aggression_spread: number;
  /** Lest et bride **du joueur** (SETUP§2.7), 0-200 kg et 0-100 %. Valables dans les
   * quatre types de session — ils s'éditent dans la carte voiture du panneau
   * gauche, et `playerHandicap.svelte.ts` est ce qui les y relie. */
  player_ballast: number;
  player_restrictor: number;
  /** Position de départ du joueur (SETUP§2.6), course uniquement. */
  start_mode: StartMode;
  laps: number;
  weather: string;
  /** A weather plan instead of `weather`, compiled at launch (METEO§12). Absent = the simple weather. */
  weather_plan?: WeatherPlanRef | null;
  /** Real weather (METEO§3.2), instead of a plan or `weather`; wins if both are set. */
  weather_live?: LiveWeather | null;
  /** A past day's real weather at the track, sent by a championship round
   * (CHAMP§5.5) and made into a plan at launch. */
  weather_archive?: WeatherArchive | null;
  /** How long the weather runs when the launch has no known end (METEO§2.2). */
  weather_minutes?: number | null;
  /** How fast the day goes by, `TimeMultipler` of the preset (SESSION§3.3).
   * Absent or `null`: real time. */
  time_multiplier?: number | null;
  /** Tyre wear and fuel consumption multiplied by `time_multiplier`
   * (SESSION§3.3). */
  wear_follows_time?: boolean;
  /** Start wetness and puddles of a Pure plan (METEO§3.2). */
  weather_pure_start?: PureStartOptions;
  time_hours: number;
  ambient_c: number | null;
  road_c: number | null;
  wind_speed_kmh: number | null;
  wind_direction_deg: number | null;
  /** Saison optionnelle (SESSION§3.3) — voir season_date pour la valeur réellement écrite. */
  season: string | null;
  /** Date ISO (YYYY-MM-DD) associée à la saison choisie ; best-effort côté preset Quick Drive (udt/dtv). */
  season_date: string | null;
  penalties: boolean;
  jump_start_penalty: number;
  /** L'état de piste retenu, porté en entier (L4§4.7). `null` sur une
   * configuration antérieure : `grip` est alors relu. */
  track_state: TrackStateRef | null;
  /** Ancien réglage — le seul pourcentage de départ. Gardé pour la relecture,
   * plus jamais la source de vérité. */
  grip: number;
  /** Essais libres avant la course (weekend Quick Drive) — indépendants de la qualification. */
  practice_enabled: boolean;
  practice_minutes: number;
  /** Qualification avant la course (SESSION§3). Décochée, le preset bascule sur le
   * mode course sèche de CM : son mode Weekend n'a pas d'état « pas de
   * qualif ». Les essais libres n'existant que dans Weekend, ils la suivent. */
  qualify_enabled: boolean;
  /** Durée qualif quand elle est demandée (mini 5 min, borne de CM). */
  qualify_minutes: number;
  ghost_car: boolean;
  /** Avance du fantôme en secondes (SETUP§2.8), hotlap uniquement. */
  ghost_advantage: number;
  /** Départ en Practice (mode Practice uniquement). */
  practice_start: PracticeStart;
  damage: number;
  fuel_rate: number;
  tyre_wear: number;
  tyre_blankets: boolean;
  abs: AssistLevel;
  traction_control: AssistLevel;
  ideal_line: boolean;
}

/** Ce que la voiture avait d'usine — lu dans son `electronics.ini` (SESSION§3).
 * `null` quand elle ne le dit pas : l'écran n'affiche alors rien. */
export interface FactoryAssists {
  abs: boolean;
  tractionControl: boolean;
}

/** Aides d'usine de la voiture en session, pour dire ce que « Factory » vaut
 * **pour elle**. Jamais une erreur : une voiture muette rend `null`. */
export function carFactoryAssists(carId: string): Promise<FactoryAssists | null> {
  return invoke<FactoryAssists | null>("car_factory_assists", { carId });
}

export interface SkinItem {
  id: string;
  name: string;
  preview: string | null;
  /** `livery.png` (couleurs/motif du skin seul, sans la voiture) — `null` si absent. */
  livery: string | null;
  /** Pilote, numéro et pays déclarés par la livrée : **ce que vaut une cellule
   * `Auto` du plateau**, puisque c'est ce que le jeu emploiera pour l'IA qui la
   * porte. `null` quand la livrée ne le dit pas. */
  driver: string | null;
  number: string | null;
  country: string | null;
  /** The team the livery declares (CHAMP§14.1bis). */
  team: string | null;
}

/** Skins de la version active d'un mod, lus dans la bibliothèque (fiche détail §6.3). */
export function listModSkins(id: string): Promise<SkinItem[]> {
  return invoke<SkinItem[]>("list_mod_skins", { id });
}

/** Fonctionnalités CSP effectivement détectées pour un mod (§6) : config
 * propre au mod + config CSP "chargée" séparément par CSP (hors du mod — ce
 * qui manquait pour le contenu de base). Valeurs possibles : "grassfx",
 * "rainfx", "lightingfx", "season". Sert à griser les réglages non supportés
 * sur l'écran de session (saison, avertissement pluie). */
export function getModCspFeatures(id: string): Promise<string[]> {
  return invoke<string[]>("get_mod_csp_features", { id });
}

export interface WeatherStack {
  csp: boolean;
  sol: boolean;
  vanilla: boolean;
}

export interface WeatherOption {
  id: string;
  label: string;
  available: boolean;
  weather: string | null;
  backend: string | null;
  reason: string | null;
  wet: boolean;
}

/** Température + vent implicites (SESSION§3.3/SESSION§3) — jamais saisis manuellement. */
export interface ImplicitConditions {
  ambient: number;
  road: number;
  wind_speed_kmh: number;
  wind_direction_deg: number;
}

/** One condition of CSP for the list behind the tiles (METEO§9.1). */
export interface ConditionChoice {
  condition: WeatherCondition;
  family: "sky" | "visibility" | "rain" | "storm" | "snow" | "temperature";
  /** The preset's `WeatherId`: `*<ac.WeatherType>`. */
  weather: string;
  wet: boolean;
}

/** Every condition of CSP, in the screen's order; empty without CSP. */
export function weatherConditionChoices(): Promise<ConditionChoice[]> {
  return invoke<ConditionChoice[]>("weather_condition_choices");
}

/** What time and date it is now at the track (METEO§9.1); `null` without a known position. */
export interface TrackNow {
  time_hours: number;
  date: string;
}

export function trackNow(trackId: string, layout: string | null): Promise<TrackNow | null> {
  return invoke<TrackNow | null>("track_now", { trackId, layout });
}

export function weatherOptions(): Promise<WeatherOption[]> {
  return invoke<WeatherOption[]>("weather_options");
}

export function weatherConditions(intent: string, hour: number, season: string | null): Promise<ImplicitConditions> {
  return invoke<ImplicitConditions>("weather_conditions", { intent, hour, season });
}

/** Course du soleil sur le circuit choisi (SESSION§3.3), telle que CSP la
 * calculera : coordonnées et fuseau de `data_track_params.ini`, date effective
 * décidée par `[SEASONS] ALLOW_ADJUSTMENTS`. Toutes les heures sont en heures
 * décimales sur l'horloge locale du circuit ; `null` quand le soleil ne passe
 * pas l'horizon ce jour-là (nuit polaire ou soleil de minuit). */
export interface TrackSun {
  latitude: number;
  longitude: number;
  timezone: string | null;
  utcOffsetHours: number;
  /** "csp" = data_track_params.ini (ce que le jeu lira), "cm" = la copie de
   * cette table dans les données de Content Manager, "geotags" = position
   * déclarée par le mod, fuseau approché d'après la longitude ; "user" =
   * placed by hand (§6.5), timezone approximated the same way. */
  source: "csp" | "cm" | "geotags" | "user";
  seasonalSetting: number;
  dateBasis: "session" | "today" | "midsummer";
  date: string;
  sunrise: number | null;
  sunset: number | null;
  dawn: number | null;
  dusk: number | null;
  solarNoon: number;
  polarNight: boolean;
}

/** `null` quand le circuit n'a de position nulle part : pas de bande jour/nuit
 * plutôt qu'une bande fausse. */
export function trackSun(
  trackId: string,
  layout: string | null,
  seasonDate: string | null,
): Promise<TrackSun | null> {
  return invoke<TrackSun | null>("track_sun", { trackId, layout, seasonDate });
}

/**
 * Lance la session, et **suspend la génération des vignettes** dès le clic.
 *
 * Ici plutôt que dans l'écran qui appelle : c'est le lancement lui-même qui
 * doit rendre la machine, quel que soit le bouton qui l'a déclenché.
 *
 * **Dès le clic, et non à l'apparition du process** — c'est la différence avec
 * la musique, qui, elle, continue de jouer pendant tout l'écran de chargement
 * et ne se coupe qu'une fois la voiture pilotable (`music/watch.rs`). Les deux
 * n'ont pas le même besoin : la musique accompagne l'attente, alors que trois
 * cents conversions pendant qu'Assetto Corsa charge sont exactement ce qui
 * rallonge cette attente.
 *
 * La reprise, elle, est bien celle de la musique : voir `onAcRunning`.
 */
export function launchSession(
  setup: RaceSetup,
  purpose: "session" | "story" | "championship",
  snapshot: unknown = null,
  championship: unknown = null,
): Promise<void> {
  pauseGridThumbs(PAUSE_SESSION);
  return invoke<void>("launch_session", { setup, purpose, snapshot, championship });
}

/**
 * S'abonne à la présence du process d'Assetto Corsa. Renvoie la fonction de
 * désabonnement.
 *
 * **Le fil qui l'annonce existait déjà** : c'est celui qui coupe et reprend la
 * musique de Big Picture (`music/watch.rs`, sondage de `acs.exe` toutes les
 * 500 ms). Le redécouvrir aurait été un second sondage pour la même question.
 */
export function onAcRunning(handler: (running: boolean) => void): Promise<() => void> {
  return listen<boolean>("ac://running", (event) => handler(event.payload));
}

/** One car's line in a session's classification (SESSION§2.6). */
export interface Standing {
  position: number;
  /** Index in the entry list; 0 is the player. */
  car: number;
  driver_name: string;
  car_id: string;
  skin: string;
  laps: number;
  best_lap_ms: number | null;
  total_ms: number;
  /** Did not take the chequered flag — only ever true in a race. */
  dnf: boolean;
}

/** A lap the player drove; one with a cut never counts. */
export interface PlayerLap {
  /** `null` for a cut lap whose time the game did not keep. */
  time_ms: number | null;
  cuts: number;
}

export interface SessionOutcome {
  name: string;
  kind: "practice" | "qualifying" | "race" | "hotlap" | "other";
  /** Race distance in laps; 0 for a session run against the clock. */
  race_laps: number;
  duration_minutes: number;
  standings: Standing[];
  /** The player's laps, cut ones included, in the order driven. */
  player_laps: PlayerLap[];
  /** Whether any car began a lap. */
  any_lap_begun: boolean;
}

export interface SessionResult {
  track: string;
  /** The entry list; the first is the player. */
  entries: { driver_name: string; car_id: string; skin: string }[];
  /** In the order they ran: practice, qualifying, race. */
  sessions: SessionOutcome[];
}

/** What the game wrote at the end of the session launched at `sinceMs`
 * (`Date.now()` taken at launch), or `null` while it has written nothing newer
 * — an older file belongs to a previous session (SESSION§2.6). */
export function readSessionResult(sinceMs: number): Promise<SessionResult | null> {
  return invoke<SessionResult | null>("read_session_result", { sinceMs });
}

/** Ouvre Content Manager sans argument (§7.2). */
export function openContentManager(): Promise<void> {
  return invoke<void>("open_content_manager");
}

/** Steam tourne-t-il ? (SESSION§2.3) Assetto Corsa est un jeu Steam : sans Steam,
 * le lancement échoue côté Content Manager, après que Pit Box a rendu la main
 * — donc sans erreur qu'on puisse afficher. D'où ce contrôle avant lancement. */
export function isSteamRunning(): Promise<boolean> {
  return invoke<boolean>("is_steam_running");
}

/** Lance l'aperçu 3D natif (acShowroom.exe) ciblé sur une voiture (+ skin
 * optionnel). Process indépendant, affiché par-dessus l'app : c'est
 * l'utilisateur qui ferme le showroom pour revenir à Pit Box. */
export function openNativeShowroom(carId: string, skinId?: string | null): Promise<void> {
  return invoke<void>("open_native_showroom", { carId, skinId: skinId ?? null });
}

/** Une scène de showroom installée dans AC (`content/showroom/<id>`). */
export interface ShowroomOption {
  id: string;
  name: string;
}

/** Showrooms installés, pour le choix de scène des réglages. */
export function listShowrooms(): Promise<ShowroomOption[]> {
  return invoke<ShowroomOption[]>("list_showrooms");
}
