// Génération des vignettes de la grille (docs/SPEC-grille.md GRILLE§5).
//
// **Le problème que ça règle.** Les `preview.png` d'origine sont hétérogènes —
// rendus sur noir, sur blanc, captures en jeu, photos — et l'œil passe son
// temps à se réadapter à un fond nouveau à chaque carte, si bien qu'il ne
// compare jamais les *formes*. Or identifier une voiture, c'est comparer des
// formes. Rendre les 312 dans le même cadrage, la même lumière et sur le même
// fond est un changement de nature, pas de degré.
//
// **Trois décisions structurent ce module, toutes prises contre une solution
// plus évidente :**
//
//  1. *Au fil de l'eau, jamais en masse.* Une carte demande sa vignette quand
//     elle entre dans le champ de vision, pas au chargement de la liste : la
//     bibliothèque se normalise pendant qu'on l'utilise, sans attente initiale.
//     Ce qui devient visible passe devant le reste de la file (GRILLE§5.4).
//  2. *Une conversion à la fois, et hors du cache d'aperçus.* Le backend écrit
//     le modèle dans un brouillon qu'il vide avant chaque conversion : le pic
//     disque est celui d'une voiture, et le cache LRU — qui protège les
//     voitures qu'on consulte vraiment — n'est jamais touché (GRILLE§5.3).
//  3. *Un seul contexte WebGL, gardé pour la session.* Un `WebGLRenderer` par
//     carte épuiserait la limite du navigateur (seize contextes en pratique)
//     dès la première rangée. Celui-ci ne rend jamais à l'écran : il produit un
//     PNG, que le backend range et resert ensuite tel quel.
import { convertFileSrc } from "@tauri-apps/api/core";
import type * as ThreeModule from "three";

import {
  forgetGridThumbnail,
  frozenGridThumbnail,
  gridThumbnail,
  gridThumbnails,
  markGridThumbnailFailed,
  prepareGridModel,
  releaseGridModel,
  saveGridThumbnail,
  type GridTemplate,
  type GridThumb,
} from "./gridThumbs";
import { gridThumbsOn, gridThumbsReady, type GridPreset } from "./gridThumbPrefs.svelte";
import { applyGlassRules } from "$lib/preview3d/materials";
import { createRig, disposeModel, disposeRig, drawGraded, ensureMirror, renderThumbnail } from "./render";
import { acceptStaleRedo, noteStale, staleRedoAccepted } from "./staleThumbs.svelte";

/** `none`: a car in the showcase with no frozen thumbnail for this preset —
 * its card shows its frozen image. `looking`: the disk has been asked whether
 * the thumbnail exists, and has not answered yet — the card shows nothing
 * rather than the mod's photo it would replace a moment later. `pending`: it
 * waits in the render queue, the disk having said it is not there. */
type Entry =
  | { url: string }
  | { looking: true }
  | { pending: true }
  | { failed: string }
  | { none: true };

const cache = $state<Record<string, Entry>>({});

/**
 * La clé mêle le **gabarit**, pas le preset.
 *
 * Deux presets aux mêmes valeurs de rendu produisent la même image et doivent
 * la partager ; ce qui les distingue par ailleurs — leur nom, leur mat — ne
 * change pas un pixel. C'est la même règle que côté disque, où le nom de
 * fichier porte l'empreinte du gabarit et rien d'autre : changer la couleur de
 * fond d'un preset ne doit pas régénérer trois cents images.
 */
function keyOf(template: GridTemplate, carId: string, skinId: string | null): string {
  return `${JSON.stringify(template)}|${carId}|${skinId ?? ""}`;
}

/**
 * La vignette régénérée de cette voiture, ou `null` s'il n'y en a pas (encore).
 *
 * Lecture réactive et **sans effet de bord** : appelée pour chaque carte à
 * chaque rendu de la grille, elle ne doit rien déclencher. C'est
 * `requestGridThumb` qui met en file, et seulement quand la carte devient
 * visible.
 */
export function gridThumb(template: GridTemplate, carId: string, skinId: string | null): string | null {
  const entry = cache[keyOf(template, carId, skinId)];
  return entry && "url" in entry ? entry.url : null;
}

