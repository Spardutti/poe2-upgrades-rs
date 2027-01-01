import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { Board } from "../types/trade";
import { PickCards } from "./PickCards";

const NO_LABELS = { best_dps: null, best_ehp: null, cheapest_dps: null, cheapest_ehp: null };

function board(overrides: Partial<Board> = {}): Board {
  return {
    currency: "exalted",
    upgrades: [],
    labels: NO_LABELS,
    loses_res: [],
    hidden: { spirit_short: 0, not_better: 0, ehp_loss_too_big: 0, dps_loss_too_big: 0 },
    cant_score: [],
    ...overrides,
  };
}

describe("PickCards", () => {
  it("best_dps null shows a 'Best DPS' card reading 'No DPS gain'", () => {
    const html = renderToStaticMarkup(<PickCards board={board()} />);

    expect(html).toContain('Best DPS</small><span class="text-sm text-muted-foreground">No DPS gain</span>');
  });

  it("best_ehp pointing at Behemoth Hoof shows its name, gain and price", () => {
    const listing = {
      id: "h",
      rarity: "Rare",
      name: "Behemoth Hoof",
      base: "Elaborate Sandals",
      properties: [],
      enchants: [],
      runes: [],
      your_runes: null,
      implicits: [],
      explicits: [],
      price: null,
      seller: "Tuhacrt#7924",
      query_id: "q",
      hideout_token: null,
      icon: null,
      item_level: 61,
      required_level: 54,
      item_text: "",
    };
    const hoof = { listing, gain: { dps_pct: 0, ehp_pct: 32.1, res_points: 51 }, flags: [], attribute_flags: [], slower: null, charm_slots: null, losses: [], totals: [], price: 5.9 };

    const html = renderToStaticMarkup(<PickCards board={board({ upgrades: [hoof], labels: { ...NO_LABELS, best_ehp: 0 } })} />);

    expect(html).toContain(
      'Behemoth Hoof</b><small class="block text-xs text-muted-foreground">+0.0% DPS, +32.1% EHP, +51 res · <span class="price-tag">5.9<span class="cur-name">exalted</span></span></small>',
    );
  });
});
