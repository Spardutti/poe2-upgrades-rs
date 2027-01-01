import { createContext } from "react";

export interface ItemWearer {
  wear: (slot: string, itemText: string) => Promise<void>;
  changedSlot: string | null;
  undo: () => void;
}

export const WearItem = createContext<ItemWearer | null>(null);
