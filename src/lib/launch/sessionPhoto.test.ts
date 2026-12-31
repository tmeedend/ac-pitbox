import { describe, expect, it } from "vitest";
import { drivenSkin, sessionCarPhoto } from "./sessionPhoto";

describe("drivenSkin", () => {
  const skins = [{ id: "8_larini" }, { id: "7_nannini" }, { id: "white" }];

  it("keeps the livery picked, then the one kept for the car, then the first", () => {
    expect(drivenSkin(skins, "white", "7_nannini")?.id).toBe("white");
    expect(drivenSkin(skins, null, "7_nannini")?.id).toBe("7_nannini");
    expect(drivenSkin(skins, null, null)?.id).toBe("8_larini");
  });

  it("replaces a livery the car no longer has", () => {
    expect(drivenSkin(skins, "gone", null)?.id).toBe("8_larini");
  });

  it("gives none for a car without liveries", () => {
    expect(drivenSkin([], "white", null)).toBeNull();
  });
});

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
