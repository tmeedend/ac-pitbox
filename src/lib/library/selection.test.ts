import { expect, it } from "vitest";
import { idsBetween } from "./selection";

it("selects from the anchor to the row clicked, whichever comes first", () => {
  const ids = ["a", "b", "c", "d"];
  expect(idsBetween(ids, "b", "d")).toEqual(["b", "c", "d"]);
  expect(idsBetween(ids, "c", "a"), "upwards").toEqual(["a", "b", "c"]);
  expect(idsBetween(ids, "gone", "a"), "an anchor a filter hid").toBeNull();
  expect(idsBetween(ids, null, "a"), "nothing clicked before").toBeNull();
});
