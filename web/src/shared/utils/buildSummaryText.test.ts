import { expect, test } from "vitest";
import { buildSummaryText } from "./buildSummaryText";

test("Stormweaver Sorceress at 62 reads 'Stormweaver Sorceress, level 62'", () => {
  expect(buildSummaryText({ class: "Sorceress", ascendancy: "Stormweaver", level: 62 })).toBe(
    "Stormweaver Sorceress, level 62",
  );
});

test("no ascendancy reads 'Warrior, level 5'", () => {
  expect(buildSummaryText({ class: "Warrior", ascendancy: null, level: 5 })).toBe("Warrior, level 5");
});

test("no level reads 'Stormweaver Sorceress'", () => {
  expect(buildSummaryText({ class: "Sorceress", ascendancy: "Stormweaver", level: null })).toBe(
    "Stormweaver Sorceress",
  );
});
