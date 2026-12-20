import type { SlotView } from "../types/gear";
import { slotLabel } from "./dollLayout";

export function matchesSlot(view: SlotView, query: string): boolean {
  const { slot, yours } = view.pair;
  const words = [slotLabel(slot), yours?.name ?? "", yours?.base ?? ""].join(" ").toLowerCase();
  return words.includes(query.trim().toLowerCase());
}