/**
 * Whether the card may show the mod's own photo: the thumbnail is known not to
 * exist yet (queued, failed), not merely not looked up yet. Until the disk has
 * answered, the card shows nothing — showing the photo and switching to the
 * thumbnail a moment later was the flicker this exists for. Reactive and
 * side-effect free, like `gridThumb`.
 */
export function gridThumbSettled(template: GridTemplate, carId: string, skinId: string | null): boolean {
  const entry = cache[keyOf(template, carId, skinId)];
  return !!entry && !("looking" in entry);
}

/** A car as its picture needs it: a library card, or a mod's detail. */
export interface PicturedCar {
  id_interne: string;
  is_stock: boolean;
  showcase: boolean;
}

/** Whether this car gets a regenerated thumbnail under this preset at all: not
 * a car in the showcase, whose thumbnail is frozen (ESPACE§3.3), nor stock
 * content the preset leaves as it is. */
export function wantsGridThumb(preset: GridPreset, car: PicturedCar): boolean {
  return !car.showcase && !(preset.skipStock && car.is_stock);
}

/**
 * What the picture of a car shows under a preset (GRILLE§5.4): its thumbnail
 * when there is one, the mod's own `photo` when there is known to be none, and
 * nothing — `waiting` — while the disk has not answered. Reactive and
 * side-effect free, like `gridThumb`.
 */
export function carPicture(
  preset: GridPreset,
  template: GridTemplate,
  car: PicturedCar,
  skinId: string | null,
  photo: string | null,
): { src: string | null; waiting: boolean } {
  const regen = car.showcase
    ? frozenThumb(preset.id, template, car.id_interne)
    : gridThumb(template, car.id_interne, skinId);
  const waiting =
    regen === null &&
    wantsGridThumb(preset, car) &&
    gridThumbsOn() &&
    !gridThumbSettled(template, car.id_interne, skinId);
  return { src: waiting ? null : (regen ?? photo), waiting };
}

/**
 * Why this car is known not to render under this template — a protected model
 * (GRILLE§7), no model at all —, or `null`. Reactive and side-effect free, like
 * `gridThumb`: it is what offers the in-game render at the right click
 * (GRILLE§7.1), and a car whose card was never shown is simply not known yet.
 */
export function gridThumbFailure(template: GridTemplate, carId: string, skinId: string | null): string | null {
  const entry = cache[keyOf(template, carId, skinId)];
  return entry && "failed" in entry ? entry.failed : null;
}

/** Why a car has no thumbnail when no model can be found for it. */
export const NO_MODEL = "errors.previewModelNotFound";

/** The URL of a thumbnail **just written**. A render done again lands on the
 * same file, hence the same URL, and WebView2 kept serving the image it had
 * cached: the new thumbnail only showed after a restart. The query changes the
 * URL without changing the file the asset protocol reads (it resolves the path
 * alone). A thumbnail read back as it is keeps its plain URL, and its cache. */
function freshFileUrl(path: string): string {
  return `${convertFileSrc(path)}?v=${Date.now()}`;
}

/** Shows a thumbnail produced outside this queue — rendered by the game
 * (GRILLE§7.1) and already stored under its entry name. */
export function adoptGridThumb(template: GridTemplate, carId: string, skinId: string | null, path: string): void {
  cache[keyOf(template, carId, skinId)] = { url: freshFileUrl(path) };
}

/**
 * The key of a frozen thumbnail. The preset counts here, not only the
 * template: when no thumbnail has the exact fingerprint, the choice falls back
 * on an older state **of the same preset** (ESPACE§3.3).
 */
function frozenKeyOf(preset: string, template: GridTemplate, carId: string): string {
  return `frozen|${preset}|${keyOf(template, carId, null)}`;
}

/**
 * The frozen thumbnail of a car in the showcase, or `null` (ESPACE§3.3).
 * Reactive and side-effect free, like `gridThumb`.
 */
export function frozenThumb(preset: string, template: GridTemplate, carId: string): string | null {
  const entry = cache[frozenKeyOf(preset, template, carId)];
  return entry && "url" in entry ? entry.url : null;
}

