import type { Character } from "../types/character";

export function avoidFor(character: Character, slot: string): string[] {
  return character.avoid?.[slot] ?? [];
}

export function withAvoid(character: Character, slot: string, mods: string[]): Character {
  return { ...character, avoid: { ...character.avoid, [slot]: mods } };
}
