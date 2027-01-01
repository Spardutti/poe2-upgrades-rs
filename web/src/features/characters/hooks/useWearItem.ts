import { useState } from "react";
import { wearItem } from "../../gear/api/wear";
import type { Character } from "../types/character";
import { undoWorn, wearOnLatest, withWornCode, type WornChange } from "../utils/wornChange";
import { useCharacters } from "./useCharacters";
import type { ItemWearer } from "./wearItemContext";

// Used above the slot page, which closes while the new build is compared and would forget the undo.
export function useWearItem(character: Character): ItemWearer {
  const { latest, update } = useCharacters();
  const [change, setChange] = useState<WornChange | null>(null);
  const undone = change && undoWorn(character, change);
  const now = (): Character => latest(character.id) ?? character;
  const save = (slot: string, before: string, after: string): void => {
    const worn = { slot, before, after };
    update(withWornCode(now(), worn));
    setChange(worn);
  };
  return {
    wear: (slot, itemText) =>
      wearOnLatest(
        { read: () => now().myCode, save: (before, after) => save(slot, before, after) },
        (code) => wearItem({ code, slot, item_text: itemText }),
      ),
    changedSlot: undone ? (change?.slot ?? null) : null,
    undo: () => {
      if (undone) {
        update(undone);
      }
    },
  };
}