/**
 * Looks up the frozen thumbnail of a car in the showcase **that became
 * visible**. No queue and no count: a car without its files is never
 * rendered (GRILLE§7), this reads one folder.
 */
export function requestFrozenThumb(preset: string, template: GridTemplate, carId: string): void {
  if (!gridThumbsOn()) return;
  const key = frozenKeyOf(preset, template, carId);
  if (cache[key]) return;
  cache[key] = { pending: true };
  frozenGridThumbnail(carId, preset, template)
    .then((path) => {
      cache[key] = path ? { url: convertFileSrc(path) } : { none: true };
    })
    .catch((e) => {
      // Not remembered: the next time the card shows, it asks again.
      console.error("frozen grid thumbnail", carId, e);
      delete cache[key];
    });
}

interface Job {
  /** Le gabarit sous lequel produire. Porté par le travail et non lu au moment
   * de le faire : la file peut mêler deux presets — la grille en lie un par
   * densité — et une voiture mise en file pour l'un ne doit pas se retrouver
   * rendue avec l'autre parce qu'on a changé de vue entre-temps. */
  template: GridTemplate;
  carId: string;
  skinId: string | null;
  /** Nom lisible, pour la tâche de fond : le GRILLE§8.2 y montre « Nissan Skyline
   * GT-R R34 » et non un identifiant de dossier. */
  name: string;
  key: string;
  /** Asked by hand ("Regenerate"): an older engine's image is redone without
   * waiting for the answer to GRILLE§6.5. */
  force?: boolean;
}

const queue: Job[] = [];
let running = false;

/**
 * Verrou du **brouillon**, côté frontend.
 *
 * Le backend sérialise déjà les conversions, mais pas la fenêtre qui suit :
 * entre le moment où `prepareGridModel` rend son URL et celui où three.js a
 * fini d'aller chercher la géométrie et les textures, le dossier doit rester
 * en place. Or la conversion suivante le vide en commençant. Un seul client
 * (la file) ne se marche jamais dessus ; deux — la file et l'aperçu de
 * réglages — si, et le symptôme serait une voiture sans texture, c'est-à-dire
 * blanche.
 */
let scratchLock: Promise<unknown> = Promise.resolve();

function withScratch<T>(work: () => Promise<T>): Promise<T> {
  // `catch` sur la chaîne, pas sur le travail : un échec ne doit pas geler
  // toutes les prises de verrou suivantes (même piège que la file d'écriture
  // de `ui_prefs.json`).
  const next = scratchLock.then(work, work);
  scratchLock = next.catch(() => undefined);
  return next;
}

/**
 * Pourquoi la file est suspendue, et par qui.
 *
 * **Un ensemble de raisons plutôt qu'un booléen**, parce qu'elles se
 * superposent et ne se lèvent pas ensemble : l'aperçu de l'écran de réglages
 * suspend le temps qu'on manipule ses curseurs, une session lancée suspend
 * jusqu'à la fermeture du jeu. Avec un booléen, fermer l'écran de réglages
 * relancerait la génération pendant que le jeu tourne.
 */
const pauses = new Set<string>();

/** L'aperçu de réglages : ses six conversions et le rendu qu'on manipule ne
 * doivent pas se disputer le brouillon ni le processeur (GRILLE§6.3). */
export const PAUSE_STUDIO = "studio";
/**
 * Une session lancée. **La demande la plus forte de l'utilisateur** : le jeu
 * démarre, il veut toute la machine, et trois cents conversions en arrière-plan
 * sont exactement ce qu'il ne faut pas.
 *
 * Posée **dès le clic** sur « Démarrer » (`launchSession`) et levée à la
 * **fermeture du jeu**, que l'app sait voir : le fil qui coupe et reprend la
 * musique de Big Picture surveille déjà le process d'Assetto Corsa
 * (`music/watch.rs`), et `shellServices.ts` s'abonne à ce qu'il annonce.
 *
 * Les deux bouts ne suivent pas le même signal, et c'est voulu : la musique
 * continue pendant tout l'écran de chargement et ne se coupe qu'une fois la
 * voiture pilotable, alors que les conversions doivent cesser tout de suite —
 * elles rallongeraient précisément ce chargement.
 */
