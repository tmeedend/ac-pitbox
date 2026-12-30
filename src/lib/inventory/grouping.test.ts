import { describe, expect, it } from "vitest";
import { groupRows, sortRows, type SortBy } from "./grouping";

const row = (name: string, archive: string, size_bytes: number, imported_at: string) => ({
  name,
  archive,
  size_bytes,
  imported_at,
});
const rows = [
  row("a", "Alpha.zip", 60, "2026-01-01T10:00:00+01:00"),
  row("b", "Beta.zip", 50, "2026-10-25T02:10:00+01:00"),
  row("c", "Beta.zip", 40, "2026-01-02T10:00:00+01:00"),
  // Written half an hour before b, although its text sorts after.
  row("d", "Gamma.zip", 0, "2026-10-25T02:40:00+02:00"),
];
const order = (by: SortBy) =>
  groupRows(
    sortRows(rows, by, (r) => r.name),
    by,
    (r) => r.archive,
  ).map((g) => g.key);

describe("the add-ons screen", () => {
  it("puts the heaviest archive first, not the one with the heaviest file", () => {
    expect(order("size")).toEqual(["Beta.zip", "Alpha.zip", "Gamma.zip"]);
  });

  it("puts the archive imported last first, whatever the time offset", () => {
    expect(order("import")).toEqual(["Beta.zip", "Gamma.zip", "Alpha.zip"]);
  });

  it("goes from A to Z otherwise", () => {
    expect(order("name")).toEqual(["Alpha.zip", "Beta.zip", "Gamma.zip"]);
  });
});
