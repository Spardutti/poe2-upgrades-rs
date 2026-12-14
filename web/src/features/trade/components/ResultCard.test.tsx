import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { Listing, ScoredListing } from "../types/trade";
import { ResultCard } from "./ResultCard";

function hoof(listing: Partial<Listing> = {}): ScoredListing {
  return {
    listing: {
      id: "h",
      rarity: "Rare",
      name: "Behemoth Hoof",
      base: "Elaborate Sandals",
      properties: [],
      enchants: [],
      runes: [],
      implicits: [],
      explicits: [],
      price: { amount: 1, currency: "chaos" },
      seller: "Tuhacrt#7924",
      query_id: "q",
      hideout_token: null,
      icon: null,
      item_level: 61,
      required_level: 54,
      ...listing,
    },
    gain: { dps_pct: 0, ehp_pct: 32.1, res_points: 51 },
    flags: [{ DropsBelowCap: "Cold" }],
    attribute_flags: [],
    slower: null,
    losses: [],
    totals: [],
    price: 5.9,
  };
}

function card(upgrade: ScoredListing): string {
  return renderToStaticMarkup(<ResultCard upgrade={upgrade} currency="exalted" badges={[]} />);
}

describe("ResultCard", () => {
  it("Behemoth Hoof reads 'Elaborate Sandals · item level 61 · requires level 54'", () => {
    expect(card(hoof())).toContain("Elaborate Sandals · item level 61 · requires level 54");
  });

  it("a gain of dps 0, ehp 32.1, res 51 reads '+0.0% DPS, +32.1% EHP, +51 res'", () => {
    expect(card(hoof())).toContain('<div class="gl">+0.0% DPS, +32.1% EHP, +51 res</div>');
  });

  it("a 1 chaos listing priced 5.9 exalted shows both", () => {
    const html = card(hoof());

    const tag = (amount: string, currency: string): string =>
      `<span class="price-tag">${amount}<span class="cur-name">${currency}</span></span>`;
    expect([html.includes(`<b>${tag("5.9", "exalted")}</b>`), html.includes(`listed at ${tag("1", "chaos")}`)]).toEqual([true, true]);
  });

  it("a cold flag shows as a red warning line", () => {
    expect(card(hoof())).toContain('<div class="warn">Warning: drops cold resistance below cap</div>');
  });

  it("a listing without item_level leaves the item level part out", () => {
    expect(card(hoof({ item_level: null }))).toContain("Elaborate Sandals · requires level 54");
  });

  it("mods sit in their own column, with no Show mods button", () => {
    const html = card(hoof({ explicits: ["+14% to Lightning Resistance"] }));

    expect([html.includes('<div class="res-mods"><ul><li>+14% to Lightning Resistance</li>'), html.includes("Show mods")]).toEqual([true, false]);
  });
});
