import { describe, expect, it } from "vitest";
import { whyLine } from "./classWhy";

const LABELS: Record<string, string> = {
  "carType.race": "Race car",
  "classTab.since": "from {year}",
  "classWhy.forced": "Chosen by hand",
  "classWhy.none": "No proof",
  "classWhy.kunos": "Kunos car",
  "classWhy.deduced": "To confirm",
  "classWhy.tag": "Tag {tag}{guards}",
  "classWhy.file": "Class field {value}",
  "classWhy.name": "“{word}” in the name{guards}",
};
const t = (key: string, params?: Record<string, string | number>) =>
  Object.entries(params ?? {}).reduce((s, [k, v]) => s.replaceAll(`{${k}}`, String(v)), LABELS[key] ?? key);
const names = { family: (id: string) => id, cls: (id: string) => id };

describe("whyLine", () => {
  it("says a hand-picked class before anything else", () => {
    expect(whyLine({ forced: true, classId: "gt3", why: null }, t, names)).toBe("Chosen by hand");
  });

  it("says no proof for a car with no class", () => {
    expect(whyLine({ forced: false, classId: null, why: null }, t, names)).toBe("No proof");
  });

  it("waits while the proof is being read", () => {
    expect(whyLine({ forced: false, classId: "gt3", why: null }, t, names)).toBeNull();
  });

  it("says the tag with the guard that played", () => {
    const why = { kind: "tag" as const, value: "gt2", proof: { alias: "gt2", since: 2011, type: "race" as const } };
    expect(whyLine({ forced: false, classId: "gte", why }, t, names)).toBe("Tag gt2 (race car, from 2011)");
  });

  it("says a deduced class is to be confirmed", () => {
    expect(whyLine({ forced: false, classId: "road_sports", why: { kind: "deduced", value: "250" } }, t, names)).toBe(
      "To confirm",
    );
  });

  it("says a word of the name, a Kunos car and the class of the file", () => {
    const word = { kind: "name_word" as const, value: "GT1", proof: { alias: "gt1", type: "race" as const } };
    expect(whyLine({ forced: false, classId: "gt1", why: word }, t, names)).toBe("“GT1” in the name (race car)");
    expect(whyLine({ forced: false, classId: "x", why: { kind: "kunos", value: "ks_a" } }, t, names)).toBe("Kunos car");
    expect(whyLine({ forced: false, classId: "x", why: { kind: "file_class", value: "f1" } }, t, names)).toBe("Class field f1");
  });
});
