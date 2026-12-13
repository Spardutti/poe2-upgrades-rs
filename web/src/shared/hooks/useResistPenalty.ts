import type { ResistPenalty } from "../types/resistPenalty";
import { parseResistPenalty } from "../utils/resistPenalty";
import { useSavedCode } from "./useSavedCode";

/** The saved act penalty, shared by every screen; null keeps the build's own. */
export function useResistPenalty(): [ResistPenalty | null, (next: ResistPenalty | null) => void] {
  const [saved, save] = useSavedCode("resist-penalty");
  return [parseResistPenalty(saved), (next) => save(next ?? "")];
}
