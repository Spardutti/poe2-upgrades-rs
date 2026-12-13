import { expect, test } from "vitest";
import type { TradeForm } from "../types/trade";
import { isBaseMode, isCurrency, isSellers, isSlot, searchKey, toBudget, withBase } from "./tradeForm";

test("max '50' in exalted is a budget of 50 exalted", () => {
  expect(toBudget("50", "exalted")).toEqual({ max: 50, currency: "exalted" });
});

test("a blank max is no budget", () => {
  expect(toBudget("  ", "divine")).toBeNull();
});

test("max 'abc' is no budget", () => {
  expect(toBudget("abc", "chaos")).toBeNull();
});

function bootsForm(baseOverride: string | null): TradeForm {
  return {
    current_code: "mine",
    target_code: "theirs",
    slot: "Boots",
    league: "Standard",
    budget: { max: 5, currency: "exalted" },
    currency: "exalted",
    sellers: "instant_buyout",
    keep_move_speed: true,
    base: "any",
    base_override: baseOverride,
    resist_penalty: null,
  };
}

test("withBase on a Boots form with base 'Stone Greaves' keeps every field and sets base_override 'Stone Greaves'", () => {
  expect(withBase(bootsForm(null), "Stone Greaves")).toEqual(bootsForm("Stone Greaves"));
});

test("withBase on a form whose base_override is 'Iron Greaves' replaces it with 'Stone Greaves'", () => {
  expect(withBase(bootsForm("Iron Greaves"), "Stone Greaves").base_override).toBe("Stone Greaves");
});

test("'Ring 1' is a slot", () => {
  expect(isSlot("Ring 1")).toBe(true);
});

test("'Ring 3' is not a slot", () => {
  expect(isSlot("Ring 3")).toBe(false);
});

test("'divine' is a currency", () => {
  expect(isCurrency("divine")).toBe(true);
});

test("'instant_buyout' is a sellers choice", () => {
  expect(isSellers("instant_buyout")).toBe(true);
});

test("'online' is not a sellers choice", () => {
  expect(isSellers("online")).toBe(false);
});

test("'alch' is not a currency", () => {
  expect(isCurrency("alch")).toBe(false);
});

test("searchKey of a form with base_override 'Iron Greaves' equals searchKey of the same form with base_override null", () => {
  expect(searchKey(bootsForm("Iron Greaves"))).toBe(searchKey(bootsForm(null)));
});

test("searchKey changes when slot goes from 'Boots' to 'Gloves'", () => {
  expect(searchKey({ ...bootsForm(null), slot: "Gloves" })).not.toBe(searchKey(bootsForm(null)));
});

test.each<{ value: string; expected: boolean }>([
  { value: "similar", expected: true },
  { value: "same", expected: false },
])("isBaseMode($value) is $expected", ({ value, expected }) => {
  expect(isBaseMode(value)).toBe(expected);
});
