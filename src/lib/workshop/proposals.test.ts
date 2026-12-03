import { describe, expect, it } from "vitest";
import { batchTotals, type ProposalBatch, type ProposalLine } from "./proposals";

const line = (id: number, status: ProposalLine["status"], mods: number): ProposalLine => ({
  id,
  type: "brand_alias",
  status,
  effect: { mods, sample: [], enters: [], leaves: [] },
});

describe("batchTotals", () => {
  // MCP§9 (5.2): the header counts what is still waiting, not what was answered.
  it("counts the waiting lines and their mods, apart from the answered ones", () => {
    const b: ProposalBatch = {
      id: "b",
      proposed_by: "Claude",
      created_at: "t",
      touched: true,
      lines: [line(1, "pending", 12), line(2, "pending", 3), line(3, "accepted", 40), line(4, "ignored", 7)],
    };
    expect(batchTotals(b), "two waiting, 15 mods, one accepted").toEqual({ mods: 15, accepted: 1, pending: 2 });
  });
});
