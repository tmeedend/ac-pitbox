import { beforeEach, describe, expect, it, vi } from "vitest";

// The navigation, without the app: a section is granted, a car's page closes.
const nav = { section: "championships", openFull: null as string | null, openPack: null as string | null, overCar: null as object | null };
vi.mock("./nav.svelte", () => ({
  nav,
  requestSection: async (id: string) => {
    Object.assign(nav, { section: id, openFull: null, openPack: null, overCar: null });
    return true;
  },
  closeCarPage: () => {
    const open = nav.overCar !== null;
    nav.overCar = null;
    return open;
  },
}));
const { goBack, goForward, recordScreen } = await import("./navHistory");

const show = (openPack: string | null) => {
  nav.openPack = openPack;
  recordScreen({ section: nav.section, openFull: nav.openFull, openPack });
};

describe("a car's page laid over a screen (§7.2bis)", () => {
  beforeEach(() => {
    nav.overCar = null;
    show(null);
    show("round");
  });

  it("goes first on the way back, the screen under it unmoved", async () => {
    nav.overCar = {};
    await goBack();
    expect([nav.overCar, nav.openPack]).toEqual([null, "round"]);
  });

  it("closes when a forward move changes the screen under it", async () => {
    await goBack();
    nav.overCar = {};
    await goForward();
    expect([nav.overCar, nav.openPack]).toEqual([null, "round"]);
  });

  it("stays when there is nothing forward", async () => {
    nav.overCar = {};
    await goForward();
    expect(nav.overCar).not.toBeNull();
  });
});
