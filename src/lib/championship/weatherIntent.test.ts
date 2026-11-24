import { describe, expect, it } from "vitest";
import { intentInName } from "./weatherIntent";

describe("the intent of a weather folder", () => {
  // CHAMP§5.1: an imported season names its author's folders; the picture
  // comes from the intent the name carries.
  it("reads the intent in the folder's name, the longest first", () => {
    expect(intentInName("sol_02_few_clouds")).toBe("few_clouds");
    expect(intentInName("sol_14_light_rain")).toBe("light_rain");
    expect(intentInName("3_clear")).toBe("clear");
    expect(intentInName("custom_weather")).toBeNull();
  });
});
