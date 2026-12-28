// The pictograms of the tech sheet (FICHE§7.1): one per value the sheet knows,
// drawn on a 48×48 grid by `Pictogram.svelte`, which gives the outline its
// colour. What is red in one is what makes it: the crank, the turbine, the
// gear lever. A value without one is shown as text alone; the test makes sure
// every value of `CHOICES` and `AIDS` has its own.

const HOT = `stroke="var(--rosso-bright)"`;
const KNOB = `fill="var(--rosso)" ${HOT}`;
const DRIVEN = `fill="var(--rosso)" stroke="var(--rosso)"`;
const FREE = `stroke="var(--muted)"`;
const FRAME = `stroke="var(--muted2)"`;

const CRANK = `<circle cx="24" cy="36" r="5" fill="var(--panel)" ${HOT}/>`;
const INLINE = `<path d="M17 5h14v18H17zM17 13h14M24 23v13"/>${CRANK}`;
const VEE = [-36, 36]
  .map((a) => `<path transform="rotate(${a} 24 36)" d="M18 6h12v18H18zM18 13h12M24 24v12"/>`)
  .join("") + CRANK;
const TURBO =
  `<path d="M38 6v12h-6M38 6H22A17 17 0 1 0 39 25"/>` +
  `<circle cx="22" cy="24" r="8" ${HOT}/><path d="M22 16v16M14 24h16" ${HOT}/>`;
const AXLE_ENDS = `<rect x="3" y="10" width="9" height="28" rx="2"/><rect x="36" y="10" width="9" height="28" rx="2"/>`;

const letter = (y: number, c: string, colour: string) =>
  `<text x="16" y="${y}" font-size="10" text-anchor="middle" fill="${colour}" stroke="none">${c}</text>`;

