import type { Character } from "../types/character";
import { characterId } from "../utils/characterBook";

export function character(name: string, overrides: Partial<Character> = {}): Character {
  return {
    id: characterId(`id-${name}`),
    name,
    myCode: "my-code",
    targetCode: "target-code",
    itemSet: null,
    resistPenalty: null,
    ...overrides,
  };
}
