import { expect, test } from "vitest";
import type { ScoredListing } from "../types/trade";
import { costPerEhp, sortUpgrades } from "./sortUpgrades";

function upgrade(id: string, dps: number, ehp: number, price: number | null, res = 0): ScoredListing {
  return {
    listing: {
      id,
      rarity: "Rare",
      name: id,
      base: "Gelid Staff",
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
    gain: { dps_pct: dps, ehp_pct: ehp, res_points: res },
    flags: [],
    attribute_flags: [],
    slower: null,
    charm_slots: null,
    losses: [],
    totals: [],
    price,
  };
}

const ids = (list: ScoredListing[]): string[] => list.map((u) => u.listing.id);

test("gain: dps 5, 12, 8 come back as 12, 8, 5", () => {
  const list = [upgrade("a", 5, 0, 1), upgrade("b", 12, 0, 1), upgrade("c", 8, 0, 1)];
  expect(ids(sortUpgrades(list, "gain"))).toEqual(["b", "c", "a"]);
});

test("gain: dps 10 and 10 with ehp 1 and 4 come back ehp 4 first", () => {
  const list = [upgrade("a", 10, 1, 1), upgrade("b", 10, 4, 1)];
  expect(ids(sortUpgrades(list, "gain"))).toEqual(["b", "a"]);
});

test("gain: dps -3.7 with ehp 7.3 (3.6 in all) beats dps 3.3 with ehp -1.9 (1.4 in all)", () => {
  const list = [upgrade("a", 3.3, -1.9, 1), upgrade("b", -3.7, 7.3, 1)];
  expect(ids(sortUpgrades(list, "gain"))).toEqual(["b", "a"]);
});

test("the input array is left in its order", () => {
  const list = [upgrade("a", 1, 0, 1), upgrade("b", 9, 0, 1)];
  sortUpgrades(list, "gain");
  expect(ids(list)).toEqual(["a", "b"]);
});

test("gain: dps 0 with ehp 5 and res 20, and dps 0 with ehp 10, come back the ehp 10 one first", () => {
  const list = [upgrade("a", 0, 5, 1, 20), upgrade("b", 0, 10, 1)];
  expect(ids(sortUpgrades(list, "gain"))).toEqual(["b", "a"]);
});

test("price: 9.4, 5.9 and null come back 5.9, 9.4, null", () => {
  const list = [upgrade("a", 1, 0, 9.4), upgrade("b", 1, 0, null), upgrade("c", 1, 0, 5.9)];
  expect(ids(sortUpgrades(list, "price"))).toEqual(["c", "a", "b"]);
});

test("dps: dps 2 and 8 come back 8 first, whatever the ehp", () => {
  const list = [upgrade("a", 2, 50, 1), upgrade("b", 8, 0, 1)];
  expect(ids(sortUpgrades(list, "dps"))).toEqual(["b", "a"]);
});

test("ehp: ehp 15 with no res beats ehp 10 with 20 res", () => {
  const list = [upgrade("a", 0, 10, 1, 20), upgrade("b", 0, 15, 1)];
  expect(ids(sortUpgrades(list, "ehp"))).toEqual(["b", "a"]);
});

test("res: 4 and 12 res points come back 12 first", () => {
  const list = [upgrade("a", 0, 0, 1, 4), upgrade("b", 0, 0, 1, 12)];
  expect(ids(sortUpgrades(list, "res"))).toEqual(["b", "a"]);
});

test("value: 10% EHP for 20 (2 each) beats 8% EHP for 40 (5 each), and an unknown price comes last", () => {
  const list = [upgrade("a", 0, 8, 40), upgrade("b", 0, 50, null), upgrade("c", 0, 10, 20)];
  expect(ids(sortUpgrades(list, "value"))).toEqual(["c", "a", "b"]);
});

test.each([
  { desc: "14% EHP for 28", ehp: 14, price: 28, cost: 2 },
  { desc: "an unknown price", ehp: 14, price: null, cost: null },
  { desc: "0% EHP", ehp: 0, price: 28, cost: null },
  { desc: "a tiny 0.01% EHP", ehp: 0.01, price: 1, cost: 100 },
])("costPerEhp of $desc is $cost", ({ ehp, price, cost }) => {
  expect(costPerEhp(upgrade("a", 0, ehp, price))).toBe(cost);
});
