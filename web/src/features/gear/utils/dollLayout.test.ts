import { describe, expect, it } from "vitest";
import { gain, slotGap } from "../test/gaps";
import { bandGroups, dollArea, farthestSlot, slotLabel } from "./dollLayout";

const nothing = { kind: "nothing_there" } as const;

describe("dollLayout", () => {
  it("'Body Armour' is area 'bd' and 'Jewel 26725' is null", () => {
    expect([dollArea("Body Armour"), dollArea("Jewel 26725")]).toEqual(["bd", null]);
  });

  it("Flask 1 reads 'Life flask' and Jewel 26725 reads 'Jewel'", () => {
    expect([slotLabel("Flask 1"), slotLabel("Jewel 26725")]).toEqual(["Life flask", "Jewel"]);
  });

  it("Charm 1, Charm 2 and a locked Charm 3 group under 'Charms · belt has 2 of 3'", () => {
    const gaps = [slotGap("Charm 1", nothing), slotGap("Charm 2", nothing), slotGap("Charm 3", nothing, "locked")];

    expect(bandGroups(gaps).map((group) => [group.caption, group.gaps.length])).toEqual([
      ["Charms · belt has 2 of 3", 3],
    ]);
  });

  it("jewels keep their pair order", () => {
    const gaps = [slotGap("Jewel 9", nothing), slotGap("Jewel 2", nothing)];

    expect(bandGroups(gaps)[0]?.gaps.map((gap) => gap.pair.slot)).toEqual(["Jewel 9", "Jewel 2"]);
  });

  it("groups come swap, flasks, charms, jewels; the ten doll slots are left out", () => {
    const gaps = ["Jewel 1", "Charm 1", "Helmet", "Flask 1", "Weapon 1 Swap"].map((slot) => slotGap(slot, nothing));

    expect(bandGroups(gaps).map((group) => group.caption)).toEqual([
      "Weapon swap",
      "Flasks",
      "Charms · belt has 1 of 1",
      "Jewels in your passive tree",
    ]);
  });

  it("farthestSlot of Boots +12% EHP and Weapon 1 +41% DPS is Weapon 1", () => {
    const gaps = [slotGap("Boots", gain(0, 12)), slotGap("Weapon 1", gain(41, 4))];

    expect(farthestSlot(gaps)?.pair.slot).toBe("Weapon 1");
  });

  it("farthestSlot is null when no slot gains", () => {
    const gaps = [slotGap("Weapon 1 Swap", { kind: "unplaced", placement: "swap_only" }), slotGap("Ring 2", gain(-1, -3))];

    expect(farthestSlot(gaps)).toBeNull();
  });
});
