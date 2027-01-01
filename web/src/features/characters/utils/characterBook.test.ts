import { describe, expect, it } from "vitest";
import { character } from "../test/characters";
import type { CharacterBook } from "../types/character";
import { addCharacter, characterId, currentCharacter, editCharacter, selectCharacter, updateCharacter } from "./characterBook";

const sparky = character("Sparky");
const hexbrand = character("Hexbrand");
const both: CharacterBook = { characters: [sparky, hexbrand], lastId: null };

describe("characterBook", () => {
  it("adding Hexbrand after Sparky keeps the order and makes Hexbrand the last visited", () => {
    const { id: _, ...draft } = hexbrand;

    const book = addCharacter({ characters: [sparky], lastId: sparky.id }, draft, hexbrand.id);

    expect([book.characters.map((c) => c.name), book.lastId]).toEqual([["Sparky", "Hexbrand"], hexbrand.id]);
  });

  it("renaming Sparky to 'Sparky II' keeps the order", () => {
    const book = updateCharacter(both, { ...sparky, name: "Sparky II" });

    expect(book.characters.map((c) => c.name)).toEqual(["Sparky II", "Hexbrand"]);
  });

  it("editing Hexbrand's code changes it as saved and leaves Sparky", () => {
    const book = editCharacter(both, hexbrand.id, (saved) => ({ ...saved, myCode: `${saved.myCode}+boots` }));

    expect(book).toEqual({ ...both, characters: [sparky, { ...hexbrand, myCode: `${hexbrand.myCode}+boots` }] });
  });

  it("selecting Hexbrand makes it the last visited", () => {
    expect(selectCharacter(both, hexbrand.id).lastId).toBe(hexbrand.id);
  });

  it("selecting an id not in the book keeps lastId unchanged", () => {
    expect(selectCharacter(both, characterId("gone")).lastId).toBeNull();
  });

  it("currentCharacter with lastId null returns the first character, Sparky", () => {
    expect(currentCharacter(both)?.name).toBe("Sparky");
  });

  it("currentCharacter follows lastId to Hexbrand", () => {
    expect(currentCharacter({ ...both, lastId: hexbrand.id })?.name).toBe("Hexbrand");
  });

  it("currentCharacter of an empty book is null", () => {
    expect(currentCharacter({ characters: [], lastId: null })).toBeNull();
  });
});
