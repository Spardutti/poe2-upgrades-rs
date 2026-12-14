import type { Gain } from "../../trade/types/trade";

export type Rarity = "NORMAL" | "MAGIC" | "RARE" | "UNIQUE" | "RELIC";

export interface SlotItem {
  rarity: Rarity;
  name: string;
  base: string;
  base_level: number;
  item_type: string;
  enchants: string[];
  runes: string[];
  implicits: string[];
  explicits: string[];
  sub_type: string | null;
}

export type Placement = "scored" | "swap_only" | "no_socket" | "locked";

/** Mirrors the Rust `gear::SlotPair`. */
export interface SlotPair {
  slot: string;
  target_slot: string;
  yours: SlotItem | null;
  target: SlotItem | null;
  placement: Placement;
}

export type Gap =
  | { kind: "gain"; gain: Gain }
  | { kind: "nothing_there" }
  | { kind: "unplaced"; placement: Placement }
  | { kind: "cant_score"; message: string };

export interface SlotGap {
  pair: SlotPair;
  gap: Gap;
}

export interface GearForm {
  current_code: string;
  target_code: string;
  target_item_set: string | null;
  resist_penalty: string | null;
}

/** A doll slot; gap is null while PoB has not tried the target's item yet. */
export interface SlotView {
  pair: SlotPair;
  gap: Gap | null;
}

/** Mirrors the Rust `GearEvent`. */
export type GearEvent = { kind: "pairs"; pairs: SlotPair[] } | { kind: "gap"; index: number; gap: Gap };

export type GearState =
  | { kind: "comparing"; slots: SlotView[] }
  | { kind: "done"; slots: SlotView[] }
  | { kind: "failed"; message: string };