export const PAUSE_SESSION = "session";

export function pauseGridThumbs(reason: string): void {
  pauses.add(reason);
}

export function resumeGridThumbs(reason: string): void {
  if (!pauses.delete(reason) || pauses.size > 0) return;
  void drain();
}

export function gridThumbsPaused(): boolean {
  return pauses.size > 0;
}

/**
 * Avancement de la génération, pour la tâche de fond du GRILLE§8.
 *
 * `total` est **cumulatif sur le lot** et non la taille de la file : celle-ci
 * se vide au fur et à mesure, donc s'en servir donnerait une barre qui recule.
 * Un lot commence quand la file part de zéro et finit quand elle se vide.
 */
const progress = $state({
  total: 0,
  done: 0,
  failed: 0,
  current: null as string | null,
  running: false,
  cancelling: false,
  /** Le lot est fini et son rapport attend d'être fermé à la main (GRILLE§8.2). */
  finished: false,
  startedAt: 0,
});

export function gridThumbProgress() {
  return progress;
}

/** Up to this many cars, a batch says nothing (GRILLE§8.1): the image that
 * appears is the news. Picking a car whose session preset no grid uses renders
 * one image each time, and each left a report to close by hand. */
const QUIET_BATCH = 5;

/** The batch is worth a card in the stack. `total` counts the whole batch, so
 * one that grows past the threshold while running shows up then, and stays. */
export function gridThumbBatchShown(): boolean {
  return progress.total > QUIET_BATCH;
}

/**
 * Temps restant estimé, en secondes, ou `null` tant qu'il serait fantaisiste.
 *
 * **Rien avant une dizaine de voitures** (GRILLE§8.3) : une estimation tirée de deux
 * mesures est fausse d'un facteur trois, et elle détruit la confiance dans
 * toutes les suivantes. Afficher le décompte seul coûte moins cher.
 */
export function gridThumbEta(): number | null {
  // Rien pendant une pause : le temps écoulé continue de courir alors que rien
  // n'avance, donc l'estimation gonflerait à chaque seconde de course.
  if (!progress.running || pauses.size > 0 || progress.done < 10) return null;
  const elapsed = (Date.now() - progress.startedAt) / 1000;
  const remaining = progress.total - progress.done - progress.failed;
  if (remaining <= 0) return null;
  return (elapsed / progress.done) * remaining;
}

/**
 * Arrête le lot. **Ce qui est fait est gardé**, et le rapport le dit — sans
 * cette phrase, on se retrouve avec une grille mixte sans savoir qu'on peut
 * reprendre (GRILLE§8.3).
 */
export function cancelGridThumbs(): void {
  queue.length = 0;
  progress.cancelling = true;
}

/** Ferme le rapport de fin. Il ne part jamais tout seul : cinq minutes de
 * travail méritent qu'on ait le temps de lire ce qu'elles ont donné. */
export function dismissGridThumbReport(): void {
  progress.finished = false;
}

/** Ouvre un lot si la file était vide. */
function beginBatch(): void {
  if (progress.running || queue.length > 0) return;
  progress.total = 0;
  progress.done = 0;
  progress.failed = 0;
  progress.cancelling = false;
  progress.finished = false;
  progress.startedAt = Date.now();
}

/** Met une voiture en file si elle n'y est pas déjà. `front` = elle passe
 * devant tout le reste. */
function enqueue(
  template: GridTemplate,
  carId: string,
  skinId: string | null,
  name: string,
  front: boolean,
): void {
  const key = keyOf(template, carId, skinId);
  if (cache[key]) {
    // Déjà rendue, déjà ratée, ou déjà en file — dans ce dernier cas elle
    // remonte en tête si on la redemande en priorité, sans se dupliquer.
    if (!front) return;
    const queued = queue.findIndex((job) => job.key === key);
    if (queued > 0) queue.unshift(...queue.splice(queued, 1));
    return;
  }
  beginBatch();
  cache[key] = { pending: true };
  const job = { template, carId, skinId, name, key };
  if (front) queue.unshift(job);
  else queue.push(job);
  progress.total += 1;
}

