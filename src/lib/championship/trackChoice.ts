// The line a round's track picker shows for each installed track: its name and
// its year, so that two editions of a circuit (Monaco 1966, Monaco 2020) tell
// apart at a glance in a long list (CHAMP§5.2).
import type { ModCard } from "$lib/library/library";

export interface TrackChoice {
  id: string;
  label: string;
}

/** "Name (year)", the year left out when unknown. Two tracks that would still
 * read the same get their id appended: the picker finds a track by its label,
 * so a label must name one track only. */
export function trackChoices(tracks: ModCard[]): TrackChoice[] {
  const base = tracks.map((m) => {
    const name = m.display_name ?? m.id_interne;
    return { id: m.id_interne, label: m.year ? `${name} (${m.year})` : name };
  });
  const seen = new Map<string, number>();
  for (const c of base) seen.set(c.label, (seen.get(c.label) ?? 0) + 1);
  return base.map((c) => ((seen.get(c.label) ?? 0) > 1 ? { ...c, label: `${c.label} · ${c.id}` } : c));
}
