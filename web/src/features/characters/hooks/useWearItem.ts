import { useState } from "react";
import { wearItem } from "../../gear/api/wear";
import type { Character } from "../types/character";
import { undoWorn, type WornChange } from "../utils/wornChange";
import { useCharacters } from "./useCharacters";
import type { ItemWearer } from "./wearItemContext";

// Used above the slot page, which closes while the new build is compared and would forget the undo.
export function useWearItem(character: Character): ItemWearer {
  const { edit } = useCharacters();
  const [change, setChange] = useState<WornChange | null>(null);
  const before = change && undoWorn(character, change);
  return {
    wear: async (slot, itemText) => {
      const after = await wearItem({ code: character.myCode, slot, item_text: itemText });
      edit(character.id, (saved) => ({ ...saved, myCode: after }));
      setChange({ slot, before: character.myCode, after });
    },
    changedSlot: before ? (change?.slot ?? null) : null,
    undo: () => {
      if (before) {
        edit(character.id, (saved) => ({ ...saved, myCode: before.myCode }));
      }
    },
  };
}
