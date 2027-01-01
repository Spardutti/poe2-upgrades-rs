import type { Character } from "../types/character";

export interface WornChange {
  slot: string;
  before: string;
  after: string;
}

export function undoWorn(character: Character, change: WornChange): Character | null {
  return character.myCode === change.after ? { ...character, myCode: change.before } : null;
}
