import { describe, expect, it } from "vitest";
import { character as makeCharacter } from "../test/characters";
import { avoidFor, withAvoid } from "./avoid";

const character = makeCharacter("A");

describe("avoid", () => {
  it("a character saved with no avoid gives [] for Body Armour", () => {
    expect(avoidFor(character, "Body Armour")).toEqual([]);
  });

  it("saving Amulet leaves Body Armour's ['#% to Chaos Resistance'] as it was", () => {
    const armour = withAvoid(character, "Body Armour", ["#% to Chaos Resistance"]);

    const both = withAvoid(armour, "Amulet", ["# to maximum Life"]);

    expect(both.avoid).toEqual({ "Body Armour": ["#% to Chaos Resistance"], Amulet: ["# to maximum Life"] });
  });
});
