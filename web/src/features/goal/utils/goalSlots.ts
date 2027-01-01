import type { SlotView } from "../../gear/types/gear";
import { dollArea } from "../../gear/utils/dollLayout";
import { maxSpendProblem } from "../../trade/utils/maxSpend";

export const MAX_SLOTS = 4;

/** Armour, jewellery and the weapons you hold; an empty weapon slot has nothing to start a search from. */
export function goalSlots(views: SlotView[]): string[] {
  return views
    .filter(({ pair }) => dollArea(pair.slot) !== null && !(pair.slot.startsWith("Weapon ") && pair.yours === null))
    .map(({ pair }) => pair.slot);
}

export function goalProblem({ template, total, slots, max }: { template: string | null; total: string; slots: string[]; max: string }): string | null {
  if (slots.length === 0) {
    return "Tick at least 1 slot to change";
  }
  if (slots.length > MAX_SLOTS) {
    return `Tick at most ${MAX_SLOTS} slots`;
  }
  if (template === null) {
    return "Pick the mod you want";
  }
  const amount = Number(total);
  if (!(Number.isFinite(amount) && amount > 0)) {
    return "The total needs a number above 0, like 100";
  }
  return maxSpendProblem(max);
}
