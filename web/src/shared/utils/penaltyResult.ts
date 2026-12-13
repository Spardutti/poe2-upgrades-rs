import type { ResistPenalty } from "../types/resistPenalty";

export interface RanWith<T> {
  penalty: ResistPenalty | null;
  result: T;
}

export function resultFor<T>(ran: RanWith<T>, current: ResistPenalty | null, empty: T): T {
  return ran.penalty === current ? ran.result : empty;
}
