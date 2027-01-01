import { useSyncExternalStore } from "react";
import type { Character, CharacterBook, CharacterDraft, CharacterId } from "../types/character";
import { addCharacter, currentCharacter, newCharacterId, selectCharacter, updateCharacter } from "../utils/characterBook";
import { createCharacterStore } from "../utils/characterStore";

export interface Characters {
  book: CharacterBook;
  current: Character | null;
  add: (draft: CharacterDraft) => void;
  update: (character: Character) => void;
  /** The character as saved this moment, for work that started before the last render. */
  latest: (id: CharacterId) => Character | null;
  select: (id: CharacterId) => void;
}

const store = createCharacterStore(localStorage);

export function useCharacters(): Characters {
  const book = useSyncExternalStore(store.subscribe, store.read);
  return {
    book,
    current: currentCharacter(book),
    add: (draft) => store.save(addCharacter(store.read(), draft, newCharacterId())),
    update: (character) => store.save(updateCharacter(store.read(), character)),
    latest: (id) => store.read().characters.find((saved) => saved.id === id) ?? null,
    select: (id) => store.save(selectCharacter(store.read(), id)),
  };
}
