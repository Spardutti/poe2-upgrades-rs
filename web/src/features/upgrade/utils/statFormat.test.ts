import { expect, it } from "vitest";
import { describeStat, formatChange, formatValue } from "./statFormat";

it("describeStat('CombinedDps') is Combined DPS with 1 decimal and no unit", () => {
  expect(describeStat("CombinedDps")).toEqual({ label: "Combined DPS", decimals: 1, unit: "" });
});

it("describeStat('FireRes') is Fire res with 0 decimals and %", () => {
  expect(describeStat("FireRes")).toEqual({ label: "Fire res", decimals: 0, unit: "%" });
});

it("formatValue(1550.75) for Combined DPS is 1550.8", () => {
  expect(formatValue(1550.75, describeStat("CombinedDps"))).toBe("1550.8");
});

it("formatChange(59) for Life is +59", () => {
  expect(formatChange(59, describeStat("Life"))).toBe("+59");
});

it("formatChange(-10) for Chaos res is -10%", () => {
  expect(formatChange(-10, describeStat("ChaosRes"))).toBe("-10%");
});

it("formatChange(0) for Life is +0", () => {
  expect(formatChange(0, describeStat("Life"))).toBe("+0");
});
