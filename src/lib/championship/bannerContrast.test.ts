import { describe, expect, it } from "vitest";
import banner from "../components/championship/SeasonBanner.svelte?raw";
import colors from "../styles/global.css?raw";

// CHAMP§14: the banner's text sits on a mod's photo, which may be white. The
// shade between the two and the text's colours are CSS: read from there.
const linear = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const luminance = (rgb: number[]) => rgb.reduce((l, v, i) => l + linear(v) * [0.2126, 0.7152, 0.0722][i], 0);
const token = (name: string) => {
  const hex = colors.match(new RegExp(`--${name}: #([0-9a-f]{6});`))?.[1] ?? "";
  return [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
};
const contrast = (a: number[], b: number[]) => {
  const [x, y] = [luminance(a), luminance(b)].sort((m, n) => n - m);
  return (x + 0.05) / (y + 0.05);
};

describe("the season's banner", () => {
  it("keeps its text readable over a white photo", () => {
    const shade = banner.match(/\n {2}\.shade \{[^}]*linear-gradient\(([^;]*)\);/)?.[1] ?? "";
    const alphas = [...shade.matchAll(/\/ ([\d.]+)\)/g)].map((m) => Number(m[1]));
    expect(alphas.length, "the shade's stops are read").toBeGreaterThan(1);
    const lightest = Array(3).fill(1 - Math.min(...alphas)) as number[];
    // What `.text` and its details are written in.
    const used = [...(banner.match(/\n {2}\.text \{[^}]*\}/)?.[0] ?? "").matchAll(/var\(--(txt2?|muted2?|faint2?)\)/g)].map((m) => m[1]);
    expect(used, "the text's colour, and its quieter one").toEqual(["txt", "txt2", "txt2"]);
    for (const name of used) expect(contrast(token(name), lightest), `--${name}`).toBeGreaterThanOrEqual(4.5);
  });
});
