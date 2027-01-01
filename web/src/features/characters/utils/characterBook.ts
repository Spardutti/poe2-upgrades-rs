import type { Character, CharacterBook, CharacterDraft, CharacterId } from "../types/character";

export function characterId(id: string): CharacterId {
  return id as CharacterId;
}

export function newCharacterId(): CharacterId {
  return characterId(crypto.randomUUID());
}

export function addCharacter(book: CharacterBook, draft: CharacterDraft, id: CharacterId): CharacterBook {
  return { characters: [...book.characters, { ...draft, id }], lastId: id };
}

export function updateCharacter(book: CharacterBook, character: Character): CharacterBook {
  const characters = book.characters.map((saved) => (saved.id === character.id ? character : saved));
  return { ...book, characters };
}

export function editCharacter(book: CharacterBook, id: CharacterId, edit: (character: Character) => Character): CharacterBook {
  const characters = book.characters.map((saved) => (saved.id === id ? edit(saved) : saved));
  return { ...book, characters };
}

export function selectCharacter(book: CharacterBook, id: CharacterId): CharacterBook {
  return book.characters.some((saved) => saved.id === id) ? { ...book, lastId: id } : book;
}

export function currentCharacter(book: CharacterBook): Character | null {
  return book.characters.find((saved) => saved.id === book.lastId) ?? book.characters[0] ?? null;
}
