// What an imported file says of a music it could not carry (§16.10): a hint
// — its kind, name, title and artist, tracks, Steam soundtrack, the link its
// owner gave. Never played: it helps the person find the same music. Pure,
// for Vitest.
import { webSearchUrl } from "$lib/webSearch";

/** Must stay aligned with `music::hint::MusicHint`. */
export interface MusicHint {
  kind: "folder" | "file";
  name: string;
  title: string | null;
  artist: string | null;
  album: string | null;
  tracks: number | null;
  steam: string | null;
  link: string | null;
}

/** What a person reads of it: the title and artist of a track, the album of
 * a folder, else its name. */
export function hintTitle(h: MusicHint): string {
  const main = h.kind === "file" ? (h.title ?? h.name) : (h.steam ?? h.album ?? h.name);
  return h.artist ? `${main} — ${h.artist}` : main;
}

/** What a search looks for: the words that name the music, not the file. */
export function searchQuery(h: MusicHint): string {
  if (h.steam) return `${h.steam} soundtrack`;
  return hintTitle(h).replace(" — ", " ");
}

export interface SearchLink {
  service: "youtube" | "youtube_music" | "spotify" | "web";
  url: string;
}

/** Searches on the services where one listens to music. Pages opened in the
 * browser: no API, nothing read or played by Pit Box. */
export function searchLinks(h: MusicHint): SearchLink[] {
  const q = encodeURIComponent(searchQuery(h));
  return [
    { service: "youtube", url: `https://www.youtube.com/results?search_query=${q}` },
    { service: "youtube_music", url: `https://music.youtube.com/search?q=${q}` },
    { service: "spotify", url: `https://open.spotify.com/search/${q}` },
    { service: "web", url: webSearchUrl(searchQuery(h)) },
  ];
}

/** An owner's link, shown by its site: `https` only, the host as the button
 * says it — a link from someone else cannot pass for another site. `null`
 * for anything else. */
export function safeLink(raw: string | null | undefined): { url: string; host: string } | null {
  if (!raw) return null;
  try {
    const u = new URL(raw.trim());
    if (u.protocol !== "https:" || !u.hostname.includes(".")) return null;
    return { url: u.toString(), host: u.hostname.replace(/^www\./, "") };
  } catch {
    return null;
  }
}

/** The Steam soundtrack of this machine the hint names, by its store name:
 * the same everywhere, so it is picked in one click. */
export function steamMatch<T extends { name: string }>(h: MusicHint, soundtracks: T[]): T | undefined {
  if (!h.steam) return undefined;
  const want = h.steam.trim().toLowerCase();
  return soundtracks.find((s) => s.name.trim().toLowerCase() === want);
}
