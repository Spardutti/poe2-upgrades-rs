import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import type { ScoredListing, TradeReport } from "../types/trade";
import { BoardView } from "./BoardView";

function upgrade(id: string): ScoredListing {
  return {
    listing: {
      id,
      rarity: "Rare",
      name: id,
      base: "Flax Sandals",
      properties: [],
      enchants: [],
      runes: [],
      implicits: [],
      explicits: [],
      price: null,
      seller: "seller#0001",
      hideout_token: null,
    },
    gain: { dps_pct: 0, ehp_pct: 5, res_points: -3 },
    flags: [{ DropsBelowCap: "Cold" }],
    attribute_flags: [],
    slower: null,
    price: 1,
  };
}

function report(upgrades: ScoredListing[], losesRes: ScoredListing[]): TradeReport {
  return {
    query_id: "q1",
    total: 10,
    sort: "likeness",
    skipped_mods: [],
    wait_secs: null,
    board: {
      currency: "exalted",
      upgrades,
      labels: { best_dps: null, best_ehp: null, cheapest_dps: null, cheapest_ehp: null },
      loses_res: losesRes,
      hidden: { spirit_short: 0, not_better: 0, ehp_loss_too_big: 0, dps_loss_too_big: 0 },
      cant_score: [],
    },
  };
}

test("no upgrades but 1 that loses resistance reads 'No upgrade that keeps your resistances.'", () => {
  const html = renderToStaticMarkup(<BoardView report={report([], [upgrade("a")])} />);
  expect(html).toContain("No upgrade that keeps your resistances.");
});

test("no upgrades and none that lose resistance reads 'No upgrade found in these listings.'", () => {
  const html = renderToStaticMarkup(<BoardView report={report([], [])} />);
  expect(html).toContain("No upgrade found in these listings.");
});
