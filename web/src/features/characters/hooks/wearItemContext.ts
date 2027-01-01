import { createContext } from "react";

export interface WornItem {
  slot: string;
  itemText: string;
}

export interface ItemWearer {
  wear: (items: WornItem[]) => Promise<void>;
  changedSlots: string[];
  undo: () => void;
}

export const WearItem = createContext<ItemWearer | null>(null);
