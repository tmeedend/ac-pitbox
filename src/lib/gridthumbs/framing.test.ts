import { describe, expect, it } from "vitest";
import { gameCameraPosition } from "./framing";

type Vec3 = readonly [number, number, number];

/** The eight corners of a box, from its half sizes and the place of its
 * middle — in the car's own space, origin between the wheels. */
function box(half: Vec3, middle: Vec3 = [0, half[1], 0]): Vec3[] {
  const out: Vec3[] = [];
  for (const sx of [-1, 1]) for (const sy of [-1, 1]) for (const sz of [-1, 1])
    out.push([middle[0] + sx * half[0], middle[1] + sy * half[1], middle[2] + sz * half[2]]);
  return out;
}

const GAME: Vec3 = [-3.867643, 1.42359, 4.70381];
const TARGET: Vec3 = [0, 0.7, 0.5];
const ASPECT = 16 / 9;
const distance = (p: Vec3) => Math.hypot(p[0] - TARGET[0], p[1] - TARGET[1], p[2] - TARGET[2]);

describe("gameCameraPosition (GRILLE§5.6)", () => {
  // A car that fits stays exactly where the game's camera is: the Official
  // preset matches the game's previews, and none of them may move.
  it("leaves the game's camera where it is for a car that fits", () => {
    const sedan = box([0.9, 0.7, 2.3]);
    const p = gameCameraPosition(sedan, ASPECT);
    p.forEach((v, i) => expect(v, "the game's own position").toBeCloseTo(GAME[i], 6));
  });

  // A lorry used to go out of the frame (reported): the camera steps back on
  // its own axis until every corner is in, with the same angle.
  it("steps back along its own axis for a vehicle too long for the frame", () => {
    const lorry = box([1.2, 1.6, 4.5], [0, 1.6, -1.5]);
    const p = gameCameraPosition(lorry, ASPECT);
    expect(distance(p), "further than the game's camera").toBeGreaterThan(distance(GAME));
    const along = (q: Vec3) => q.map((v, i) => (v - TARGET[i]) / distance(q));
    along(p).forEach((v, i) => expect(v, "same direction").toBeCloseTo(along(GAME)[i], 6));
  });
});
