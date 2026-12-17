import { useCharacters } from "../../characters/hooks/useCharacters";
import type { Character } from "../../characters/types/character";
import { avoidFor, withAvoid } from "../../characters/utils/avoid";

export interface Avoid {
  avoid: string[];
  setAvoid: (mods: string[]) => void;
}

export function useAvoid(character: Character, slot: string): Avoid {
  const { update } = useCharacters();
  return {
    avoid: avoidFor(character, slot),
    setAvoid: (mods) => update(withAvoid(character, slot, mods)),
  };
}
