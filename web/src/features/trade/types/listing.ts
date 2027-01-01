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
  /** The item as the buyer gets it, in the game's copy format. */
  item_text: string;
}
