import { expect, test } from "vitest";
import type { TradeForm } from "../types/trade";
import { isCurrency, searchKey, toBudget, withBase } from "./tradeForm";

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
    target_slot: "Ring 1",
  target_item_set: null,
  league: "Standard",
    budget: { max: 5, currency: "exalted" },
    currency: "exalted",
    sellers: "instant_buyout",
    keep_move_speed: true,
    keep_skills: true,
    unique_mode: "copies",
    base: "any",
    base_override: baseOverride,
    resist_penalty: null,
    must_have: [],
    avoid: [],
    spirit_needed: null,
    ignore_equipped: false,
    keep_resists: true,
  };
}

test("withBase on a Boots form with base 'Stone Greaves' keeps every field and sets base_override 'Stone Greaves'", () => {
  expect(withBase(bootsForm(null), "Stone Greaves")).toEqual(bootsForm("Stone Greaves"));
});

test("withBase on a form whose base_override is 'Iron Greaves' replaces it with 'Stone Greaves'", () => {
  expect(withBase(bootsForm("Iron Greaves"), "Stone Greaves").base_override).toBe("Stone Greaves");
});

test("'divine' is a currency", () => {
  expect(isCurrency("divine")).toBe(true);
});

test("'alch' is not a currency", () => {
  expect(isCurrency("alch")).toBe(false);
});

test("searchKey of a form with base_override 'Iron Greaves' equals searchKey of the same form with base_override null", () => {
  expect(searchKey(bootsForm("Iron Greaves"))).toBe(searchKey(bootsForm(null)));
});

test("searchKey changes when ignore_equipped is ticked", () => {
  expect(searchKey({ ...bootsForm(null), ignore_equipped: true })).not.toBe(searchKey(bootsForm(null)));
});

test("R3 searchKey changes when keep_resists is unticked", () => {
  expect(searchKey({ ...bootsForm(null), keep_resists: false })).not.toBe(searchKey(bootsForm(null)));
});

test("searchKey changes when slot goes from 'Boots' to 'Gloves'", () => {
  expect(searchKey({ ...bootsForm(null), slot: "Gloves" })).not.toBe(searchKey(bootsForm(null)));
});
