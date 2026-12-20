import { describe, expect, it } from "vitest";
import { item } from "../test/gaps";
import { defenceStats, requirementText } from "./itemText";

describe("requirementText", () => {
  it("item level 70, level 52 and 28 Dex read 'Item level 70 · requires level 52, 28 Dex'", () => {
    const boots = item("Doom Stride", { item_level: 70, requirements: { level: 52, str: 0, dex: 28, int: 0 } });

    expect(requirementText(boots)).toBe("Item level 70 · requires level 52, 28 Dex");
  });

  it("no item level and no level, only 10 Str and 12 Int, read '10 Str, 12 Int'", () => {
    const ring = item("Ring", { item_level: null, requirements: { level: 0, str: 10, dex: 0, int: 12 } });

    expect(requirementText(ring)).toBe("10 Str, 12 Int");
  });

  it("an item with nothing reads an empty line", () => {
    expect(requirementText(item("Plain", { item_level: null, requirements: { level: 0, str: 0, dex: 0, int: 0 } }))).toBe("");
  });

  it("a level-1 base reads 'requires level 1'", () => {
    expect(requirementText(item("Low", { item_level: null, requirements: { level: 1, str: 0, dex: 0, int: 0 } }))).toBe("requires level 1");
  });
});

describe("defenceStats", () => {
  it("evasion 112 and ES 46 with no armour list two stats", () => {
    const boots = item("Doom Stride", { defences: { armour: 0, evasion: 112, energy_shield: 46 } });

    expect(defenceStats(boots)).toEqual([
      { label: "Evasion Rating", value: 112 },
      { label: "Energy Shield", value: 46 },
    ]);
  });

  it("armour of exactly 1 still shows", () => {
    expect(defenceStats(item("Thin", { defences: { armour: 1, evasion: 0, energy_shield: 0 } }))).toEqual([{ label: "Armour", value: 1 }]);
  });
});
