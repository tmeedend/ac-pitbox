import { expect, it } from "vitest";
import { descriptionText } from "./description";

it("reads a mod's description without its markup, line breaks kept", () => {
  expect(descriptionText("<b>Fast</b><br>R&amp;D &#8220;x&#8221; &lt;1 t")).toBe("Fast\nR&D “x” <1 t");
});

it("decodes an entity once", () => {
  expect(descriptionText("&amp;lt;")).toBe("&lt;");
});
