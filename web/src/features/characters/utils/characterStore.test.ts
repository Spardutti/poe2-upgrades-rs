import { describe, expect, it, vi } from "vitest";
import { character } from "../test/characters";
import { createCharacterStore, parseBook } from "./characterStore";

function memoryStorage(items: Record<string, string> = {}): Pick<Storage, "getItem" | "setItem"> {
  const saved = new Map(Object.entries(items));
  return {
    getItem: (key) => saved.get(key) ?? null,
    setItem: (key, value) => void saved.set(key, value),
  };
}

describe("createCharacterStore", () => {
  it("an empty storage reads as { characters: [], lastId: null }", () => {
    expect(createCharacterStore(memoryStorage()).read()).toEqual({ characters: [], lastId: null });
  });

  it("old my-build 'A' and target-build 'B' read as one character 'Character 1'", () => {
    const book = createCharacterStore(memoryStorage({ "my-build": "A", "target-build": "B" })).read();

    expect(book.characters.map(({ name, myCode, targetCode }) => [name, myCode, targetCode])).toEqual([
      ["Character 1", "A", "B"],
    ]);
  });

  it("old resist-penalty 'Act3' becomes that character's resistPenalty", () => {
    const store = createCharacterStore(memoryStorage({ "my-build": "A", "resist-penalty": "Act3" }));

    expect(store.read().characters[0]?.resistPenalty).toBe("Act3");
  });

  it("a saved book reads back equal and wins over the old codes", () => {
    const store = createCharacterStore(memoryStorage({ "my-build": "A" }));
    const sparky = character("Sparky");

    store.save({ characters: [sparky], lastId: sparky.id });

    expect(store.read()).toEqual({ characters: [sparky], lastId: sparky.id });
  });

  it("two reads without a save return the same object", () => {
    const store = createCharacterStore(memoryStorage({ "my-build": "A" }));

    expect(store.read()).toBe(store.read());
  });

  it("save notifies a subscribed listener once", () => {
    const store = createCharacterStore(memoryStorage());
    const listener = vi.fn();
    store.subscribe(listener);

    store.save({ characters: [], lastId: null });

    expect(listener).toHaveBeenCalledTimes(1);
  });
});

describe("parseBook", () => {
  it("'{oops' is null", () => {
    expect(parseBook("{oops")).toBeNull();
  });

  it("a character with a number for its name is null", () => {
    const json = JSON.stringify({ characters: [{ ...character("A"), name: 5 }], lastId: null });

    expect(parseBook(json)).toBeNull();
  });

  it("a character with penalty 'Act9' is null", () => {
    const json = JSON.stringify({ characters: [{ ...character("A"), resistPenalty: "Act9" }], lastId: null });

    expect(parseBook(json)).toBeNull();
  });

  it("a character with mustHave { Amulet: [3] } is null", () => {
    const json = JSON.stringify({ characters: [{ ...character("A"), mustHave: { Amulet: [3] } }], lastId: null });

    expect(parseBook(json)).toBeNull();
  });

  it("a character with mustHave { Amulet: ['# to Spirit'] } reads back", () => {
    const saved = { ...character("A"), mustHave: { Amulet: ["# to Spirit"] } };

    expect(parseBook(JSON.stringify({ characters: [saved], lastId: null }))).toEqual({ characters: [saved], lastId: null });
  });

  it("a character with avoid { Amulet: [3] } is null", () => {
    const json = JSON.stringify({ characters: [{ ...character("A"), avoid: { Amulet: [3] } }], lastId: null });

    expect(parseBook(json)).toBeNull();
  });

  it("a character with avoid { Amulet: ['#% to Chaos Resistance'] } reads back", () => {
    const saved = { ...character("A"), avoid: { Amulet: ["#% to Chaos Resistance"] } };

    expect(parseBook(JSON.stringify({ characters: [saved], lastId: null }))).toEqual({ characters: [saved], lastId: null });
  });

  it("a character with spiritPick { slot: 'Amulet', added: '49' } is null", () => {
    const pick = { slot: "Amulet", added: "49", myCode: "my-code" };
    const json = JSON.stringify({ characters: [{ ...character("A"), spiritPick: pick }], lastId: null });

    expect(parseBook(json)).toBeNull();
  });

  it("a character with spiritPick { slot: 'Amulet', added: 49 } reads back", () => {
    const saved = { ...character("A"), spiritPick: { slot: "Amulet", added: 49, myCode: "my-code" } };

    expect(parseBook(JSON.stringify({ characters: [saved], lastId: null }))).toEqual({ characters: [saved], lastId: null });
  });

  it("a character with an old spiritPick { slot: 'Amulet', needed: 51 } still loads", () => {
    const saved = { ...character("A"), spiritPick: { slot: "Amulet", needed: 51 } };

    expect(parseBook(JSON.stringify({ characters: [saved], lastId: null }))?.characters[0]?.name).toBe("A");
  });
});
