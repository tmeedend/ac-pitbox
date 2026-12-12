// The car drawn for each discipline (CHAMP§14.1bis): the wizard's tiles, and
// the picture of a championship that has none of its own.
const CARS = import.meta.glob<string>("$lib/assets/disciplines/*.png", { eager: true, import: "default" });

/** The URL of a discipline's car, or null for a discipline without one. */
export function disciplineCar(discipline: string | null | undefined): string | null {
  if (!discipline) return null;
  return Object.entries(CARS).find(([path]) => path.endsWith(`/${discipline}.png`))?.[1] ?? null;
}
