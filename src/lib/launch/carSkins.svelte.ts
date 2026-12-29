// The liveries of the cars a screen shows, read once per car as they appear.
import { untrack } from "svelte";
import { listModSkins, type SkinItem } from "./launch";

export class CarSkins {
  /** By car id; empty while a car's are being read, or when it has none. */
  byCar = $state<Record<string, SkinItem[]>>({});

  want(carIds: Iterable<string>): void {
    for (const id of new Set(carIds)) {
      if (untrack(() => id in this.byCar)) continue;
      this.byCar[id] = [];
      listModSkins(id)
        .then((skins) => (this.byCar[id] = skins))
        .catch((e) => console.warn("liveries not read", id, e));
    }
  }
}
