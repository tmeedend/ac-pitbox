// The YouTube player of the music (§16.11, `docs/youtube-music-research.md`).
//
// **It decides nothing.** The engine decides when a YouTube source plays, by
// the very rules of a folder — mode, Big Picture, window, preview, session,
// the delay of a sheet — and says so in `music:external`: play this address,
// fade out, the volume changed. This module only obeys, with the fades the
// engine asked for, so the two hand over as one crossfade.
//
// **The player is always visible while it plays** — YouTube's terms: the
// embedded player, at least 200×200, never hidden. It lives in the toast
// (`YoutubeToast.svelte`), which shows exactly while a source is active and
// hands its element over here (`attachHost`). Stopped, the player is
// destroyed — the toast goes — and its place is kept to resume it.
//
// Pitfalls paid during the trial, each handled below:
// - `getVolume()` answers late: the volume is the one asked for, kept here;
// - a "Mix" playlist (`list=RD…`) generated for each viewer starts elsewhere
//   than the video of the address: the video is loaded first;
// - a video whose owner refuses the embed (error 101/150) is skipped, inside
//   a playlist; alone, it is said in the toast.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { parseYoutube, type YoutubeSource } from "./youtube";

/** Mirrors `music::engine::External`. */
type External =
  | { kind: "play"; url: string; fade_ms: number; volume: number }
  | { kind: "stop"; fade_ms: number }
  | { kind: "volume"; volume: number };

// Minimal typing of the IFrame Player API: what this module uses.
interface Player {
  playVideo(): void;
  pauseVideo(): void;
  nextVideo(): void;
  seekTo(seconds: number, allowSeekAhead: boolean): void;
  setVolume(volume: number): void;
  setLoop(loop: boolean): void;
  getCurrentTime(): number;
  getPlaylistIndex(): number;
  getVideoData(): { title?: string };
  loadVideoById(o: { videoId: string; startSeconds?: number; endSeconds?: number }): void;
  loadPlaylist(o: { list: string; listType: "playlist"; index?: number; startSeconds?: number }): void;
  destroy(): void;
}
interface Api {
  Player: new (el: HTMLElement, opts: Record<string, unknown>) => Player;
}
type Win = Window & { YT?: Api; onYouTubeIframeAPIReady?: () => void };

const ENDED = 0;
const PLAYING = 1;
/** Owner refused the embed (101, 150), or the video is gone (100). */
const UNPLAYABLE = [100, 101, 150];
/** One fade step: smooth to the ear, few enough messages to the iframe. */
const FADE_STEP_MS = 50;

export const youtube = $state<{
  /** What plays — the toast shows while it is set. */
  active: { url: string; source: YoutubeSource } | null;
  /** The title of the video playing, once the player knows it. */
  title: string;
  /** The video cannot play here (refused by its owner, gone). */
  unavailable: boolean;
}>({ active: null, title: "", unavailable: false });

let player: Player | null = null;
let host: HTMLElement | null = null;
/** The volume asked of the player, 0–100: `getVolume()` answers late. */
let volumeNow = 0;
/** Where the fades go, 0–100. */
let target = 0;
let fadeTimer: ReturnType<typeof setInterval> | null = null;
/** A fade-in waiting for the player to be ready. */
let fadeInMs = 0;
/** Where each address was left, to resume it. */
const resume = new Map<string, { index: number; time: number; inPlaylist: boolean }>();
/** The player plays the playlist itself — not the video of the address
 * before it. It then says "ended" at the end of *every* video, and goes on
 * by itself: that ending must not be taken for the end of the music. */
let inPlaylist = false;

function loadApi(): Promise<Api> {
  const w = window as Win;
  if (w.YT?.Player) return Promise.resolve(w.YT);
  return new Promise((resolve, reject) => {
    const previous = w.onYouTubeIframeAPIReady;
    w.onYouTubeIframeAPIReady = () => {
      previous?.();
      resolve(w.YT!);
    };
    const s = document.createElement("script");
    s.src = "https://www.youtube.com/iframe_api";
    s.onerror = () => reject(new Error("YouTube player API did not load"));
    document.head.appendChild(s);
  });
}

/** Moves the volume to `to` over `ms`, from where it is now; `then` once
 * there. A fade started cancels the one running. */
function fade(to: number, ms: number, then?: () => void): void {
  if (fadeTimer) clearInterval(fadeTimer);
  fadeTimer = null;
  const from = volumeNow;
  const steps = Math.max(1, Math.round(ms / FADE_STEP_MS));
  let step = 0;
  const apply = () => {
    step++;
    volumeNow = Math.round(from + ((to - from) * step) / steps);
    player?.setVolume(volumeNow);
    if (step >= steps) {
      if (fadeTimer) clearInterval(fadeTimer);
      fadeTimer = null;
      then?.();
    }
  };
  if (steps === 1) apply();
  else fadeTimer = setInterval(apply, FADE_STEP_MS);
}

/** Loads what `source` plays into the player, from where it was left. */
function load(url: string, source: YoutubeSource): void {
  if (!player) return;
  const at = resume.get(url);
  const start = at?.time ?? source.start ?? 0;
  inPlaylist = !!source.list && (!!at?.inPlaylist || !source.video);
  if (inPlaylist && source.list) {
    player.loadPlaylist({ list: source.list, listType: "playlist", index: at?.index ?? 0, startSeconds: start });
  } else if (source.video) {
    // The video of the address first, even inside a playlist: a "Mix" is
    // generated for each viewer and would start elsewhere.
    player.loadVideoById({ videoId: source.video, startSeconds: start, endSeconds: source.end ?? undefined });
  }
}

