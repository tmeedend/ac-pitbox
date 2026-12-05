import { describe, expect, it } from "vitest";
import type { ModCard } from "$lib/library/library";
import { trackChoices } from "./trackChoice";

const track = (id: string, display_name: string | null, year: number | null) =>
  ({ id_interne: id, display_name, year }) as ModCard;

describe("trackChoices", () => {
  it("shows the year beside the name, and nothing when the year is unknown", () => {
    expect(trackChoices([track("monaco_1966", "Monaco", 1966), track("imola", "Imola", null)])).toEqual([
      { id: "monaco_1966", label: "Monaco (1966)" },
      { id: "imola", label: "Imola" },
    ]);
  });

  it("falls back on the id when the track has no name", () => {
    expect(trackChoices([track("spa", null, null)])[0].label).toBe("spa");
  });

  it("appends the id to labels that would name two tracks", () => {
    const labels = trackChoices([track("a", "Monaco", 1966), track("b", "Monaco", 1966), track("c", "Monaco", 2020)]).map(
      (c) => c.label,
    );
    expect(labels).toEqual(["Monaco (1966) · a", "Monaco (1966) · b", "Monaco (2020)"]);
  });
});
