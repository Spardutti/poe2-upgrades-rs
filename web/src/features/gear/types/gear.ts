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
  item_level: number | null;
  defences: ItemDefences;
  requirements: ItemRequirements;
}

/** The item's own defences as its tooltip shows them; 0 when it has none. */
export interface ItemDefences {
  armour: number;
  evasion: number;
  energy_shield: number;
}

export interface ItemRequirements {
  level: number;
  str: number;
  dex: number;
  int: number;
}

/** Mirrors the Rust `pob::CharacterStats`; movement_speed is the % increase, 20 for 20%. */
export interface CharacterStats {
  life: number;
  energy_shield: number;
  mana: number;
  spirit: number;
  spirit_unreserved: number;
  evasion: number;
  armour: number;
  movement_speed: number;
  fire_res: number;
  cold_res: number;
  lightning_res: number;
  chaos_res: number;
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
export type GearEvent =
  | { kind: "pairs"; pairs: SlotPair[] }
  | { kind: "stats"; stats: CharacterStats }
  | { kind: "gap"; index: number; gap: Gap };

export type GearState =
  | { kind: "comparing"; slots: SlotView[]; stats: CharacterStats | null }
  | { kind: "done"; slots: SlotView[]; stats: CharacterStats | null }
  | { kind: "failed"; message: string };
