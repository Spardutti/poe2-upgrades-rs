import { expect, test } from "vitest";
import type { ScoredListing } from "../types/trade";
import { sortUpgrades } from "./sortUpgrades";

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
      implicits: [],
      explicits: [],
      price: null,
      seller: "seller#0001",
      hideout_token: null,
    },
    gain: { dps_pct: dps, ehp_pct: ehp, res_points: res },
    flags: [],
    attribute_flags: [],
    slower: null,
    losses: [],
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

test("gain-per-price: dps 5 for 1 and dps 12 for 10 come back 5-for-1 first", () => {
  const list = [upgrade("a", 12, 0, 10), upgrade("b", 5, 0, 1)];
  expect(ids(sortUpgrades(list, "gain-per-price"))).toEqual(["b", "a"]);
});

test("gain-per-price: a listing with price null goes last", () => {
  const list = [upgrade("a", 50, 0, null), upgrade("b", 1, 0, 10)];
  expect(ids(sortUpgrades(list, "gain-per-price"))).toEqual(["b", "a"]);
});

test("gain-per-price: an ehp-only upgrade of 6 for 2 beats dps 2 for 2", () => {
  const list = [upgrade("a", 2, 0, 2), upgrade("b", 0, 6, 2)];
  expect(ids(sortUpgrades(list, "gain-per-price"))).toEqual(["b", "a"]);
});

test("the input array is left in its order", () => {
  const list = [upgrade("a", 1, 0, 1), upgrade("b", 9, 0, 1)];
  sortUpgrades(list, "gain");
  expect(ids(list)).toEqual(["a", "b"]);
});

test("gain: dps 0 with ehp 10, and dps 0 with ehp 5 and res 20, come back the res 20 one first", () => {
  const list = [upgrade("a", 0, 10, 1), upgrade("b", 0, 5, 1, 20)];
  expect(ids(sortUpgrades(list, "gain"))).toEqual(["b", "a"]);
});
