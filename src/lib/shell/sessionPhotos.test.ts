import { describe, expect, it } from "vitest";
import { PHOTO_MIN, photoLayout } from "./sessionPhotos";

describe("photoLayout", () => {
  it("never gives the two photos more than the free height", () => {
    for (const free of [140, 201, 355]) {
      const { low, height } = photoLayout(free, false);
      expect(low, `${free} px is room enough`).toBe(false);
      expect(height * 2, `${free} px`).toBeLessThanOrEqual(free);
    }
  });

  it("turns the photos into backdrops when the room is too small, or missing", () => {
    expect(photoLayout(60, false).low).toBe(true);
    expect(photoLayout(-40, false).low, "the other lines already overflow").toBe(true);
  });

  it("keeps the current layout between the two thresholds, so that it never flickers", () => {
    const between = (PHOTO_MIN + 4 + 2) * 2;
    expect(photoLayout(between, false).low).toBe(false);
    expect(photoLayout(between, true).low).toBe(true);
  });
});
