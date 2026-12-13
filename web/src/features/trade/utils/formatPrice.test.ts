import { expect, test } from "vitest";
import { formatPrice } from "./formatPrice";

test("1 alch reads '1 alch'", () => {
  expect(formatPrice({ amount: 1, currency: "alch" })).toBe("1 alch");
});

test("2.5 divine reads '2.5 divine'", () => {
  expect(formatPrice({ amount: 2.5, currency: "divine" })).toBe("2.5 divine");
});

test("no price reads 'no price'", () => {
  expect(formatPrice(null)).toBe("no price");
});
