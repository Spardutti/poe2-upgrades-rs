import { expect, test } from "vitest";
import { listingDefences } from "./listingDefences";

test("Evasion and Energy Shield lines come out as stats, other property lines are left out", () => {
  const properties = ["Boots", "Quality: +20%", "Evasion Rating: 154", "Energy Shield: 64"];

  expect(listingDefences(properties)).toEqual([
    { label: "Evasion Rating", value: "154" },
    { label: "Energy Shield", value: "64" },
  ]);
});

test("no properties give no stats", () => {
  expect(listingDefences([])).toEqual([]);
});