/** Takes a job out of the render queue, and out of the task's count. */
function dequeue(key: string): void {
  const index = queue.findIndex((job) => job.key === key);
  if (index < 0) return;
  queue.splice(index, 1);
  progress.total -= 1;
}

/**
 * Demande la vignette d'une voiture **devenue visible**.
 *
 * Elle passe devant tout le reste de la file : faire défiler ou changer de
 * filtre la réordonne donc de lui-même, ce qui est nouvellement visible
 * d'abord (GRILLE§8.4).
 */
export function requestGridThumb(
  template: GridTemplate,
  carId: string,
  skinId: string | null,
  name = carId,
): void {
  if (!gridThumbsOn()) return;
  const key = keyOf(template, carId, skinId);
  const entry = cache[key];
  if (entry) {
    // Already known, being looked up, or queued — a queued one comes forward.
    enqueue(template, carId, skinId, name, true);
    void drain();
    return;
  }
  // The disk first, **outside the queue**: a thumbnail that exists shows at
  // once instead of waiting for its turn behind the renders.
  cache[key] = { looking: true };
  lookups.push({ template, carId, skinId, name, key });
  if (!lookupTimer) lookupTimer = setTimeout(flushLookups, LOOKUP_BATCH_MS);
}

/** How long visible cards gather before one lookup asks the disk about all of
 * them: one scroll reveals a row at once, and the observer reports it card by
 * card. */
const LOOKUP_BATCH_MS = 16;
let lookups: Job[] = [];
let lookupTimer: ReturnType<typeof setTimeout> | null = null;

async function flushLookups(): Promise<void> {
  lookupTimer = null;
  const batch = lookups;
  lookups = [];
  // The grid binds one template per density: group by it.
  const byTemplate = new Map<string, Job[]>();
  for (const job of batch) {
    const id = JSON.stringify(job.template);
    byTemplate.set(id, [...(byTemplate.get(id) ?? []), job]);
  }
  for (const jobs of byTemplate.values()) {
    let found: (GridThumb | null)[] = [];
    try {
      found = await gridThumbnails(
        jobs.map((job) => ({ carId: job.carId, skinId: job.skinId })),
        jobs[0].template,
      );
    } catch (e) {
      console.error("vignettes de grille : recherche groupée", e);
    }
    jobs.forEach((job, i) => {
      const known = found[i];
      // Out of the background queue if it was there: answered now, or put
      // back at the front just below.
      dequeue(job.key);
      if (known?.path) {
        cache[job.key] = { url: convertFileSrc(known.path) };
        if (known.stale) onStale(job, known);
      } else if (known?.failed) cache[job.key] = { failed: known.failed };
      else if (known === null) {
        // Answered, with nothing to name: no model to render (see `produce`).
        cache[job.key] = { failed: NO_MODEL };
      } else {
        // Not on disk (or not answered): the render queue takes it, ahead of
        // what is not visible.
        delete cache[job.key];
        enqueue(job.template, job.carId, job.skinId, job.name, true);
      }
    });
  }
  void drain();
}

/** A card shows an older engine's image (GRILLE§6.5): redone if the user
 * already said so, remembered for the question otherwise. A protected car's
 * stays — only the game can redo it. */
function onStale(job: Job, known: GridThumb): void {
  if (known.fromGame) return;
  if (staleRedoAccepted()) requeue(job);
  else noteStale(job);
}

/** Puts back in the queue a car whose card keeps showing its current image
 * meanwhile — unlike `enqueue`, which leaves alone what is already shown. */
function requeue(job: Job): void {
  if (queue.some((queued) => queued.key === job.key)) return;
  beginBatch();
  queue.push(job);
  progress.total += 1;
}

/** The user's yes to the question of GRILLE§6.5: every older engine's image met
 * so far is redone, and those met from now on too. */
export function regenerateStaleThumbs(): void {
  for (const job of acceptStaleRedo<Job>()) requeue(job);
  void drain();
}