async function create(url: string, source: YoutubeSource): Promise<void> {
  if (!host || player) return;
  let api: Api;
  try {
    api = await loadApi();
  } catch (e) {
    console.warn("music: YouTube player not loaded", e);
    youtube.unavailable = true;
    return;
  }
  // The toast may have closed meanwhile.
  if (!host || player || youtube.active?.url !== url) return;
  const target_ = document.createElement("div");
  host.replaceChildren(target_);
  volumeNow = 0;
  player = new api.Player(target_, {
    width: 356,
    height: 200,
    playerVars: { autoplay: 1, playsinline: 1, origin: window.location.origin, rel: 0 },
    events: {
      onReady: () => {
        player?.setVolume(0);
        load(url, source);
        fade(target, fadeInMs);
      },
      onStateChange: (e: { data: number }) => onState(e.data),
      onError: (e: { data: number }) => onError(e.data),
    },
  });
}

function onState(state: number): void {
  const active = youtube.active;
  if (!player || !active) return;
  if (state === PLAYING) {
    youtube.unavailable = false;
    youtube.title = player.getVideoData()?.title ?? "";
    // A playlist starts over at its end, as a folder does in the engine.
    if (inPlaylist) player.setLoop(true);
  }
  if (state !== ENDED || inPlaylist) return;
  resume.delete(active.url);
  const s = active.source;
  if (s.list) {
    // The video of the address (or its part) is over: the playlist takes
    // over, from its first video.
    inPlaylist = true;
    player.loadPlaylist({ list: s.list, listType: "playlist", index: 0 });
  } else {
    // A video alone, or its part between `t=` and `end=`: in a loop, as a
    // single file plays in the engine.
    load(active.url, s);
  }
}

function onError(code: number): void {
  const active = youtube.active;
  console.warn(`music: YouTube player error ${code} on ${active?.url}`);
  if (!player || !active || !UNPLAYABLE.includes(code)) return;
  if (active.source.list) player.nextVideo();
  else youtube.unavailable = true;
}

/** Remembers where the player is, and destroys it. */
function release(): void {
  if (fadeTimer) clearInterval(fadeTimer);
  fadeTimer = null;
  const active = youtube.active;
  if (player && active) {
    try {
      resume.set(active.url, {
        index: Math.max(0, player.getPlaylistIndex()),
        time: player.getCurrentTime(),
        inPlaylist,
      });
    } catch {
      // A player that never got ready has no place to keep.
    }
  }
  player?.destroy();
  player = null;
}

function play(url: string, fadeMs: number, volume: number): void {
  const source = parseYoutube(url);
  if (!source) {
    console.warn(`music: not a YouTube source the player can read: ${url}`);
    return;
  }
  target = Math.round(volume * 100);
  fadeInMs = fadeMs;
  if (youtube.active?.url === url && player) {
    player.playVideo();
    fade(target, fadeMs);
    return;
  }
  // Another address while one plays: the two halves of a crossfade, one
  // after the other — a single player cannot play both at once.
  if (youtube.active && player) {
    fadeInMs = fadeMs / 2;
    fade(0, fadeMs / 2, () => switchTo(url, source));
    return;
  }
  switchTo(url, source);
}

/** The player starts over on `url`, from where it was left. */
function switchTo(url: string, source: YoutubeSource): void {
  release();
  youtube.title = "";
  youtube.unavailable = false;
  youtube.active = { url, source };
  if (host) void create(url, source);
}

function stop(fadeMs: number): void {
  if (!youtube.active) return;
  const leaving = youtube.active.url;
  fade(0, fadeMs, () => {
    // Something else may have been asked during the fade.
    if (youtube.active?.url !== leaving) return;
    release();
    youtube.active = null;
  });
}

/** The toast's element for the player, or `null` when it goes. */
export function attachHost(el: HTMLElement | null): void {
  host = el;
  // The toast gone while a source is still active (the stack drawn again):
  // its player went with it. Released here, keeping its place, it is made
  // again in the next host.
  if (!el) release();
  const active = youtube.active;
  if (el && active && !player) void create(active.url, active.source);
}

/** The ✕ of the toast: music stops — all of it, files too — until the next
 * change of the music settings or the next start. */
export function closeYoutube(): void {
  release();
  youtube.active = null;
  invoke("music_stop_by_user").catch((e) => console.error("music_stop_by_user", e));
}

/** To call once, from the shell: follows what the engine asks. */
export function startYoutubePlayer(): () => void {
  const un = listen<External>("music:external", (e) => {
    const x = e.payload;
    if (x.kind === "play") play(x.url, x.fade_ms, x.volume);
    else if (x.kind === "stop") stop(x.fade_ms);
    else {
      target = Math.round(x.volume * 100);
      if (!fadeTimer) {
        volumeNow = target;
        player?.setVolume(target);
      }
    }
  });
  return () => {
    void un.then((f) => f());
    release();
  };
}

/** Whether the app's browser profile is signed in to YouTube. */
export function youtubeSignedIn(): Promise<boolean> {
  return invoke<boolean>("music_youtube_signed_in");
}

/** Opens Google's sign-in, or sign-out, in a window of the app; it closes by
 * itself on YouTube, and `onDone` is called then. */
export async function youtubeAccount(signIn: boolean, title: string, onDone: () => void): Promise<() => void> {
  const un = await listen("music:youtube-account", () => onDone());
  try {
    await invoke("music_youtube_account", { signIn, title });
  } catch (e) {
    un();
    throw e;
  }
  return () => void un();
}
