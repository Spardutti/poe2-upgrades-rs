import type { SlotView } from "../../gear/types/gear";

export const MAX_SLOTS = 4;

export function goalSlots(_views: SlotView[]): string[] {
  throw new Error("stub");
}

export function goalProblem(_fields: { template: string | null; total: string; slots: string[]; max: string }): string | null {
  throw new Error("stub");
}
