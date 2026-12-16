import { expect, it } from "vitest";
import { character as makeCharacter } from "../test/characters";
import { spiritPickFor, withSpiritPick } from "./spiritPick";

const pick = { slot: "Amulet", added: 49, myCode: "my-code" };
const picked = withSpiritPick(makeCharacter("A"), pick);

it("a +49 pick in Amulet applies to Body Armour", () => {
  expect(spiritPickFor(picked, "Body Armour")).toEqual(pick);
});

it("a pick in Amulet does not apply to Amulet itself", () => {
  expect(spiritPickFor(picked, "Amulet")).toBeNull();
});

it("a pick made on an older build code is dropped", () => {
  expect(spiritPickFor({ ...picked, myCode: "new-code" }, "Body Armour")).toBeNull();
});

it("a character with no pick gives null", () => {
  expect(spiritPickFor(makeCharacter("A"), "Body Armour")).toBeNull();
});

it("withSpiritPick null clears a saved pick", () => {
  expect(spiritPickFor(withSpiritPick(picked, null), "Body Armour")).toBeNull();
});
