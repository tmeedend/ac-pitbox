import { describe, expect, it } from "vitest";
import { correctionValueText, type ValueWords } from "./corrections";

const words: ValueWords = { nothing: "nothing", yes: "yes", no: "no", choice: (f, c) => `${f}:${c}` };

// §6.6: what the review shows of a value, whatever its field.
describe("correctionValueText", () => {
  it("shows a position as two coordinates", () => {
    expect(correctionValueText("position", [42.62, 9.42], "en", words)).toBe("42.62, 9.42");
  });
  it("shows a quantity with its unit", () => {
    expect(correctionValueText("tech.power", { n: 530, unit: "bhp" }, "en", words)).toBe("530 bhp");
  });
  it("cuts a long description and strips its markup", () => {
    const long = `<b>${"word ".repeat(40)}</b>`;
    const shown = correctionValueText("description", long, "en", words);
    expect(shown.length).toBeLessThanOrEqual(90);
    expect(shown.endsWith("…")).toBe(true);
    expect(shown).not.toContain("<b>");
  });
  it("names nothing, and a code of the tech sheet as a word", () => {
    expect(correctionValueText("tech.power", null, "en", words)).toBe("nothing");
    expect(correctionValueText("tech.drivetrain", "RWD", "en", words)).toBe("drivetrain:RWD");
  });
  it("shows a name as it is", () => {
    expect(correctionValueText("name", "Ferrari 488 GTB", "en", words)).toBe("Ferrari 488 GTB");
  });
});
