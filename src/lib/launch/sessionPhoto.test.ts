import { describe, expect, it } from "vitest";
import { sessionCarPhoto } from "./sessionPhoto";

const stored = "cars/a/v1.01/skins/red/preview.jpg";
const mod = "cars/a/v1.02/skins/blue/preview.jpg";

describe("the session car's photo", () => {
  it("follows the livery into the installed version after an update", () => {
    const red = "cars/a/v1.02/skins/red/preview.jpg";
    expect(sessionCarPhoto({ skins: [{ id: "red", preview: red }], mod }, "red", stored)).toBe(red);
  });

  it("falls back on the mod's picture when the livery has none or is gone", () => {
    expect(sessionCarPhoto({ skins: [{ id: "red", preview: null }], mod }, "red", stored), "no photo").toBe(mod);
    expect(sessionCarPhoto({ skins: [], mod }, "red", stored), "livery gone").toBe(mod);
    expect(sessionCarPhoto({ skins: [], mod }, null, stored), "no livery picked").toBe(mod);
  });

  it("keeps the stored path only until the car is read", () => {
    expect(sessionCarPhoto(null, "red", stored)).toBe(stored);
    expect(sessionCarPhoto({ skins: [], mod: null }, "red", stored)).toBeNull();
  });
});
