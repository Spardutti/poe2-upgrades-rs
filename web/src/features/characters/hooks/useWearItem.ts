import { useState } from "react";
import { wearItem } from "../../gear/api/wear";
import type { Character } from "../types/character";
import { undoWorn, wearOnLatest, withWornCode, type WornChange } from "../utils/wornChange";
import { useCharacters } from "./useCharacters";
import type { ItemWearer, WornItem } from "./wearItemContext";

// Used above the slot page, which closes while the new build is compared and would forget the undo.
export function useWearItem(character: Character): ItemWearer {
  const { latest, update } = useCharacters();
  const [change, setChange] = useState<WornChange | null>(null);
  const undone = change && undoWorn(character, change);
  const now = (): Character => latest(character.id) ?? character;
  const save = (slots: string[], before: string, after: string): void => {
    const worn = { slots, before, after };
    update(withWornCode(now(), worn));
    setChange(worn);
  };
  return {
    wear: (items) => {
      const slots = items.map((item) => item.slot);
      return wearOnLatest({ read: () => now().myCode, save: (before, after) => save(slots, before, after) }, (code) => wearAll(code, items));
    },
    changedSlots: undone ? (change?.slots ?? []) : [],
    undo: () => {
      if (undone) {
        update(undone);
      }
    },
  };
}

async function wearAll(code: string, items: WornItem[]): Promise<string> {
  let worn = code;
  for (const { slot, itemText } of items) {
    worn = await wearItem({ code: worn, slot, item_text: itemText });
  }
  return worn;
}
