import { describe, expect, it } from "vitest";
import { gain, slotGap } from "../test/gaps";
import { dollArea, farthestSlot, slotLabel } from "./dollLayout";

describe("dollLayout", () => {
  it("'Body Armour' is area 'bd' and 'Jewel 26725' is null", () => {
    expect([dollArea("Body Armour"), dollArea("Jewel 26725")]).toEqual(["bd", null]);
  });

  it("Flask 1 reads 'Life flask' and Jewel 26725 reads 'Jewel'", () => {
    expect([slotLabel("Flask 1"), slotLabel("Jewel 26725")]).toEqual(["Life flask", "Jewel"]);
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