/**
 * Met en file tout ce qui reste, derrière ce qui est visible (GRILLE§5.4).
 *
 * Sans cette seconde moitié, la génération ne produirait que ce qu'on a
 * regardé, et le décompte de la tâche de fond n'aurait pas de dénominateur : la
 * file se viderait à chaque arrêt du défilement. C'est elle qui fait de la
 * génération un travail qui finit.
 */
export function enqueueGridThumbs(
  template: GridTemplate,
  cars: { id: string; skin: string | null; name: string }[],
): void {
  if (!gridThumbsOn()) return;
  void enqueueMissing(template, cars);
}

/** How many cars one background lookup asks the disk about. */
const BACKGROUND_LOOKUP_BATCH = 100;

/**
 * The disk first, in batches, and only what it lacks goes to the queue.
 *
 * Queued unchecked, every car of the library went through the render queue at
 * each launch only to find its image there: the task said "generating
 * thumbnails" for several seconds and reported four hundred of them, with
 * nothing rendered (reported). Known images and known failures now fill the
 * cache straight away and never start the task.
 */
async function enqueueMissing(
  template: GridTemplate,
  cars: { id: string; skin: string | null; name: string }[],
): Promise<void> {
  const unknown = cars.filter((car) => !cache[keyOf(template, car.id, car.skin)]);
  for (let start = 0; start < unknown.length; start += BACKGROUND_LOOKUP_BATCH) {
    const chunk = unknown.slice(start, start + BACKGROUND_LOOKUP_BATCH);
    let found: (GridThumb | null)[] = [];
    try {
      found = await gridThumbnails(
        chunk.map((car) => ({ carId: car.id, skinId: car.skin })),
        template,
      );
    } catch (e) {
      console.error("vignettes de grille : recherche de fond", e);
    }
    chunk.forEach((car, i) => {
      const key = keyOf(template, car.id, car.skin);
      // A card that came into view meanwhile has asked the disk itself.
      if (cache[key]) return;
      const known = found[i];
      const job = { template, carId: car.id, skinId: car.skin, name: car.name, key };
      if (known?.path) {
        cache[key] = { url: convertFileSrc(known.path) };
        if (known.stale) onStale(job, known);
      } else if (known?.failed) {
        cache[key] = { failed: known.failed };
      } else if (known) {
        enqueue(template, car.id, car.skin, car.name, false);
      } else if (known === null) {
        // Answered, with nothing to name: no model to render (see `produce`).
        cache[key] = { failed: NO_MODEL };
      }
    });
    void drain();
  }
}

/**
 * Refait la vignette d'une seule voiture, quel que soit son état.
 *
 * **Le cas qui l'a rendue nécessaire n'est pas celui qu'on croit.** Ce n'est
 * pas un mod modifié — celui-là change son empreinte et se régénère tout seul —
 * mais un rendu **abîmé sans que le mod y soit pour rien** : contexte WebGL
 * perdu, textures qui n'arrivent pas jusqu'à la page. Rien ne distingue une
 * telle image d'une bonne une fois écrite, et la clé de cache, elle, est
 * parfaitement valide : sans cette porte, l'image reste à l'écran pour
 * toujours. Le contrôle de plausibilité ci-dessous en attrape une partie, pas
 * toutes — d'où un bouton, en plus.
 */
export async function regenerateGridThumb(
  template: GridTemplate,
  carId: string,
  skinId: string | null,
  name?: string,
): Promise<void> {
  const known = await gridThumbnail(carId, skinId, template);
  await forgetGridThumbnail(known.stem);
  const key = keyOf(template, carId, skinId);
  delete cache[key];
  dequeue(key);
  // Forced: the disk may still answer with an older engine's image (GRILLE§6.5),
  // which a plain job would show again instead of redoing — "Regenerate" did
  // nothing on such a car (reported on `vrc_erc_1999_fortix`).
  beginBatch();
  cache[key] = { pending: true };
  queue.unshift({ template, carId, skinId, name: name ?? carId, key, force: true });
  progress.total += 1;
  void drain();
}

