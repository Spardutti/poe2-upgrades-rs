import type { Character, SpiritPick } from "../types/character";

export interface WornChange {
  slots: string[];
  before: string;
  after: string;
}

/** A spirit pick for a slot that did not change is still not bought, so it follows the new code. */
export function withWornCode(character: Character, { slots, before, after }: WornChange): Character {
  const pick = character.spiritPick;
  const kept = pick && !slots.includes(pick.slot) ? moved(pick, before, after) : pick;
  return { ...character, myCode: after, spiritPick: kept };
}

export function undoWorn(character: Character, { before, after }: WornChange): Character | null {
  if (character.myCode !== after) {
    return null;
  }
  const pick = character.spiritPick;
  return { ...character, myCode: before, spiritPick: pick && moved(pick, after, before) };
}

function moved(pick: SpiritPick, from: string, to: string): SpiritPick {
  return pick.myCode === from ? { ...pick, myCode: to } : pick;
}

interface SavedCode {
  read: () => string;
  save: (before: string, after: string) => void;
}

/** Starts again when the code was changed meanwhile, so neither change is lost. */
export async function wearOnLatest({ read, save }: SavedCode, wear: (code: string) => Promise<string>): Promise<void> {
  let before = read();
  let after = await wear(before);
  while (read() !== before) {
    before = read();
    after = await wear(before);
  }
  save(before, after);
}
