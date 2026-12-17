import { parseResistPenalty } from "../../../shared/utils/resistPenalty";
import type { Character, CharacterBook, ItemSetChoice, SpiritPick } from "../types/character";
import { characterId } from "./characterBook";

export interface CharacterStore {
  read: () => CharacterBook;
  save: (book: CharacterBook) => void;
  subscribe: (listener: () => void) => () => void;
}

type BookStorage = Pick<Storage, "getItem" | "setItem">;

const BOOK_KEY = "characters";
const EMPTY: CharacterBook = { characters: [], lastId: null };

/** Like the old code store; until the first save, the old my-build and target-build codes read as one character. */
export function createCharacterStore(storage: BookStorage): CharacterStore {
  const listeners = new Set<() => void>();
  let last: { json: string | null; book: CharacterBook } | null = null;
  return {
    read: () => {
      const json = storage.getItem(BOOK_KEY);
      if (last?.json !== json) {
        last = { json, book: parseBook(json) ?? oldCodesBook(storage) };
      }
      return last.book;
    },
    save: (book) => {
      storage.setItem(BOOK_KEY, JSON.stringify(book));
      listeners.forEach((listener) => listener());
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

export function parseBook(json: string | null): CharacterBook | null {
  if (json === null) {
    return null;
  }
  try {
    const value: unknown = JSON.parse(json);
    return isBook(value) ? value : null;
  } catch {
    return null;
  }
}

function oldCodesBook(storage: BookStorage): CharacterBook {
  const myCode = storage.getItem("my-build") ?? "";
  const targetCode = storage.getItem("target-build") ?? "";
  if (myCode === "" && targetCode === "") {
    return EMPTY;
  }
  const id = characterId("character-1");
  const resistPenalty = parseResistPenalty(storage.getItem("resist-penalty") ?? "");
  const character: Character = { id, name: "Character 1", myCode, targetCode, itemSet: null, resistPenalty };
  return { characters: [character], lastId: id };
}

function isBook(value: unknown): value is CharacterBook {
  if (typeof value !== "object" || value === null || !("characters" in value) || !("lastId" in value)) {
    return false;
  }
  const { characters, lastId } = value;
  return Array.isArray(characters) && characters.every(isCharacter) && (lastId === null || typeof lastId === "string");
}

function isCharacter(value: unknown): value is Character {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  if (!("id" in value && "name" in value && "myCode" in value && "targetCode" in value)) {
    return false;
  }
  if (!("resistPenalty" in value && "itemSet" in value)) {
    return false;
  }
  const strings = [value.id, value.name, value.myCode, value.targetCode].every((field) => typeof field === "string");
  const penalty = value.resistPenalty === null || parseResistPenalty(String(value.resistPenalty)) !== null;
  const mustHave = !("mustHave" in value) || isModsBySlot(value.mustHave);
  const avoid = !("avoid" in value) || isModsBySlot(value.avoid);
  const spiritPick = !("spiritPick" in value) || value.spiritPick === null || isSpiritPick(value.spiritPick)
    || isOldSpiritPick(value.spiritPick);
  return strings && penalty && mustHave && avoid && spiritPick && (value.itemSet === null || isItemSet(value.itemSet));
}

/** Picks saved on 2026-12-16 before `added` held a `needed` that goes stale; they load and are never applied. */
function isOldSpiritPick(value: unknown): boolean {
  return typeof value === "object" && value !== null && "needed" in value && !("myCode" in value);
}

function isSpiritPick(value: unknown): value is SpiritPick {
  return typeof value === "object" && value !== null && "slot" in value && "added" in value && "myCode" in value
    && typeof value.slot === "string" && typeof value.added === "number" && typeof value.myCode === "string";
}

function isModsBySlot(value: unknown): value is Record<string, string[]> {
  return typeof value === "object" && value !== null
    && Object.values(value).every((lines) => Array.isArray(lines) && lines.every((line) => typeof line === "string"));
}

function isItemSet(value: unknown): value is ItemSetChoice {
  return typeof value === "object" && value !== null && "id" in value && "title" in value
    && typeof value.id === "string" && typeof value.title === "string";
}

