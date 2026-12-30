// The contacts of a launch as the result screen lists them (DISC§7.3): one
// line for two cars, however often they touched in a session, the player's
// apart from those between AI drivers.
import type { Incident } from "./championship";

export interface IncidentRow {
  /** The first of them: its session and its moment. */
  incident: Incident;
  /** The two cars, the player first when they are one of them. */
  entries: [string, string];
  count: number;
}

export function incidentRows(incidents: readonly Incident[], playerId: string | null): { mine: IncidentRow[]; others: IncidentRow[] } {
  const rows = new Map<string, IncidentRow>();
  for (const incident of [...incidents].sort((a, b) => a.session - b.session || a.time_ms - b.time_ms)) {
    const [a, b] = incident.entries;
    const key = [incident.session, ...[a, b].sort()].join("|");
    const row = rows.get(key);
    if (row) row.count++;
    else rows.set(key, { incident, entries: b === playerId ? [b, a] : [a, b], count: 1 });
  }
  const all = [...rows.values()];
  return {
    mine: all.filter((r) => r.entries[0] === playerId),
    others: all.filter((r) => r.entries[0] !== playerId),
  };
}
