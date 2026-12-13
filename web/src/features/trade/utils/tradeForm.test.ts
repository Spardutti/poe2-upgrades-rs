import { expect, test } from "vitest";
import { isCurrency, isSlot, toBudget } from "./tradeForm";

test("max '50' in exalted is a budget of 50 exalted", () => {
  expect(toBudget("50", "exalted")).toEqual({ max: 50, currency: "exalted" });
});

test("a blank max is no budget", () => {
  expect(toBudget("  ", "divine")).toBeNull();
});

test("max 'abc' is no budget", () => {
  expect(toBudget("abc", "chaos")).toBeNull();
});

test("'Ring 1' is a slot and 'Ring 3' is not", () => {
  expect([isSlot("Ring 1"), isSlot("Ring 3")]).toEqual([true, false]);
});

test("'divine' is a currency and 'alch' is not", () => {
  expect([isCurrency("divine"), isCurrency("alch")]).toEqual([true, false]);
});
