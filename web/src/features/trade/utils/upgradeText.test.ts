import { expect, test } from "vitest";
import { formatAmount, formatFlag, formatGain } from "./upgradeText";

test("dps 2.2531 and ehp 0 read '+2.3% DPS, +0.0% EHP'", () => {
  expect(formatGain({ dps_pct: 2.2531, ehp_pct: 0 })).toBe("+2.3% DPS, +0.0% EHP");
});

test("dps -1 reads '-1.0% DPS'", () => {
  expect(formatGain({ dps_pct: -1, ehp_pct: 25 })).toBe("-1.0% DPS, +25.0% EHP");
});

test("LowersUncapped Fire reads 'lowers your uncapped fire resistance'", () => {
  expect(formatFlag({ LowersUncapped: "Fire" })).toBe("lowers your uncapped fire resistance");
});

test("DropsBelowCap Cold reads 'drops cold resistance below cap'", () => {
  expect(formatFlag({ DropsBelowCap: "Cold" })).toBe("drops cold resistance below cap");
});

test("92.894 exalted reads '92.9 exalted' and 1 reads '1 exalted'", () => {
  expect([formatAmount(92.894, "exalted"), formatAmount(1, "exalted")]).toEqual(["92.9 exalted", "1 exalted"]);
});

test("null reads 'price unknown'", () => {
  expect(formatAmount(null, "exalted")).toBe("price unknown");
});
