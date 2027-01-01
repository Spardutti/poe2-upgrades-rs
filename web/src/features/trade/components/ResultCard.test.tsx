import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ListingPreview } from "../hooks/listingPreview";
import type { Listing } from "../types/listing";
import type { ScoredListing } from "../types/trade";
import { ResultCard } from "./ResultCard";

function hoof(listing: Partial<Listing> = {}): ScoredListing {
  return {
    listing: {
      id: "h",
      rarity: "Rare",
      name: "Behemoth Hoof",
      base: "Elaborate Sandals",
      properties: ["Evasion Rating: 154", "Energy Shield: 64"],
      enchants: [],
      runes: [],
      your_runes: null,
      implicits: [],
      explicits: ["+14% to Lightning Resistance"],
      price: { amount: 1, currency: "chaos" },
      seller: "Tuhacrt#7924",
      query_id: "q",
      hideout_token: null,
      icon: null,
      item_level: 61,
      required_level: 54,
      item_text: "",
      ...listing,
    },
    gain: { dps_pct: 0, ehp_pct: 32.1, res_points: 51 },
    flags: [{ DropsBelowCap: "Cold" }],
    attribute_flags: [],
    slower: null,
    charm_slots: null,
    losses: [],
    totals: [],
    price: 32.1,
  };
}

const text = (html: string): string => html.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ");

function card(upgrade: ScoredListing, badges: string[] = []): string {
  return renderToStaticMarkup(<ResultCard upgrade={upgrade} currency="exalted" badges={badges} />);
}

describe("ResultCard", () => {
  it("Behemoth Hoof reads 'Elaborate Sandals · item level 61 · requires level 54'", () => {
    expect(card(hoof())).toContain("Elaborate Sandals · item level 61 · requires level 54");
  });

  it("shows its defences from the listing's properties", () => {
    expect(text(card(hoof()))).toContain("Evasion Rating 154 Energy Shield 64");
  });

  it("labels each gain: DPS +0.0%, EHP +32.1%, Resistance points +51", () => {
    expect(text(card(hoof()))).toContain("DPS +0.0% EHP +32.1% Resistance points +51");
  });

  it("32.1% EHP for 32.1 exalted costs 1 exalted per 1% EHP", () => {
    expect(text(card(hoof()))).toContain("Cost per 1% EHP 1 exalted");
  });

  it("an unknown price shows a dash for cost per 1% EHP", () => {
    expect(text(card({ ...hoof(), price: null }))).toContain("Cost per 1% EHP —");
  });

  it("a cold flag shows as a warning line", () => {
    expect(text(card(hoof()))).toContain("Warning: drops cold resistance below cap");
  });

  it("a Best EHP badge shows next to the name", () => {
    expect(text(card(hoof(), ["Best EHP"]))).toContain("Behemoth Hoof Best EHP");
  });

  it("a belt with fewer charm slots says so next to the name", () => {
    expect(text(card({ ...hoof(), charm_slots: { listing: 1, yours: 2 } }))).toContain("Behemoth Hoof Fewer charm slots: 1, yours has 2");
  });

  it("a listing scored with your runes names the runes it counts", () => {
    const html = text(card(hoof({ your_runes: ["+1 to Level of all Spell Skills", "Bonded: 5% increased Mana"] })));

    expect(html).toContain("These numbers count your runes, not the ones on it +1 to Level of all Spell Skills Bonded: 5% increased Mana");
  });

  it("a listing scored with its own runes has no rune note", () => {
    expect(card(hoof())).not.toContain("count your runes");
  });

  it("a listing with a hideout token gets a Visit hideout button", () => {
    expect(card(hoof({ hideout_token: "t" }))).toContain("Visit hideout");
  });

  it("a listing without a hideout token gets no Visit hideout button", () => {
    expect(card(hoof())).not.toContain("Visit hideout");
  });

  it("offers 'Show in my stats' only inside the stats preview", () => {
    const inside = renderToStaticMarkup(
      <ListingPreview value={() => undefined}>
        <ResultCard upgrade={hoof()} currency="exalted" badges={[]} />
      </ListingPreview>,
    );

    expect([inside.includes("Show in my stats"), card(hoof()).includes("Show in my stats")]).toEqual([true, false]);
  });
});

describe("ResultCard properties", () => {
  it("a weapon's damage and attack speed lines show on the card", () => {
    const html = text(card(hoof({ properties: ["Physical Damage: 50-100", "Attacks per Second: 1.4", "Energy Shield: 64"] })));

    expect([html.includes("Physical Damage: 50-100"), html.includes("Attacks per Second: 1.4")]).toEqual([true, true]);
  });
});
