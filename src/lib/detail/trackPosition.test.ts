import { describe, expect, it } from "vitest";
import { mapTiles, mapUrl, parseCoordinates, placeName } from "./trackPosition";

// §6.5: coordinates pasted from a map service read as they are given, and
// anything else is refused rather than guessed.
describe("parseCoordinates", () => {
  it("reads decimal degrees as Google Maps and OpenStreetMap give them", () => {
    expect(parseCoordinates("42.62678, 9.42038")).toEqual({ latitude: 42.62678, longitude: 9.42038 });
    expect(parseCoordinates(" -33.4489 -70.6693 ")).toEqual({ latitude: -33.4489, longitude: -70.6693 });
  });
  it("reads a decimal comma", () => {
    expect(parseCoordinates("42,62678; 9,42038")).toEqual({ latitude: 42.62678, longitude: 9.42038 });
  });
  it("reads degrees, minutes and seconds", () => {
    const p = parseCoordinates(`42°37'36.4"N 9°25'13.4"E`);
    expect(p?.latitude).toBeCloseTo(42.62678, 4);
    expect(p?.longitude).toBeCloseTo(9.42039, 4);
    expect(parseCoordinates(`33°26'56"S 70°40'9"W`)?.longitude).toBeCloseTo(-70.6692, 3);
  });
  it("refuses what is out of range or not coordinates", () => {
    expect(parseCoordinates("95, 9")).toBeNull();
    expect(parseCoordinates("Biguglia")).toBeNull();
    expect(parseCoordinates("42.6")).toBeNull();
    expect(parseCoordinates("")).toBeNull();
  });
});

describe("placeName", () => {
  it("names a place by its town and country, without its region", () => {
    expect(placeName({ name: "Biguglia", region: "Corse", country: "France", latitude: 0, longitude: 0 })).toBe(
      "Biguglia, France",
    );
    expect(placeName({ name: "Nowhere", region: null, country: null, latitude: 0, longitude: 0 })).toBe("Nowhere");
  });
});

describe("mapUrl", () => {
  it("puts a marker on OpenStreetMap", () => {
    expect(mapUrl(42.62678, 9.42038)).toBe(
      "https://www.openstreetmap.org/?mlat=42.62678&mlon=9.42038#map=13/42.62678/9.42038",
    );
  });
});

// §6.5: the small map is made of OpenStreetMap's tiles, laid around the track.
describe("mapTiles", () => {
  it("covers the frame around the point", () => {
    // Spa: tile 12/2115/1381 holds the point, checked on its picture.
    const tiles = mapTiles(50.4372, 5.9714, 12, 200, 112);
    expect(tiles.some((m) => m.x === 2115 && m.y === 1381 && m.left <= 0 && m.left + 256 > 0 && m.top <= 0 && m.top + 256 > 0)).toBe(true);
    expect(Math.min(...tiles.map((m) => m.left))).toBeLessThanOrEqual(-100);
    expect(Math.max(...tiles.map((m) => m.left + 256))).toBeGreaterThanOrEqual(100);
    expect(Math.min(...tiles.map((m) => m.top))).toBeLessThanOrEqual(-56);
    expect(Math.max(...tiles.map((m) => m.top + 256))).toBeGreaterThanOrEqual(56);
    expect(tiles.length).toBeLessThanOrEqual(4);
  });
  it("goes on past the 180th meridian, and never asks for a tile off the map", () => {
    const tiles = mapTiles(85, -179.99, 2, 200, 112);
    expect(tiles.map((m) => m.x)).toContain(3);
    expect(tiles.every((m) => m.y >= 0 && m.y < 4 && m.x >= 0 && m.x < 4)).toBe(true);
  });
});
