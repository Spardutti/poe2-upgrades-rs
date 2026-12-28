import { describe, expect, it } from "vitest";
import type { Gap } from "../types/gear";
import { gapChips, gapLine } from "./gapText";

function gain(dps_pct: number, ehp_pct: number): Gap {
  return { kind: "gain", gain: { dps_pct, ehp_pct, res_points: 0 } };
}

describe("gapLine", () => {
  it.each([
    { gap: gain(41, 4), unique: false, line: "Target's item: +41% DPS, +4% EHP" },
    { gap: gain(2, -3), unique: true, line: "Target's item: +2% DPS, -3% EHP (unique)" },
    { gap: gain(0, 12.04), unique: false, line: "Target's item: +12% EHP, +0% DPS" },
    { gap: gain(0.25, 0), unique: false, line: "Target's item: +0.3% DPS, +0% EHP" },
    { gap: { kind: "nothing_there" }, unique: false, line: "No target item to compare" },
    { gap: { kind: "unplaced", placement: "swap_only" }, unique: false, line: "PoB counts your main set only" },
    { gap: { kind: "unplaced", placement: "no_socket" }, unique: false, line: "No free jewel socket in your tree" },
    { gap: { kind: "cant_score", message: "PoB timed out" }, unique: false, line: "Can't compare: PoB timed out" },
  ] satisfies { gap: Gap; unique: boolean; line: string }[])("$line", ({ gap, unique, line }) => {
    expect(gapLine(gap, unique)).toBe(line);
  });
});

describe("gapChips", () => {
  it("dps 41, ehp 4 is two gain tags, DPS first", () => {
    expect(gapChips(gain(41, 4))).toEqual([
      { text: "+41% DPS", tone: "gain" },
      { text: "+4% EHP", tone: "gain" },
    ]);
  });

  it("dps 0, ehp 2.8 shows the EHP gain first and DPS 0 as flat", () => {
    expect(gapChips(gain(0, 2.8))).toEqual([
      { text: "+2.8% EHP", tone: "gain" },
      { text: "+0% DPS", tone: "flat" },
    ]);
  });

  it("dps -5, ehp -3 shows -3% EHP first, both as losses", () => {
    expect(gapChips(gain(-5, -3)).map((chip) => chip.tone)).toEqual(["loss", "loss"]);
  });

  it("dps 0.01, ehp 0 is one Same tag", () => {
    expect(gapChips(gain(0.01, 0))).toEqual([{ text: "Same", tone: "flat" }]);
  });

  it("nothing_there has no tags", () => {
    expect(gapChips({ kind: "nothing_there" })).toEqual([]);
  });
});
