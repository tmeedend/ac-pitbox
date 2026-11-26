// A championship's own music (CHAMP§14.6), as it lives in its season
// settings: a slot per moment — the source chosen, or the hint an import
// brought — and its choice for the track's music during rounds. Pure, for
// Vitest.
import type { MusicHint } from "$lib/music/hint";
import { CHAMPIONSHIP_MOMENTS, type ChampionshipMoment, type ChampionshipSources } from "$lib/music/resolve";

export interface MusicSlot {
  source: string | null;
  /** What an import suggested, while no source is chosen (§16.10). */
  hint: MusicHint | null;
}

export type ChampionshipMusic = Partial<Record<ChampionshipMoment, MusicSlot>> & {
  /** `null`/absent: the settings' choice. */
  track_music?: boolean | null;
};

/** The music of a season's settings, whatever an older or newer build left. */
export function musicOf(raw: unknown): ChampionshipMusic {
  return raw && typeof raw === "object" ? (raw as ChampionshipMusic) : {};
}

/** The sources the resolution reads (`resolve.ts`). */
export function sourcesOf(raw: unknown): ChampionshipSources {
  const m = musicOf(raw);
  const out = {} as ChampionshipSources;
  for (const k of CHAMPIONSHIP_MOMENTS) out[k] = m[k]?.source ?? null;
  return out;
}

/** A moment given a source (or back to the settings' with `null`): the
 * suggestion it answered goes. */
export function withMoment(raw: unknown, moment: ChampionshipMoment, source: string | null): ChampionshipMusic {
  const m = { ...musicOf(raw) };
  m[moment] = { source, hint: source ? null : (m[moment]?.hint ?? null) };
  return m;
}

/** The music reaches the engine after the shell's own arrival for the
 * section (`AppShell`): a child's effect runs before its parent's, and the
 * shell would otherwise play the section's screen over the championship's. */
export function afterShell(f: () => void): () => void {
  const timer = setTimeout(f);
  return () => clearTimeout(timer);
}

/** A suggestion dismissed. */
export function withoutHint(raw: unknown, moment: ChampionshipMoment): ChampionshipMusic {
  const m = { ...musicOf(raw) };
  m[moment] = { source: m[moment]?.source ?? null, hint: null };
  return m;
}
