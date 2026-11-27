// A YouTube address as a music source (§16.11) — pure, no Svelte, no i18n.
//
// A source of `music.json` is a path, or the address of a YouTube video or
// playlist stored in the very same place. Everything Pit Box needs to play it
// travels in the address itself, so it survives an export like any text:
// - `v=` the video, `list=` the playlist (both: the video, then the list);
// - `t=` where to start — YouTube's own parameter, so the address opened in a
//   browser starts at the same place;
// - `end=` where to stop: Pit Box's own, which a browser ignores.
//
// Everything loops, as a single file does in the engine: a video, or the part
// of it between `t=` and `end=`, starts over; a playlist starts again from
// its first video. That is how one chapter of a long video plays in a loop:
// the player exposes no chapters, only times.

/** Hosts of a YouTube address, `https` only — the same list as
 * `music::youtube::HOSTS` on the Rust side, which decides who plays it. */
const HOSTS = ["youtube.com", "www.youtube.com", "m.youtube.com", "music.youtube.com", "youtu.be"];

export interface YoutubeSource {
  video: string | null;
  list: string | null;
  /** Seconds. */
  start: number | null;
  end: number | null;
}

/** Whether a source is a YouTube address rather than a path. */
export function isYoutube(source: string | null | undefined): boolean {
  if (!source) return false;
  try {
    const u = new URL(source);
    return u.protocol === "https:" && HOSTS.includes(u.hostname.toLowerCase());
  } catch {
    return false;
  }
}

const ID = /^[\w-]{6,}$/;

/** What a YouTube address plays; `null` when it is none, or names neither a
 * video nor a playlist. Accepts what one copies from a browser: `watch?v=`,
 * `youtu.be/<id>`, `/shorts/`, `/embed/`, `/live/`, `playlist?list=`. */
export function parseYoutube(address: string): YoutubeSource | null {
  const trimmed = address.trim();
  if (!isYoutube(trimmed)) return null;
  const u = new URL(trimmed);
  let video = u.searchParams.get("v");
  if (!video && u.hostname.toLowerCase() === "youtu.be") video = u.pathname.slice(1).split("/")[0] || null;
  const path = u.pathname.match(/^\/(shorts|embed|live)\/([^/]+)/);
  if (!video && path) video = path[2];
  if (video && !ID.test(video)) video = null;
  let list = u.searchParams.get("list");
  if (list && !ID.test(list)) list = null;
  if (!video && !list) return null;
  const start = parseTime(u.searchParams.get("t") ?? u.searchParams.get("start") ?? "");
  const end = parseTime(u.searchParams.get("end") ?? "");
  return {
    video,
    list,
    start: start || null,
    end: end != null && (start == null || end > start) ? end : null,
  };
}

/** The address a source is stored under: one form whatever was pasted, so
 * the same music is the same source (the engine compares them as text). */
export function youtubeAddress(s: YoutubeSource): string {
  const params = new URLSearchParams();
  if (s.video) params.set("v", s.video);
  if (s.list) params.set("list", s.list);
  if (s.video && s.start) params.set("t", String(s.start));
  if (s.video && s.end) params.set("end", String(s.end));
  const page = s.video ? "watch" : "playlist";
  return `https://www.youtube.com/${page}?${params.toString()}`;
}

/** Seconds from what a person types or YouTube writes: `754`, `754s`,
 * `12m34s`, `1h2m3s`, `12:34`, `1:02:03`. `null` for anything else. */
export function parseTime(text: string): number | null {
  const s = text.trim().toLowerCase();
  if (!s) return null;
  if (/^\d+s?$/.test(s)) return parseInt(s, 10);
  const units = s.match(/^(?:(\d+)h)?(?:(\d+)m)?(?:(\d+)s)?$/);
  if (units && (units[1] || units[2] || units[3])) {
    return (+(units[1] ?? 0)) * 3600 + (+(units[2] ?? 0)) * 60 + +(units[3] ?? 0);
  }
  const clock = s.match(/^(?:(\d+):)?(\d{1,2}):(\d{2})$/);
  if (clock && +clock[3] < 60 && (!clock[1] || +clock[2] < 60)) {
    return (+(clock[1] ?? 0)) * 3600 + +clock[2] * 60 + +clock[3];
  }
  return null;
}

/** `754` → `12:34`, `3723` → `1:02:03`. */
export function formatTime(seconds: number): string {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const sec = Math.floor(seconds % 60);
  const pad = (n: number) => String(n).padStart(2, "0");
  return h ? `${h}:${pad(m)}:${pad(sec)}` : `${m}:${pad(sec)}`;
}
