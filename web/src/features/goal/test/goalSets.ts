import type { Listing } from "../../trade/types/listing";
import type { GoalSet, SetItem } from "../types/goal";

export function setItem(slot: string, overrides: Partial<Listing> = {}): SetItem {
  const listing: Listing = {
    id: `id-${slot}`,
    query_id: "q",
    rarity: "Rare",
    name: `Best ${slot}`,
    base: "Gold Ring",
    properties: [],
    enchants: [],
    runes: [],
    your_runes: null,
    implicits: [],
    explicits: [],
    price: null,
    seller: "seller#1",
    hideout_token: "token",
    icon: null,
    item_level: 80,
    required_level: 60,
    item_text: `Rarity: Rare ${slot}`,
    ...overrides,
  };
  return { slot, listing, price: 1 };
}

export function goalSet(overrides: Partial<GoalSet> = {}): GoalSet {
  return {
    items: [setItem("Ring 1"), setItem("Helmet")],
    reached: 102,
    price: 2,
    gain: { dps_pct: -11, ehp_pct: 1.5, res_points: 0 },
    totals: [{ stat: "ColdRes", before: 73, after: 75, change: 2 }],
    attribute_flags: [],
    charm_slots: null,
    ...overrides,
  };
}
