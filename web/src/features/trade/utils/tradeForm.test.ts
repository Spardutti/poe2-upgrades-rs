import { expect, test } from "vitest";
import { isCurrency, isSellers, isSlot, toBudget } from "./tradeForm";

test("max '50' in exalted is a budget of 50 exalted", () => {
  expect(toBudget("50", "exalted")).toEqual({ max: 50, currency: "exalted" });
});

test("a blank max is no budget", () => {
  expect(toBudget("  ", "divine")).toBeNull();
});

test("max 'abc' is no budget", () => {
  expect(toBudget("abc", "chaos")).toBeNull();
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
