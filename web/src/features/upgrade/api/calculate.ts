import { invoke } from "@tauri-apps/api/core";
import type { ResistPenalty } from "../../../shared/types/resistPenalty";
import type { Outcome } from "../types/outcome";

/** Asks the Rust side; rejects with PoB's or the parser's error in plain words. */
export function calculate(code: string, item: string, resistPenalty: ResistPenalty | null): Promise<Outcome> {
  return invoke<Outcome>("calculate", { code, item, resistPenalty });
}