async function drain(): Promise<void> {
  if (running || pauses.size > 0) return;
  running = true;
  progress.running = true;
  // Les réglages enregistrés avant la première vignette : produire trois cents
  // images sur les valeurs par défaut pour découvrir ensuite que l'utilisateur
  // en avait d'autres serait cinq minutes de travail à refaire.
  await gridThumbsReady();
  try {
    let job = queue.shift();
    while (job && pauses.size === 0) {
      progress.current = job.name;
      try {
        cache[job.key] = await produce(job);
      } catch (e) {
        // Une vignette manquante n'est pas une panne : la carte garde la
        // `preview.png` du mod, qui est exactement le comportement d'avant.
        // Rien n'est mémorisé — un accident de rendu n'est pas un verdict sur
        // le mod, la voiture repassera normalement à la prochaine demande.
        console.error("vignette de grille", job.carId, e);
        delete cache[job.key];
        progress.total -= 1;
      }
      // **Une respiration entre deux voitures.** Le rendu et l'écriture du PNG
      // se font sur le fil principal ; enchaîner sans rendre la main laisse
      // l'interface hachée même quand la conversion, elle, est bornée. Un
      // soixantième de seconde suffit à laisser passer une image.
      await new Promise((resolve) => setTimeout(resolve, 16));
      job = queue.shift();
    }
  } finally {
    running = false;
    progress.current = null;
    // **Suspendue n'est pas terminée**, et la nuance se voyait à l'écran :
    // sortir de la boucle sur une pause laisse la file pleine, si bien que le
    // rapport de fin annonçait « 148 vignettes générées » pendant que cent
    // soixante attendaient encore. Le lot reste donc « en cours » tant qu'il
    // reste du travail — la tâche de fond dit alors pourquoi il n'avance pas —
    // et le rapport n'arrive que la file vide.
    //
    // Le rapport, lui, reste affiché y compris après une annulation : le GRILLE§8.3
    // veut « 148 vignettes générées, reprendre plus tard » plutôt qu'une
    // disparition silencieuse.
    const remaining = queue.length > 0;
    progress.running = remaining;
    progress.finished = !remaining && (progress.done > 0 || progress.failed > 0);
  }
}

async function produce(job: Job): Promise<Entry> {
  const template = job.template;
  // Le disque d'abord, toujours : quelques `stat` contre une conversion. C'est
  // aussi ce qui répond « déjà essayé, impossible » sans reparser un KN5 de
  // quatorze mégaoctets à chaque lancement (GRILLE§7).
  let known: GridThumb;
  try {
    known = await gridThumbnail(job.carId, job.skinId, template);
  } catch (e) {
    // No model to name the entry after (`errors.previewModelNotFound`): a
    // verdict, not an accident. Left to the generic catch, the cache was
    // emptied, the card asked again, and failed again — a thumbnail flickering
    // for ever on `vrc_arc_auriel90_bop`, whose models belong to a car that is
    // not installed (SESSION§2.5).
    const reason = typeof e === "string" ? e : String(e);
    if (!reason.startsWith("errors.preview")) throw e;
    progress.failed += 1;
    return { failed: reason };
  }
  // An older engine's image is redone only on the user's word, and a
  // protected car's never by Pit Box: it would fail and lose the image the
  // game made (GRILLE§6.5).
  if (known.path && (!known.stale || known.fromGame || !(job.force || staleRedoAccepted()))) {
    if (known.stale && !known.fromGame) noteStale(job);
    progress.done += 1;
    return { url: convertFileSrc(known.path) };
  }
  if (known.failed) {
    progress.failed += 1;
    return { failed: known.failed };
  }

  try {
    return await withScratch(() => convert(job, known.stem, template));
  } catch (e) {
    const reason = typeof e === "string" ? e : String(e);
    // Une voiture chiffrée ne rendra **jamais** : on le note à côté de l'image
    // qu'on n'a pas pu produire, avec l'empreinte du mod dans le nom, donc la
    // tentative se refera d'elle-même le jour où le mod change (GRILLE§7).
    if (reason.startsWith("errors.preview")) {
      await markGridThumbnailFailed(known.stem, reason).catch((err) =>
        console.error("échec de vignette non mémorisé", job.carId, err),
      );
      progress.failed += 1;
      return { failed: reason };
    }
    throw e;
  }
}

