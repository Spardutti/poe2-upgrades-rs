import { describe, expect, it } from "vitest";
import { characterStats } from "../test/gaps";
import { capShare, withChanges } from "./characterStats";

describe("withChanges", () => {
  it("fire res 61 → 75 and life 2104 → 2187 change only those two totals", () => {
    const before = characterStats({ fire_res: 61, life: 2104, cold_res: 75 });

    const after = withChanges(before, [
      { stat: "FireRes", before: 61, after: 75, change: 14 },
      { stat: "Life", before: 2104, after: 2187, change: 83 },
    ]);

    expect(after).toEqual({ ...before, fire_res: 75, life: 2187 });
  });

  it("30 more spirit also frees 30 spirit", () => {
    const before = characterStats({ spirit: 100, spirit_unreserved: -10 });

    const after = withChanges(before, [{ stat: "Spirit", before: 100, after: 130, change: 30 }]);

    expect([after.spirit, after.spirit_unreserved]).toEqual([130, 20]);
  });

  it("a DPS change has no total to move, so the stats stay as they are", () => {
    const before = characterStats();

    expect(withChanges(before, [{ stat: "CombinedDps", before: 100, after: 120, change: 20 }])).toEqual(before);
  });
});

describe("capShare", () => {
  it.each([
    { res: 75, share: 1 },
    { res: 76, share: 1 },
    { res: 30, share: 0.4 },
    { res: -12, share: 0 },
  ])("$res% res fills $share of the bar", ({ res, share }) => {
    expect(capShare(res)).toBe(share);
  });
});
