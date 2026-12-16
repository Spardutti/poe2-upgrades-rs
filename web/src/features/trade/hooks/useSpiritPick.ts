import { useCharacters } from "../../characters/hooks/useCharacters";
import type { Character, SpiritPick } from "../../characters/types/character";
import { spiritPickFor, withSpiritPick } from "../../characters/utils/spiritPick";

export interface SpiritPicker {
  pick: SpiritPick | null;
  save: (added: number) => void;
}

export function useSpiritPick(character: Character, slot: string): SpiritPicker {
  const { update } = useCharacters();
  return {
    pick: spiritPickFor(character, slot),
    save: (added) => update(withSpiritPick(character, { slot, added, myCode: character.myCode })),
  };
}
