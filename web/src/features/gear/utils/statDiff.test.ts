import { describe, expect, it } from "vitest";
import { item } from "../test/gaps";
import { modLabel, statRows } from "./statDiff";

const doom = item("Doom Stride", {
  explicits: ["+45 to maximum Life", "+22% to Fire Resistance", "20% increased Movement Speed"],
  defences: { armour: 0, evasion: 112, energy_shield: 46 },
  requirements: { level: 52, str: 0, dex: 28, int: 0 },
});
const storm = item("Storm Track", {
  explicits: ["+112 to maximum Life", "+41% to Lightning Resistance", "30% increased Movement Speed"],
  defences: { armour: 0, evasion: 160, energy_shield: 70 },
  requirements: { level: 65, str: 0, dex: 41, int: 0 },
});

describe("statRows", () => {
  it("Doom Stride against Storm Track lists defences, every mod either rolls, then requirements; armour 0 on both is left out", () => {
    expect(statRows(doom, storm)).toEqual([
      { label: "Evasion Rating", yours: 112, target: 160, unit: "" },
      { label: "Energy Shield", yours: 46, target: 70, unit: "" },
      { label: "Maximum life", yours: 45, target: 112, unit: "" },
      { label: "Fire resistance", yours: 22, target: 0, unit: "%" },
      { label: "Increased movement speed", yours: 20, target: 30, unit: "%" },
      { label: "Lightning resistance", yours: 0, target: 41, unit: "%" },
      { label: "Required level", yours: 52, target: 65, unit: "" },
      { label: "Required Dexterity", yours: 28, target: 41, unit: "" },
    ]);
  });

  it("two life lines on one item add up to one row", () => {
    const twice = item("Twice", { explicits: ["+30 to maximum Life", "+12 to maximum Life"] });

    expect(statRows(twice, null).find((row) => row.label === "Maximum life")).toEqual({ label: "Maximum life", yours: 42, target: 0, unit: "" });
  });

  it("a line with two numbers is left out", () => {
    const adds = item("Adds", { explicits: ["Adds 5 to 10 Fire Damage"] });

    expect(statRows(adds, null)).toEqual([]);
  });

  it("a flat '+60 to Armour' mod gets its own label next to the Armour defence", () => {
    const plate = item("Plate", { explicits: ["+60 to Armour"], defences: { armour: 450, evasion: 0, energy_shield: 0 } });

    expect(statRows(plate, null).map((row) => row.label)).toEqual(["Armour", "Armour (mod)"]);
  });

  it("+0.1% and +0.2% of one stat add up to 0.3, with no float noise", () => {
    const tiny = item("Tiny", { explicits: ["+0.1% to Fire Resistance", "+0.2% to Fire Resistance"] });

    expect(statRows(tiny, null)[0]?.yours).toBe(0.3);
  });

  it("an empty slot against nothing has no rows", () => {
    expect(statRows(null, null)).toEqual([]);
  });
});

describe("modLabel", () => {
  it.each([
    { stat: "+#% to fire resistance", label: "Fire resistance" },
    { stat: "#% increased movement speed", label: "Increased movement speed" },
    { stat: "+# to spirit", label: "Spirit" },
  ])("$stat reads $label", ({ stat, label }) => {
    expect(modLabel(stat)).toBe(label);
  });
});
