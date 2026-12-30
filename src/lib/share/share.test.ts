import { describe, expect, it } from "vitest";
import { exportFileName, isWebAddress, requiredMods, type Manifest } from "./share";

describe("exportFileName", () => {
  it("keeps the name and drops what Windows refuses in a file name", () => {
    expect(exportFileName("F1 1991: Senna/Prost?", "pitbox")).toBe("F1 1991 SennaProst.pitbox");
  });
  it("never proposes an empty name", () => {
    expect(exportFileName(" ?* ", "zip")).toBe("Pit Box.zip");
  });
});

describe("requiredMods", () => {
  it("counts each car and track once across the items", () => {
    const item = (cars: string[], tracks: string[]) => ({
      kind: "championship" as const,
      id: "x",
      name: "x",
      version: 1,
      path: "items/x/",
      requires: { cars: cars.map((id) => ({ id })), tracks: tracks.map((id) => ({ id, layout: null })) },
    });
    const manifest: Manifest = {
      format: 1,
      app_version: "1",
      exported_at: "",
      items: [item(["a", "b"], ["spa"]), item(["a"], ["spa", "monza"]), { ...item([], []), requires: {} }],
    };
    expect(requiredMods(manifest)).toEqual({ cars: 2, tracks: 2, carried: 0 });
  });
  it("leaves out the mods the file carries, and counts them apart", () => {
    const manifest: Manifest = {
      format: 1,
      app_version: "1",
      exported_at: "",
      items: [
        {
          kind: "grid",
          id: "g",
          name: "g",
          version: 1,
          path: "items/grid-g/",
          requires: { cars: [{ id: "a" }, { id: "b" }] },
        },
        { kind: "car", id: "a", name: "A", version: 1, path: "items/car-a/", requires: {} },
      ],
    };
    expect(requiredMods(manifest)).toEqual({ cars: 1, tracks: 0, carried: 1 });
  });
});

describe("isWebAddress", () => {
  it("takes a web page and nothing that could run something", () => {
    expect(isWebAddress(" https://example.org/a ")).toBe(true);
    for (const bad of ["example.org", "javascript:alert(1)", "file:///c:/x", "https://"]) {
      expect(isWebAddress(bad), bad).toBe(false);
    }
  });
});
