import { useCharacters } from "../../characters/hooks/useCharacters";
import type { Character } from "../../characters/types/character";
import { mustHaveFor, withMustHave } from "../../characters/utils/mustHave";

export interface MustHave {
  mustHave: string[];
  setMustHave: (mods: string[]) => void;
}

export function useMustHave(character: Character, slot: string): MustHave {
  const { update } = useCharacters();
  return {
    mustHave: mustHaveFor(character, slot),
    setMustHave: (mods) => update(withMustHave(character, slot, mods)),
  };
}
