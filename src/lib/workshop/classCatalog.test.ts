import { describe, expect, it } from "vitest";
import { byFamily, periodText, proofLines, type CatalogClass } from "./classCatalog";

const LABELS: Record<string, string> = {
  "carType.race": "Race car",
  "carType.street": "Road car",
  "classTab.since": "from {year}",
  "classTab.until": "until {year}",
  "classTab.minBhp": "{bhp} bhp or more",
  "classTab.proofKunos": "Kunos cars: {ids}",
  "classTab.proofTags": "Tags: {list}{guards}",
  "classTab.proofWords": "In the name: {list}{guards}",
  "classTab.proofFile": "File class: {list}",
  "classTab.proofFamily": "Any tag of {family}",
};
const t = (key: string, params?: Record<string, string | number>) =>
  Object.entries(params ?? {}).reduce((s, [k, v]) => s.replaceAll(`{${k}}`, String(v)), LABELS[key] ?? key);
const names = { family: (id: string) => id, cls: (id: string) => id };

describe("periodText", () => {
  it("writes a closed, an open and an absent period", () => {
    expect(periodText({ id: "a", family: "x", period: { from: 1966, to: 1981 } })).toBe("1966–1981");
    expect(periodText({ id: "a", family: "x", period: { from: 1950 } })).toBe("1950→");
    expect(periodText({ id: "a", family: "x" })).toBe("");
  });
});

describe("proofLines", () => {
  const gt2: CatalogClass = {
    id: "gt2",
    family: "gt",
    car_ids: ["ks_a", "ks_b"],
    tags: [
      { alias: "gt2", since: 2011, until: 2018, type: "race" },
      { alias: "gt2 series", since: 2011, until: 2018, type: "race" },
      { alias: "gt-2" },
    ],
    file_class: ["gt2"],
    name_words: [{ alias: "gt2", type: "race", min_bhp: 400 }],
  };

  it("says every proof, tags with the same guards on one line", () => {
    expect(proofLines(gt2, t, names)).toEqual([
      "Kunos cars: ks_a, ks_b",
      "Tags: gt2, gt2 series (race car, from 2011, until 2018)",
      "Tags: gt-2",
      "File class: gt2",
      "In the name: gt2 (race car, 400 bhp or more)",
    ]);
  });

  it("says a family of tags as such", () => {
    expect(proofLines({ id: "misc", family: "misc", tags_of_family: "misc" }, t, names)).toEqual(["Any tag of misc"]);
  });
});

describe("byFamily", () => {
  it("groups the classes by family, in the order the families are first met", () => {
    const list = [
      { id: "a", family: "gt" },
      { id: "b", family: "openwheel" },
      { id: "c", family: "gt" },
    ];
    expect(byFamily(list).map((g) => [g.family, g.classes.map((c) => c.id)])).toEqual([
      ["gt", ["a", "c"]],
      ["openwheel", ["b"]],
    ]);
  });
});