const PICTOGRAMS: Record<string, string> = {
  "engine_config.I4": INLINE,
  "engine_config.I6": INLINE,
  "engine_config.V6": VEE,
  "engine_config.V8": VEE,
  "engine_config.V10": VEE,
  "engine_config.V12": VEE,
  "engine_config.FLAT": `<path d="M3 17h15v14H3zM11 17v14M18 24h12M30 17h15v14H30zM37 17v14"/><circle cx="24" cy="24" r="5" fill="var(--panel)" ${HOT}/>`,
  "engine_config.ROTARY": `<path d="M24 5c12 0 13 8 13 12 0 3-2 5-2 7s2 4 2 7c0 4-1 12-13 12S11 35 11 31c0-3 2-5 2-7s-2-4-2-7C11 13 12 5 24 5z"/><path d="M24 11c6 5 9 11 9 19-6 3-12 3-18 0 0-8 3-14 9-19z" ${HOT}/><circle cx="24" cy="25" r="3"/>`,
  "engine_config.ELECTRIC": `<path d="M27 6L13 27h10l-3 15 15-22H25z" ${HOT}/>`,
  "engine_config.HYBRID": `<g transform="translate(-9 0)">${INLINE}</g><path d="M40 14l-8 12h6l-2 10 8-13h-6z" ${HOT}/>`,
  "engine_config.DIESEL": `<g transform="translate(-9 0)">${INLINE}</g><path d="M38 14c5 7 6 9 6 12a6 6 0 0 1-12 0c0-3 1-5 6-12z" ${HOT}/>`,

  "aspiration.NA": `<path d="M8 8c6 8 9 12 9 20v12h14V28c0-8 3-12 9-20"/><path d="M24 4v18M19 17l5 6 5-6" ${HOT}/>`,
  "aspiration.TURBO": `<g transform="translate(2 0)">${TURBO}</g>`,
  "aspiration.TWIN_TURBO": `<g transform="translate(-1 0) scale(0.62)">${TURBO}</g><g transform="translate(20 18) scale(0.62)">${TURBO}</g>`,
  "aspiration.SUPERCHARGED": `<rect x="3" y="10" width="42" height="28" rx="14"/><path d="M17 14c5 5 5 15 0 20-5-5-5-15 0-20zM21 24c5-5 15-5 20 0-5 5-15 5-20 0z" ${HOT}/>`,

  "gearbox.MANUAL": `<path d="M10 10v28M24 10v28M38 10v28M10 24h28"/><circle cx="10" cy="10" r="5" ${KNOB}/>`,
  "gearbox.SEQUENTIAL": `<path d="M24 41V21M15 41h18M38 12v8M34 16h8M34 32h8"/><circle cx="24" cy="15" r="6" ${KNOB}/>`,
  "gearbox.SEMIAUTO": `<circle cx="24" cy="24" r="16"/><circle cx="24" cy="24" r="6"/><path d="M24 8v10M24 30v10M8 24h10M30 24h10" ${HOT}/>`,
  "gearbox.DCT": `<circle cx="17" cy="24" r="13"/><circle cx="17" cy="24" r="3"/><circle cx="31" cy="24" r="13" ${HOT}/><circle cx="31" cy="24" r="3" ${HOT}/>`,
  "gearbox.AUTO":
    `<path d="M34 6v36"/><circle cx="34" cy="33" r="5" ${KNOB}/>` +
    letter(13, "P", "var(--txt2)") +
    letter(22.5, "R", "var(--txt2)") +
    letter(32, "N", "var(--txt2)") +
    letter(41.5, "D", "var(--rosso-bright)"),
  "gearbox.PADDLES": `<circle cx="24" cy="22" r="14"/><circle cx="24" cy="22" r="4"/><path d="M10 20h10M28 20h10M24 26v10"/><path d="M6 12c-3 6-3 13 0 19M42 12c3 6 3 13 0 19" ${HOT} stroke-width="4"/>`,

  fuel_tank: `<path d="M8 42V9a3 3 0 0 1 3-3h14a3 3 0 0 1 3 3v33M5 42h26M13 12h10v8H13zM28 22h4a3 3 0 0 1 3 3v9a3 3 0 0 0 6 0V18l-7-7"/>`,

  "aid.abs": `<circle cx="24" cy="24" r="15"/><path d="M6 9a24 24 0 0 0 0 30M42 9a24 24 0 0 1 0 30"/><text x="24" y="28" font-size="11" font-weight="700" text-anchor="middle" fill="var(--rosso-bright)" stroke="none">ABS</text>`,
  "aid.tc": `<path d="M11 21l4-11h18l4 11v11H11zM15 32v4M33 32v4M11 21h26"/><path d="M14 39c6 2-3 4 3 7M31 39c6 2-3 4 3 7" ${HOT}/>`,
  "aid.edl": `${AXLE_ENDS}<path d="M12 24h6M30 24h6"/><path d="M18 23h12v10H18zM20 23v-4a4 4 0 0 1 8 0v4" ${HOT}/>`,
  "aid.drs": `<path d="M6 6v36M42 6v36M6 32h36M10 26c9 2 18 1 28-4"/><path d="M10 14l28-7" ${HOT}/>`,
  "aid.kers": `<path d="M5 14h34v22H5zM39 20h4v10h-4"/><path d="M24 16l-7 10h5l-2 8 8-11h-5z" ${HOT}/>`,
  "aid.ers": `<path d="M5 20h34v20H5zM39 25h4v10h-4"/><path d="M12 14a13 8 0 0 1 20-1M33 6v8h-8M12 30h8M16 26v8M26 30h7" ${HOT}/>`,
  "aid.4ws":
    `<path d="M24 10v28M12 38h24M12 10h24" ${FRAME}/>` +
    `<rect x="8" y="3" width="7" height="14" rx="2" transform="rotate(18 12 10)"/><rect x="33" y="3" width="7" height="14" rx="2" transform="rotate(18 36 10)"/>` +
    `<rect x="8" y="31" width="7" height="14" rx="2" transform="rotate(-18 12 38)" ${DRIVEN}/><rect x="33" y="31" width="7" height="14" rx="2" transform="rotate(-18 36 38)" ${DRIVEN}/>`,
  "aid.active_arb": `${AXLE_ENDS}<path d="M12 24h5c3 0 3 8 6 8h2c3 0 3-8 6-8h5" ${HOT}/>`,
  "aid.ebb": `<path d="M4 24h40M4 16v16M44 16v16"/><circle cx="29" cy="24" r="6" ${KNOB}/>`,
};

/** `key` is a field and its code (`gearbox.DCT`), or a field alone. */
export function pictogram(key: string): string | null {
  return PICTOGRAMS[key] ?? null;
}

/** Where the engine block goes along the car, front to the right. */
const ENGINE_AT: Record<string, number> = { FRONT: 46, MID: 22, REAR: 2 };

/** The chassis seen from above, on a 76×48 grid: the driven wheels in red, the
 * engine where it is — and no engine when nobody says where (R4). `null` for
 * driven wheels it does not know. */
export function chassis(drivetrain: unknown, enginePos: unknown): string | null {
  if (drivetrain !== "RWD" && drivetrain !== "FWD" && drivetrain !== "AWD") return null;
  const axle = (x: number, driven: boolean) =>
    [4, 34]
      .map((y) => `<rect x="${x}" y="${y}" width="20" height="10" rx="2" ${driven ? DRIVEN : FREE}/>`)
      .join("");
  const at = typeof enginePos === "string" ? ENGINE_AT[enginePos] : undefined;
  return (
    `<path d="M14 24h48M14 10v28M62 10v28" ${FRAME}/>` +
    axle(4, drivetrain !== "FWD") +
    axle(52, drivetrain !== "RWD") +
    (at === undefined ? "" : `<rect x="${at}" y="16" width="14" height="16" rx="1" fill="var(--txt)" stroke="var(--txt)"/>`)
  );
}
