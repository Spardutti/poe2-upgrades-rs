import type { Character } from "../types/character";

export function mustHaveFor(character: Character, slot: string): string[] {
  return character.mustHave?.[slot] ?? [];
}

export function withMustHave(character: Character, slot: string, mods: string[]): Character {
  return { ...character, mustHave: { ...character.mustHave, [slot]: mods } };
}
