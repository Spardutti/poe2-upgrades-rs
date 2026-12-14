import type { ResistPenalty } from "../../../shared/types/resistPenalty";
import type { StatChange } from "../../upgrade/types/outcome";

export const SLOTS = [
  "Weapon 1",
  "Weapon 2",
  "Helmet",
  "Body Armour",
  "Gloves",
  "Boots",
  "Amulet",
  "Ring 1",
  "Ring 2",
  "Belt",
] as const;
export type Slot = (typeof SLOTS)[number];

export const CURRENCIES = ["exalted", "divine", "chaos"] as const;
export type Currency = (typeof CURRENCIES)[number];

export const SELLERS = ["instant_buyout", "all"] as const;
export type Sellers = (typeof SELLERS)[number];

export const BASE_MODES = ["similar", "exact", "any"] as const;
export type BaseMode = (typeof BASE_MODES)[number];

export interface Budget {
  max: number;
  currency: Currency;
}

export interface League {
  id: string;
  text: string;
}

export type LeagueList = { kind: "ready"; leagues: League[] } | { kind: "failed"; message: string };

export interface Price {
  amount: number;
  currency: string;
}

/** Mirrors the Rust `trade::Listing`. */
export interface Listing {
  id: string;
  rarity: string;
  name: string;
  base: string;
  /** The item's own stat lines, like "Energy Shield: 47". */
  properties: string[];
  enchants: string[];
  runes: string[];
  implicits: string[];
  explicits: string[];
  price: Price | null;
  seller: string;
  /** Set only on instant-buyout listings fetched while logged in. */
  hideout_token: string | null;
}

export interface TradeForm {
  current_code: string;
  target_code: string;
  slot: Slot;
  league: string;
  budget: Budget | null;
  currency: Currency;
  sellers: Sellers;
  /** Boots only: search for at least your boots' movement speed. */
  keep_move_speed: boolean;
  base: BaseMode;
  /** A lower base the user agreed to search in place of the target's own. */
  base_override: string | null;
  resist_penalty: ResistPenalty | null;
}

export interface BaseChoice {
  name: string;
  level: number;
}

/** Mirrors the Rust `trade::LowerBaseOffer`. */
export interface LowerBaseOffer {
  base: string;
  needs: number;
  level: number;
  lower: BaseChoice;
}

/** Mirrors the Rust `trade::SearchReply`. */
export type SearchReply = ({ kind: "done" } & TradeReport) | ({ kind: "lower_base" } & LowerBaseOffer);

export type TradeResult =
  | { kind: "empty" }
  | { kind: "stale" }
  | { kind: "done"; report: TradeReport }
  | { kind: "lowerBase"; offer: LowerBaseOffer; form: TradeForm }
  | { kind: "failed"; message: string };

export interface Gain {
  dps_pct: number;
  ehp_pct: number;
  res_points: number;
}

export type Element = "Fire" | "Cold" | "Lightning" | "Chaos";

export type ResistFlag = { LowersUncapped: Element } | { DropsBelowCap: Element };

/** Indexes into Board.upgrades. */
export interface Labels {
  best_dps: number | null;
  best_ehp: number | null;
  cheapest_dps: number | null;
  cheapest_ehp: number | null;
}

export type Attribute = "Str" | "Dex" | "Int";

export interface AttributeFlag {
  attribute: Attribute;
  needs: number;
  has: number;
}

export interface SpeedDrop {
  listing: number;
  yours: number;
}

export interface ScoredListing {
  listing: Listing;
  gain: Gain;
  flags: ResistFlag[];
  attribute_flags: AttributeFlag[];
  slower: SpeedDrop | null;
  /** Filled only for a copy of the target's unique. */
  losses: StatChange[];
  price: number | null;
}

export interface Unscored {
  listing: Listing;
  message: string;
}

/** Mirrors the Rust `trade::HiddenCounts`. */
export interface HiddenCounts {
  spirit_short: number;
  not_better: number;
  ehp_loss_too_big: number;
  dps_loss_too_big: number;
}

/** Mirrors the Rust `trade::Board`. */
export interface Board {
  currency: Currency;
  upgrades: ScoredListing[];
  labels: Labels;
  /** Upgrades that lose resistance; never labelled. */
  loses_res: ScoredListing[];
  hidden: HiddenCounts;
  cant_score: Unscored[];
}

/** Mirrors the Rust `trade::TradeReport`. */
export interface TradeReport {
  query_id: string;
  total: number;
  sort: "likeness" | "price";
  skipped_mods: string[];
  wait_secs: number | null;
  /** The unique's name when the search listed copies of the target's unique. */
  unique: string | null;
  board: Board;
}

export interface Progress {
  scored: number;
  total: number;
}

export type UpgradeSort = "gain" | "gain-per-price";
