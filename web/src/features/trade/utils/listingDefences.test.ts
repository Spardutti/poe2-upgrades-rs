import { expect, test } from "vitest";
import { listingDefences, otherProperties } from "./listingDefences";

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

test("other properties are the valued lines that are not defences", () => {
  const properties = ["Quarterstaff", "Quality: +20%", "Physical Damage: 50-100", "Energy Shield: 64"];

  expect(otherProperties(properties)).toEqual(["Quality: +20%", "Physical Damage: 50-100"]);
});
