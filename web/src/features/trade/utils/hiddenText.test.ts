import { expect, test } from "vitest";
import type { HiddenCounts } from "../types/trade";
import { hiddenText, hiddenTotal } from "./hiddenText";

function counts(overrides: Partial<HiddenCounts>): HiddenCounts {
  return { spirit_short: 0, not_better: 0, ehp_loss_too_big: 0, dps_loss_too_big: 0, ...overrides };
}

test("spirit 1, no change 2, EHP 3, DPS 4 has hiddenTotal 10", () => {
  const all = counts({ spirit_short: 1, not_better: 2, ehp_loss_too_big: 3, dps_loss_too_big: 4 });
  expect(hiddenTotal(all)).toBe(10);
});

test("no change 60, EHP 30, DPS 10 reads '100 hidden (60 no change, 30 lose too much EHP, 10 lose too much DPS)'", () => {
  const mixed = counts({ not_better: 60, ehp_loss_too_big: 30, dps_loss_too_big: 10 });
  expect(hiddenText(mixed)).toBe("100 hidden (60 no change, 30 lose too much EHP, 10 lose too much DPS)");
});

test("spirit 2 only reads '2 hidden (2 not enough spirit)'", () => {
  expect(hiddenText(counts({ spirit_short: 2 }))).toBe("2 hidden (2 not enough spirit)");
});

test("no change 1 reads '1 hidden (1 no change)'", () => {
  expect(hiddenText(counts({ not_better: 1 }))).toBe("1 hidden (1 no change)");
});

test("all zero reads '0 hidden'", () => {
  expect(hiddenText(counts({}))).toBe("0 hidden");
});
