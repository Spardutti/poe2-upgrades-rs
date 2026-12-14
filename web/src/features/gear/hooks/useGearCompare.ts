import { useEffect, useSyncExternalStore } from "react";
import type { Character } from "../../characters/types/character";
import { compareGear } from "../api/gear";
import type { GearForm, GearState } from "../types/gear";
import { createGearCache } from "../utils/gearCache";
import { createSavedGaps } from "../utils/savedGaps";

export interface GearCompare {
  state: GearState;
  retry: () => void;
}

const cache = createGearCache(compareGear, createSavedGaps(localStorage));

export function useGearCompare(character: Character): GearCompare {
  const form: GearForm = {
    current_code: character.myCode,
    target_code: character.targetCode,
    target_item_set: character.itemSet?.id ?? null,
    resist_penalty: character.resistPenalty,
  };
  const key = JSON.stringify(form);
  // Keyed on the form text: a new character object with the same inputs must not compare again.
  useEffect(() => cache.start(key, form), [key]);
  const state = useSyncExternalStore(cache.subscribe, () => cache.read(key));
  return { state, retry: () => cache.retry(key, form) };
}
