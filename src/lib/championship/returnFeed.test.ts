import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ReturnView } from "./championship";
import { followReturn, without } from "./returnFeed";

/** The return of a launch of session `ran`, with the results of `done`. */
const back = (ran: number, done: number[]) =>
  ({
    championship_id: "c",
    round_id: "r",
    sessions: [ran],
    after: { sessions: done.map((session) => ({ round_id: "r", session })) },
  }) as unknown as ReturnView;

describe("the return from the game (CHAMP§14.4)", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  /** One launch followed: what was read and shown, in order. */
  function follow(answers: ReturnView[], log: string[]) {
    let n = 0;
    return followReturn({
      read: async () => answers[Math.min(n++, answers.length - 1)],
      season: async () => void log.push("season"),
      show: (v, waiting) => log.push(`${v?.sessions}${waiting ? " waiting" : ""}`),
    });
  }

  it("reads the season again for each launch, its result there at once, before showing it", async () => {
    const log: string[] = [];
    const stop = follow([back(1, [1])], log);
    await vi.runAllTimersAsync();
    stop();
    // The sprint started from this very screen: same season, next launch.
    follow([back(2, [1, 2])], log);
    await vi.runAllTimersAsync();
    expect(log).toEqual(["season", "1", "season", "2"]);
  });

  it("waits for a result that comes late, then reads the season with it", async () => {
    const log: string[] = [];
    follow([back(2, [1]), back(2, [1]), back(2, [1, 2])], log);
    await vi.runAllTimersAsync();
    expect(log).toEqual(["season", "2 waiting", "2 waiting", "season", "2"]);
  });

  it("says which sessions gave no result, whatever the round ran before", () => {
    expect(without(back(2, [1]), false), "the qualifying was run, the sprint gave nothing").toEqual([2]);
    expect(without(back(2, [1, 2]), false)).toBeNull();
  });

  it("does not say there is no result while one may still come", () => {
    expect(without(back(2, [1]), true)).toBeNull();
  });

  it("counts a failed reading as a try, and always ends the wait", async () => {
    const run = async (read: () => Promise<ReturnView | null>, season = async () => {}) => {
      const shown: [number[] | undefined, boolean][] = [];
      followReturn({ read, season, show: (v, waiting) => shown.push([v?.sessions, waiting]) });
      await vi.runAllTimersAsync();
      return shown;
    };
    const fails = async () => Promise.reject(new Error("busy"));
    let n = 0;
    expect(
      await run(async () => (n++ === 0 ? fails() : back(2, [2]))),
      "read at the second try",
    ).toEqual([[undefined, true], [[2], false]]);
    const never = await run(fails);
    expect([never.length, never.at(-1)], "six tries, then free").toEqual([6, [undefined, false]]);
    let m = 0;
    expect(
      (await run(async () => (m++ === 0 ? back(2, []) : fails()))).at(-1),
      "what was read stays on screen",
    ).toEqual([[2], false]);
    let s = 0;
    expect(
      await run(async () => back(2, [2]), async () => (s++ === 0 ? fails() : undefined)),
      "the season unread: tried again, the bar shut meanwhile",
    ).toEqual([[[2], true], [[2], false]]);
  });

  it("tells a reading that failed from a launch without a result", async () => {
    const end = async (read: () => Promise<ReturnView | null>, season = async () => {}) => {
      const errors: unknown[] = [];
      followReturn({ read, season, show: (_, __, error) => errors.push(error) });
      await vi.runAllTimersAsync();
      return errors.at(-1);
    };
    const busy = new Error("busy");
    const fails = async () => Promise.reject(busy);
    let n = 0;
    expect(await end(async () => (n++ === 0 ? back(2, []) : fails())), "read once, then no more: nobody knows").toBe(busy);
    expect(await end(async () => back(2, [2]), fails), "the season unread").toBe(busy);
    let m = 0;
    expect(await end(async () => (m++ === 0 ? fails() : back(2, []))), "read again since: no result, for sure").toBeNull();
  });

  it("gives up on a result that never comes, and shows nothing of a launch left", async () => {
    const log: string[] = [];
    follow([back(2, [])], log);
    await vi.runAllTimersAsync();
    expect(log.at(-1), "no longer waiting").toBe("2");
    const left: string[] = [];
    follow([back(2, [2])], left)();
    await vi.runAllTimersAsync();
    expect(left, "stopped before the answer").toEqual([]);
  });
});
