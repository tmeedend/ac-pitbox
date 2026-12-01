import { describe, expect, it } from "vitest";
import { mapUrl, parseCoordinates, placeName } from "./trackPosition";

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
