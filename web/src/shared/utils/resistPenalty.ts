import { RESIST_PENALTIES, type ResistPenalty } from "../types/resistPenalty";

export function parseResistPenalty(saved: string): ResistPenalty | null {
  return RESIST_PENALTIES.find((penalty) => penalty.value === saved)?.value ?? null;
}
