// The made-up library and sessions the wizard's tests share.

import type { Session } from "./championship";
import type { ModCard } from "$lib/library/library";
import type { Fits } from "./wizard";

export const s = (kind: Session["kind"], duration: number | null = null): Session => ({
  kind,
  duration,
  grid: null,
});

export const touring = [
  s("practice"),
  s("qualifying"),
  s("one_lap_qualifying"),
  s("sprint_race"),
  s("race"),
];

export const real = [
  { kind: "qualifying" as const, minutes: 30, km: null },
  { kind: "one_lap_qualifying" as const, minutes: null, km: null },
  {
    kind: "sprint_race" as const,
    minutes: null,
    km: [50, 60] as [number, number],
  },
  { kind: "race" as const, minutes: null, km: [100, 140] as [number, number] },
];

export const base = { practice_min: 20, qualifying_min: 15, race_laps: 10 };

export const SPA = 7004;

export const BRANDS_INDY = 1929;

export const NORDSCHLEIFE = 20832;

export const track = (
  id: string,
  name: string,
  year: number | null,
  layouts: string[] = [""],
) => ({ id_interne: id, display_name: name, year, layouts }) as ModCard;

// The shipped table (data/fits.json), as much of it as the cases need.
export const FITS: Fits = {
  excluded_track_categories: [
    "#touge",
    "#freeroam",
    "#a2b",
    "#rally",
    "#rallycross",
    "#hillclimb",
    "#test",
  ],
  layout_only_categories: ["#drift", "#drag"],
  excluded_words: ["drift", "freeroam", "2way", "drag", "touge"],
  disciplines: {
    grand_prix: {
      tracks: ["#circuit", "#street"],
      classes: ["grand_prix"],
    },
    formula: {
      tracks: ["#circuit", "#street"],
      classes: ["grand_prix", "formula_tier3"],
    },
    gt: {
      tracks: ["#circuit", "#street"],
      classes: ["gt3"],
      min_track_level: "national",
    },
  },
};

export const GP = FITS.disciplines.grand_prix;

export const circuit = (
  id: string,
  name: string,
  categories: string[],
  layouts: string[] = [""],
  year: number | null = null,
) => ({ ...track(id, name, year, layouts), categories }) as ModCard;

export const car = (id: string, classId: string | null, year: number | null = null) => ({
  id_interne: id,
  display_name: id,
  year,
  class_id: classId,
});

// The Formula Hybrid 2021 as installed: fictional teams declaring theirs in
// ui_skin.json, the real 2021 ones named by their folder only.
export const HYBRID = [
  { id: "-_001_icon_44", team: "Icon Prime" },
  { id: "-_002_champ_1_33", team: "Champ GP" },
  { id: "-_003_champ_33_white", team: "Champ GP" },
  { id: "10_pink_titansport_53", team: "TitanSport GP" },
  { id: "10_pink_titansport_77", team: "TitanSport GP" },
  { id: "11_white_ascar_12", team: "Ascar Sports" },
  { id: "11_white_ascar_36", team: "Ascar Sports" },
  { id: "a_33_Red_Bull_Racing_Honda_RB16B", team: null },
  { id: "b_11_Red_Bull_Racing_Honda_RB16B", team: null },
  { id: "c_44_Mercedes-AMG_F1_W12_E_Performance", team: null },
  { id: "d_77_Mercedes-AMG_F1_W12_E_Performance", team: null },
  { id: "e_16_Scuderia_Ferrari_SF21", team: null },
];
