import { expect, test } from "vitest";
import type { Labels, ScoredListing } from "../types/trade";
import { pickBadges } from "./pickBadges";

function upgrade(id: string): ScoredListing {
  return {
    listing: {
      id,
      rarity: "Rare",
      name: id,
      base: "Jade Tiara",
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
    totals: [],
    price: 1,
  };
}

const upgrades = [upgrade("a"), upgrade("b"), upgrade("c")];

test("best_dps 0 and cheapest_dps 0 give 'a' both titles in card order", () => {
  const labels: Labels = { best_dps: 0, best_ehp: 1, cheapest_dps: 0, cheapest_ehp: 1 };
  const badges = pickBadges(labels, upgrades);
  expect([badges.get("a"), badges.get("b"), badges.get("c")]).toEqual([
    ["Best DPS", "Cheapest DPS"],
    ["Best EHP", "Cheapest EHP"],
    undefined,
  ]);
});

test("all labels null give no badges", () => {
  const labels: Labels = { best_dps: null, best_ehp: null, cheapest_dps: null, cheapest_ehp: null };
  expect(pickBadges(labels, upgrades).size).toBe(0);
});
