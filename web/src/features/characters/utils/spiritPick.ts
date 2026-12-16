import type { Character, SpiritPick } from "../types/character";

export function spiritPickFor(character: Character, slot: string): SpiritPick | null {
  const pick = character.spiritPick;
  return pick && pick.slot !== slot && pick.myCode === character.myCode ? pick : null;
}

export function withSpiritPick(character: Character, pick: SpiritPick | null): Character {
  return { ...character, spiritPick: pick };
}