/** Convertir, rendre, ranger, jeter — la séquence du GRILLE§5.3, sous le verrou du
 * brouillon. */
async function convert(job: Job, stem: string, template: GridTemplate): Promise<Entry> {
  const url = await prepareGridModel(job.carId, job.skinId);
  try {
    const png = await renderThumbnail(url, template);
    if (!png) throw new Error("rendu vide");
    const bytes = new Uint8Array(await png.arrayBuffer());
    const path = await saveGridThumbnail(stem, bytes);
    progress.done += 1;
    // Affichée depuis le disque et non depuis le blob mémoire : c'est le même
    // fichier que toutes les visites suivantes serviront, autant qu'il soit à
    // l'écran tout de suite pour qu'un défaut se voie maintenant.
    return { url: freshFileUrl(path) };
  } finally {
    // Le modèle part **quoi qu'il arrive** : vingt mégaoctets laissés derrière
    // un rendu raté, et le disque grossit d'une voiture ratée à l'autre.
    await releaseGridModel().catch((e) => console.error("brouillon de vignette non jeté", e));
  }
}

// --- L'aperçu de l'écran de réglages (GRILLE§6.2) ---------------------------------

/** Une voiture chargée une fois et gardée, pour être redessinée à chaque
 * mouvement de curseur. */
export interface StudioCar {
  id: string;
  name: string;
  model: ThreeModule.Group;
}

export interface GridStudio {
  /** Convertit et garde une voiture. `null` si elle ne rend pas — une voiture
   * protégée dans l'échantillon ne doit pas vider l'aperçu. */
  load(carId: string, skinId: string | null, name: string): Promise<StudioCar | null>;
  /** Redessine une voiture au gabarit donné et rend une URL d'image. Synchrone
   * côté GPU : c'est ce qui permet de suivre un curseur. */
  draw(car: StudioCar, template: GridTemplate): string;
  /** Monte ce que ce gabarit demande et que `draw` ne peut pas charger lui-même
   * — le miroir, dont l'import est asynchrone. À appeler avant de dessiner un
   * gabarit qu'on n'a pas encore dessiné. */
  prepare(template: GridTemplate): Promise<void>;
  dispose(): void;
}

/**
 * Monte le banc de l'aperçu de réglages : **six voitures gardées en mémoire**,
 * redessinées à chaque mouvement de curseur.
 *
 * C'est la décision structurante du GRILLE§6.2. Régler l'angle sur une seule voiture
 * conduit à l'optimiser pour elle et à massacrer les autres : on édite un
 * catalogue, l'aperçu doit être un catalogue. Et garder les modèles chargés est
 * ce qui rend le geste possible — reconvertir six voitures à chaque pixel de
 * curseur prendrait six secondes par image.
 *
 * Son propre contexte WebGL, plus petit : voir l'en-tête de `render.ts`.
 */
export async function createGridStudio(width: number, height: number): Promise<GridStudio> {
  const rig = await createRig(width, height);
  const held: ThreeModule.Group[] = [];
  return {
    async load(carId, skinId, name) {
      try {
        return await withScratch(async () => {
          const url = await prepareGridModel(carId, skinId);
          try {
            const model = await rig.load(url);
            applyGlassRules(model);
            held.push(model);
            return { id: carId, name, model };
          } finally {
            await releaseGridModel().catch(() => undefined);
          }
        });
      } catch (e) {
        console.error("aperçu de gabarit", carId, e);
        return null;
      }
    },
    draw(car, template) {
      rig.scene.add(car.model);
      try {
        return drawGraded(rig, car.model, template).toDataURL("image/png");
      } finally {
        rig.scene.remove(car.model);
      }
    },
    async prepare(template) {
      // Le miroir se monte hors du dessin : `draw` est synchrone — c'est ce qui
      // lui permet de suivre un curseur — et un `import()` ne l'est pas.
      if (template.reflection > 0 && template.floor > 0) await ensureMirror(rig);
    },
    dispose() {
      for (const model of held) disposeModel(model);
      held.length = 0;
      disposeRig(rig);
    },
  };
}
