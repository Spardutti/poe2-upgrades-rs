import { expect, it } from "vitest";
import type { StatChange } from "../../upgrade/types/outcome";
import type { ScoredListing } from "../types/trade";
import { spiritAdded } from "./spiritAdded";

function upgrade(totals: StatChange[]): ScoredListing {
  return {
    listing: {
      id: "a",
      rarity: "Rare",
      name: "Doom Choker",
      base: "Gold Amulet",
      properties: [],
      enchants: [],
      runes: [],
      your_runes: null,
      implicits: [],
      explicits: [],
      price: null,
      seller: "seller#0001",
      query_id: "q",
      hideout_token: null,
      icon: null,
      item_level: null,
      required_level: null,
      item_text: "",
    },
    gain: { dps_pct: 0, ehp_pct: 0, res_points: 0 },
    flags: [],
    attribute_flags: [],
    slower: null,
    charm_slots: null,
    losses: [],
    totals,
    price: null,
  };
}

const adding = (spirit: number): ScoredListing =>
  upgrade([
    { stat: "Life", before: 500, after: 540, change: 40 },
    { stat: "Spirit", before: 100, after: 100 + spirit, change: spirit },
  ]);

it("a listing taking spirit from 100 to 149 adds 49", () => {
  expect(spiritAdded(adding(49))).toBe(49);
});

it("a listing with no Spirit row adds 0", () => {
  expect(spiritAdded(upgrade([]))).toBe(0);
});
