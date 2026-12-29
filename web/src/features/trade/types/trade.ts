import type { ResistPenalty } from "../../../shared/types/resistPenalty";
import type { StatChange } from "../../upgrade/types/outcome";
import type { CharmSlotChange } from "./charmSlots";
import type { ListedReport } from "./listed";

export const CURRENCIES = ["exalted", "divine", "chaos"] as const;
export type Currency = (typeof CURRENCIES)[number];

export type Sellers = "instant_buyout" | "all";

export type BaseMode = "similar" | "exact" | "any";
export type UniqueMode = "copies" | "rares";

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
  /** The search that found it; travel to the hideout needs it. */
  query_id: string;
  rarity: string;
  name: string;
  base: string;
  /** The item's own stat lines, like "Energy Shield: 47". */
  properties: string[];
  enchants: string[];
  runes: string[];
  your_runes: string[] | null;
  implicits: string[];
  explicits: string[];
  price: Price | null;
  seller: string;
  /** Set only on instant-buyout listings fetched while logged in. */
  hideout_token: string | null;
  icon: string | null;
  item_level: number | null;
  required_level: number | null;
}

export interface TradeForm {
  current_code: string;
  target_code: string;
  slot: string;
  target_slot: string | null;
  target_item_set: string | null;
  league: string;
  budget: Budget | null;
  currency: Currency;
  sellers: Sellers;
  /** Boots only: search for at least your boots' movement speed. */
  keep_move_speed: boolean;
  keep_skills: boolean;
  base: BaseMode;
  unique_mode: UniqueMode;
  /** A lower base the user agreed to search in place of the target's own. */
  base_override: string | null;
  resist_penalty: ResistPenalty | null;
  must_have: string[];
  avoid: string[];
  spirit_needed: number | null;
  /** Score listings as if your slot were empty. */
  ignore_equipped: boolean;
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
export type SearchReply =
  | ({ kind: "done" } & TradeReport)
  | ({ kind: "lower_base" } & LowerBaseOffer)
  | ({ kind: "listed" } & ListedReport);

export type TradeResult =
  | { kind: "empty" }
  | { kind: "stale" }
  | { kind: "done"; report: TradeReport }
  | { kind: "lowerBase"; offer: LowerBaseOffer; form: TradeForm }
  | { kind: "listed"; report: ListedReport }
  | { kind: "failed"; message: string; form: TradeForm };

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
  charm_slots: CharmSlotChange | null;
  /** Filled only for a copy of the target's unique. */
  losses: StatChange[];
  /** Every stat before and after, as PoB scored the listing. */
  totals: StatChange[];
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
  /** Spirit the target build reserves that yours lacks; null when nothing is missing. */
  spirit_gap: number | null;
  empty_slot: boolean;
  board: Board;
}

export interface Progress {
  scored: number;
  total: number;
}

export type ResultSort = "gain" | "price" | "dps" | "ehp" | "res" | "value";

export type SpiritGap = { kind: "ready"; gap: number } | { kind: "failed"; message: string };

export type MustHaveOptions = { kind: "ready"; mods: string[] } | { kind: "failed"; message: string };
