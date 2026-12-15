import { describe, expect, it } from "vitest";
import { character as makeCharacter } from "../test/characters";
import { mustHaveFor, withMustHave } from "./mustHave";

const character = makeCharacter("A");

describe("mustHave", () => {
  it("a character saved with no mustHave gives [] for Body Armour", () => {
    expect(mustHaveFor(character, "Body Armour")).toEqual([]);
  });

  it("saving ['# to Spirit'] on Body Armour reads it back", () => {
    const saved = withMustHave(character, "Body Armour", ["# to Spirit"]);

    expect(mustHaveFor(saved, "Body Armour")).toEqual(["# to Spirit"]);
  });

  it("saving Amulet leaves Body Armour's ['# to Spirit'] as it was", () => {
    const armour = withMustHave(character, "Body Armour", ["# to Spirit"]);

    const both = withMustHave(armour, "Amulet", ["# to maximum Life"]);

    expect(both.mustHave).toEqual({ "Body Armour": ["# to Spirit"], Amulet: ["# to maximum Life"] });
  });
});
