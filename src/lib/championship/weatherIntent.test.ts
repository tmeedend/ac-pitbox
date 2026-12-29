import { describe, expect, it } from "vitest";
import { intentInName, optionOf } from "./weatherIntent";

describe("the intent of a weather folder", () => {
  // CHAMP§5.1: an imported season names its author's folders; the picture
  // comes from the intent the name carries.
  it("reads the intent in the folder's name, the longest first", () => {
    expect(intentInName("sol_02_few_clouds")).toBe("few_clouds");
    expect(intentInName("sol_14_light_rain")).toBe("light_rain");
    expect(intentInName("3_clear")).toBe("clear");
    expect(intentInName("custom_weather")).toBeNull();
  });

  // CHAMP§14.1bis: the advised sky's chip is lit on opening « Fixed ».
  it("a sky advised by the game's folder is the option of its intent here", () => {
    const options = [
      { id: "clear", weather: "sol_01_clear" },
      { id: "few_clouds", weather: "sol_02_few_clouds" },
    ];
    expect(optionOf(options, "3_clear")?.weather).toBe("sol_01_clear");
    expect(optionOf(options, "sol_02_few_clouds")?.weather, "its own folder first").toBe("sol_02_few_clouds");
    expect(optionOf(options, "custom_weather"), "no intent, no chip").toBeNull();
  });
});
