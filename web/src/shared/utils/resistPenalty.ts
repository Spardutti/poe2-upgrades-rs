import { RESIST_PENALTIES, type ResistPenalty } from "../types/resistPenalty";

/** Saved text back to a penalty; anything else, including "", is null. */
export function parseResistPenalty(saved: string): ResistPenalty | null {
  return RESIST_PENALTIES.find((penalty) => penalty.value === saved)?.value ?? null;
}
