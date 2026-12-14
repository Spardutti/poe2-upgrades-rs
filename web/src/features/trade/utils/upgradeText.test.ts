import { expect, test } from "vitest";
import { formatAttributeFlag, formatFlag, formatGain, formatSpeedDrop } from "./upgradeText";

test("dps 2.2531 and ehp 0 read '+2.3% DPS, +0.0% EHP'", () => {
  expect(formatGain({ dps_pct: 2.2531, ehp_pct: 0, res_points: 0 })).toBe("+2.3% DPS, +0.0% EHP");
});

test("dps -1 reads '-1.0% DPS'", () => {
  expect(formatGain({ dps_pct: -1, ehp_pct: 25, res_points: 0 })).toBe("-1.0% DPS, +25.0% EHP");
});

test("LowersUncapped Fire reads 'lowers your uncapped fire resistance'", () => {
  expect(formatFlag({ LowersUncapped: "Fire" })).toBe("lowers your uncapped fire resistance");
});

test("DropsBelowCap Cold reads 'drops cold resistance below cap'", () => {
  expect(formatFlag({ DropsBelowCap: "Cold" })).toBe("drops cold resistance below cap");
});

test("Int needs 65 has 50 reads 'needs 65 Int, you would have 50'", () => {
  expect(formatAttributeFlag({ attribute: "Int", needs: 65, has: 50 })).toBe("needs 65 Int, you would have 50");
});

test("speed 20 against your 25 reads '20% movement speed, your boots have 25%'", () => {
  expect(formatSpeedDrop({ listing: 20, yours: 25 })).toBe("20% movement speed, your boots have 25%");
});

test("dps 0, ehp 5, res 13 reads '+0.0% DPS, +5.0% EHP, +13 res'", () => {
  expect(formatGain({ dps_pct: 0, ehp_pct: 5, res_points: 13 })).toBe("+0.0% DPS, +5.0% EHP, +13 res");
});

test("res -5 reads '+0.0% DPS, +5.0% EHP, -5 res'", () => {
  expect(formatGain({ dps_pct: 0, ehp_pct: 5, res_points: -5 })).toBe("+0.0% DPS, +5.0% EHP, -5 res");
});

test("res 0.4 rounds to 0 and adds nothing", () => {
  expect(formatGain({ dps_pct: 0, ehp_pct: 5, res_points: 0.4 })).toBe("+0.0% DPS, +5.0% EHP");
});
