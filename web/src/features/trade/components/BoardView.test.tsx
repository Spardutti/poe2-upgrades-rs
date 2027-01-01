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
    gain: { dps_pct: 0, ehp_pct: 5, res_points: -3 },
    flags: [{ DropsBelowCap: "Cold" }],
    attribute_flags: [],
    slower: null,
    charm_slots: null,
    losses: [],
    totals: [],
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
    unique: null,
    spirit_gap: null,
    empty_slot: false,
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
  const html = renderToStaticMarkup(<BoardView report={report([], [upgrade("a")])} onPickSpirit={() => undefined} />);
  expect(html).toContain("No upgrade that keeps your resistances.");
});

test("no upgrades and none that lose resistance reads 'No upgrade found in these listings.'", () => {
  const html = renderToStaticMarkup(<BoardView report={report([], [])} onPickSpirit={() => undefined} />);
  expect(html).toContain("No upgrade found in these listings.");
});

test("a spirit gap of 60 reads 'You need 60 more spirit'", () => {
  const html = renderToStaticMarkup(<BoardView report={{ ...report([], []), spirit_gap: 60 }} onPickSpirit={() => undefined} />);
  expect(html).toContain("You need 60 more spirit, so items with spirit rank higher.");
});

test("a search against an empty slot reads 'Compared with an empty slot.'", () => {
  const html = renderToStaticMarkup(<BoardView report={{ ...report([], []), empty_slot: true }} onPickSpirit={() => undefined} />);
  expect(html).toContain("Compared with an empty slot.");
});

test("1 upgrade against an empty slot reads '1 beat an empty slot', not your build", () => {
  const html = renderToStaticMarkup(<BoardView report={{ ...report([upgrade("a")], []), empty_slot: true }} onPickSpirit={() => undefined} />);
  expect(html).toContain("1 beat an empty slot,");
  expect(html).not.toContain("beat your build");
});

test("a normal search does not mention an empty slot", () => {
  const html = renderToStaticMarkup(<BoardView report={report([], [])} onPickSpirit={() => undefined} />);
  expect(html).not.toContain("Compared with an empty slot.");
});

test("a unique search of 1 copy reads 'Checked 1 of 10 copies of Birthright Buckle'", () => {
  const html = renderToStaticMarkup(<BoardView report={{ ...report([upgrade("a")], []), unique: "Birthright Buckle" }} onPickSpirit={() => undefined} />);
  expect(html).toContain("Checked 1 of 10 copies of Birthright Buckle. Each shows what you would lose.");
});

test("a copy losing 30 fire res shows 'You'd lose Fire res -30%'", () => {
  const copy = { ...upgrade("a"), losses: [{ stat: "FireRes" as const, before: 75, after: 45, change: -30 }] };
  const html = renderToStaticMarkup(<BoardView report={{ ...report([copy], []), unique: "Birthright Buckle" }} onPickSpirit={() => undefined} />);
  expect(html).toContain("You&#x27;d lose Fire res -30%. Cover these elsewhere first.");
});

test("a spirit gap of 60 gives an upgrade adding 49 spirit a 'Use this for spirit' button", () => {
  const adding = { ...upgrade("a"), totals: [{ stat: "Spirit" as const, before: 100, after: 149, change: 49 }] };
  const html = renderToStaticMarkup(<BoardView report={{ ...report([adding], []), spirit_gap: 60 }} onPickSpirit={() => undefined} />);
  expect(html).toContain("Use this for spirit");
});

test("a spirit gap of 60 gives an upgrade adding no spirit no 'Use this for spirit' button", () => {
  const html = renderToStaticMarkup(<BoardView report={{ ...report([upgrade("a")], []), spirit_gap: 60 }} onPickSpirit={() => undefined} />);
  expect(html).not.toContain("Use this for spirit");
});

test("no spirit gap shows no 'Use this for spirit' button", () => {
  const html = renderToStaticMarkup(<BoardView report={report([upgrade("a")], [])} onPickSpirit={() => undefined} />);
  expect(html).not.toContain("Use this for spirit");
});
