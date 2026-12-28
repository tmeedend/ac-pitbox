import { describe, expect, it, vi } from "vitest";

vi.mock("$lib/i18n/index.svelte", () => ({ t: (key: string) => key }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const { AIDS, CHOICES } = await import("./techSheet");
const { chassis, pictogram } = await import("./pictograms");

describe("pictograms of the tech sheet", () => {
  it("draws every value the sheet can hold", () => {
    const keys = ["engine_config", "aspiration", "gearbox"].flatMap((f) => CHOICES[f].map((c) => `${f}.${c}`));
    const missing = [...keys, ...AIDS.map((a) => a.field), "fuel_tank"].filter((k) => !pictogram(k));
    expect(missing).toEqual([]);
  });
  it("has none for a value it does not know, which is then text alone", () => {
    expect(pictogram("engine_config.W16")).toBeNull();
    expect(chassis("6WD", "MID")).toBeNull();
  });
  it("draws a chassis of its own for each driven axle and each engine position", () => {
    const all = CHOICES.drivetrain.flatMap((d) => [...CHOICES.engine_pos, null].map((p) => chassis(d, p)));
    expect(all).not.toContain(null);
    expect(new Set(all).size).toBe(all.length);
  });
  it("draws no engine when its position is unknown (R4)", () => {
    expect(chassis("RWD", "FRONT")).toContain("var(--txt)");
    expect(chassis("RWD", undefined)).not.toContain("var(--txt)");
  });
});
