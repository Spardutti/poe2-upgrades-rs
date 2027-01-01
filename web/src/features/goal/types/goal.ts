import type { ResistPenalty } from "../../../shared/types/resistPenalty";
import type { CharmSlotChange } from "../../trade/types/charmSlots";
import type { AttributeFlag, Budget, Currency, Gain, Progress, Sellers } from "../../trade/types/trade";
import type { Listing } from "../../trade/types/listing";
import type { StatChange } from "../../upgrade/types/outcome";

/** Mirrors the Rust `GoalForm`. */
export interface GoalForm {
  current_code: string;
  resist_penalty: ResistPenalty | null;
  template: string;
  total: number;
  slots: string[];
  league: string;
  budget: Budget | null;
  currency: Currency;
  sellers: Sellers;
}

export type GoalProgress = { step: "slot"; slot: string; progress: Progress } | { step: "sets"; progress: Progress };

export interface SetItem {
  slot: string;
  listing: Listing;
  price: number | null;
}

/** Mirrors the Rust `goal::GoalSet`. */
export interface GoalSet {
  items: SetItem[];
  reached: number;
  price: number | null;
  gain: Gain;
  totals: StatChange[];
  attribute_flags: AttributeFlag[];
  charm_slots: CharmSlotChange | null;
}

export type GoalReply =
  | { kind: "found"; sets: GoalSet[]; currency: Currency; wait_secs: number | null }
  | { kind: "out_of_reach"; most: number };

export type GoalResult = { kind: "empty" } | { kind: "stale" } | { kind: "done"; reply: GoalReply } | { kind: "failed"; message: string };

export type GoalMods = { kind: "ready"; mods: string[] } | { kind: "failed"; message: string };
