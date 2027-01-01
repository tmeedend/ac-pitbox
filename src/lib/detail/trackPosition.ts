// Where a track is (§6.5): the bridge to its commands, and the pure helpers
// of the editor — reading pasted coordinates, naming a place found.
import { invoke } from "@tauri-apps/api/core";

export type CoordSource = "csp" | "cm" | "geotags" | "user";

export interface TrackPosition {
  /** `null`: no source knows — no real weather, no sunrise. */
  latitude: number | null;
  longitude: number | null;
  source: CoordSource | null;
  /** The place shown: the one the user picked, else the files' town. */
  place: string | null;
  /** The town the track's files name: where the place search starts. */
  search_from: string | null;
}

export interface UserPosition {
  latitude: number;
  longitude: number;
  place: string | null;
}

export interface PlaceFound {
  name: string;
  region: string | null;
  country: string | null;
  latitude: number;
  longitude: number;
}

export function trackPosition(trackId: string, layout: string | null): Promise<TrackPosition> {
  return invoke<TrackPosition>("track_position", { trackId, layout });
}

/** `null` takes the position back: the track returns to its files. */
export function setTrackPosition(trackId: string, position: UserPosition | null): Promise<void> {
  return invoke("set_track_position", { trackId, position });
}

export function searchPlaces(query: string, language: string): Promise<PlaceFound[]> {
  return invoke<PlaceFound[]>("search_places", { query, language });
}

/** The weather failed because the track has no known position: the screen
 * then offers to place it (§6.5). */
export function isNoPosition(e: unknown): boolean {
  return e === "errors.realWeatherNoPosition";
}

/** What a place is saved as, and shown: its name and country. The region only
 * tells homonyms apart in the list. */
export function placeName(p: PlaceFound): string {
  return [p.name, p.country].filter(Boolean).join(", ");
}

/** The same place on OpenStreetMap, to check where the point falls. */
export function mapUrl(latitude: number, longitude: number): string {
  const lat = latitude.toFixed(5);
  const lon = longitude.toFixed(5);
  return `https://www.openstreetmap.org/?mlat=${lat}&mlon=${lon}#map=13/${lat}/${lon}`;
}

/** The side of a map tile, in pixels. */
export const TILE = 256;
/** Where on Earth, not the track itself: the country among its neighbours.
 * One step further, the tiles lose the borders. */
export const MAP_ZOOM = 4;

/** A tile as a file on this disk; `null` when there is no map to show. */
export function mapTile(zoom: number, x: number, y: number): Promise<string | null> {
  return invoke<string | null>("track_map_tile", { zoom, x, y });
}

/** The tiles a map of `width` × `height` centred on a point needs, each with
 * its place from that point (Web Mercator, as every OpenStreetMap tile). */
export function mapTiles(
  latitude: number,
  longitude: number,
  zoom: number,
  width: number,
  height: number,
): { x: number; y: number; left: number; top: number }[] {
  const count = 2 ** zoom;
  const px = ((longitude + 180) / 360) * count * TILE;
  const py = ((1 - Math.asinh(Math.tan((latitude * Math.PI) / 180)) / Math.PI) / 2) * count * TILE;
  const first = (at: number, size: number) => Math.floor((at - size / 2) / TILE);
  const last = (at: number, size: number) => Math.ceil((at + size / 2) / TILE) - 1;
  const tiles = [];
  for (let y = Math.max(0, first(py, height)); y <= Math.min(count - 1, last(py, height)); y++) {
    for (let x = first(px, width); x <= last(px, width); x++) {
      // Past the 180th meridian, the map goes on from the other side.
      tiles.push({ x: (x + count) % count, y, left: Math.round(x * TILE - px), top: Math.round(y * TILE - py) });
    }
  }
  return tiles;
}

/** One coordinate in degrees, minutes and seconds (`42°37'36.4"N`), as Google
 * Maps shows a point, or `null`. */
function dms(text: string): number | null {
  const m = /^(\d+(?:\.\d+)?)°\s*(?:(\d+(?:\.\d+)?)['′]\s*)?(?:(\d+(?:\.\d+)?)["″]\s*)?([NSEW])$/i.exec(text.trim());
  if (!m) return null;
  const value = Number(m[1]) + Number(m[2] ?? 0) / 60 + Number(m[3] ?? 0) / 3600;
  return /[SW]/i.test(m[4]) ? -value : value;
}

/**
 * Coordinates pasted by hand, as the map services give them: decimal degrees
 * (`42.62678, 9.42038` — Google Maps' right click, OpenStreetMap), with a
 * decimal comma (`42,62678; 9,42038`), or in degrees, minutes and seconds.
 * `null` for anything else, or out of range: never a guess.
 */
export function parseCoordinates(text: string): { latitude: number; longitude: number } | null {
  const s = text.trim();
  const pair = (lat: number, lon: number) =>
    Number.isFinite(lat) && Number.isFinite(lon) && Math.abs(lat) <= 90 && Math.abs(lon) <= 180
      ? { latitude: lat, longitude: lon }
      : null;
  const dot = /^(-?\d+(?:\.\d+)?)\s*[,;\s]\s*(-?\d+(?:\.\d+)?)$/.exec(s);
  if (dot) return pair(Number(dot[1]), Number(dot[2]));
  const comma = /^(-?\d+(?:,\d+)?)\s*[;\s]\s*(-?\d+(?:,\d+)?)$/.exec(s);
  if (comma) return pair(Number(comma[1].replace(",", ".")), Number(comma[2].replace(",", ".")));
  const halves = /^(.+?[NS])[\s,;]+(.+?[EW])$/i.exec(s);
  if (halves) {
    const lat = dms(halves[1]);
    const lon = dms(halves[2]);
    if (lat !== null && lon !== null) return pair(lat, lon);
  }
  return null;
}
