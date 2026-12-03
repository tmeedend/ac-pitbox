// The shapes of the classification batches (MCP§9, 5.2), and what a batch says
// of itself: pure, so the tests can import them without the state.

export type LineStatus = "pending" | "accepted" | "ignored";

export interface ProposalEffect {
  mods: number;
  /** A few of the mods it moves (ids). */
  sample: string[];
  /** Families a car of the line enters or leaves. */
  enters: string[];
  leaves: string[];
}

/** A line as stored: `type` tells which of the optional fields it carries. */
export interface ProposalLine {
  id: number;
  type: "brand_alias" | "country_alias" | "family_tag" | "mod_fix" | "name_rule" | "new_family";
  status: LineStatus;
  effect: ProposalEffect;
  from?: string;
  to?: string;
  tag?: string;
  family?: string;
  mod_id?: string;
  brand?: string | null;
  country?: string | null;
  year?: number | null;
  add_categories?: string[];
  remove_categories?: string[];
  name_contains?: string;
  whole_word?: boolean;
  add?: string[];
  family_id?: string;
  name?: string;
  icon?: string;
  tags?: string[];
}

export interface ProposalBatch {
  id: string;
  proposed_by: string;
  created_at: string;
  touched: boolean;
  lines: ProposalLine[];
}

export interface ProposalsView {
  batches: ProposalBatch[];
  /** Mod id → the name shown for it. */
  names: Record<string, string>;
}

/** What a batch says of itself in its header. */
export function batchTotals(b: ProposalBatch) {
  const pending = b.lines.filter((l) => l.status === "pending");
  return {
    mods: pending.reduce((n, l) => n + l.effect.mods, 0),
    accepted: b.lines.filter((l) => l.status === "accepted").length,
    pending: pending.length,
  };
}

