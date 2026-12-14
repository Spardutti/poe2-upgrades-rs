import { expect, test } from "vitest";
import { item } from "../test/gaps";
import { modStat, sharedStats } from "./modMatch";

test("'+40 to maximum Life' and '+121 to maximum Life' are one stat", () => {
  expect(modStat("+40 to maximum Life")).toBe(modStat("+121 to maximum Life"));
});

test("'+33% to Cold Resistance' and '+33% to Fire Resistance' are two stats", () => {
  expect(modStat("+33% to Cold Resistance")).not.toBe(modStat("+33% to Fire Resistance"));
});

test("a decimal like '5.5 Life Regeneration per second' reads as one number", () => {
  expect(modStat("5.5 Life Regeneration per second")).toBe("# life regeneration per second");
});

test("only the stats both items roll are shared, implicits included", () => {
  const yours = item("Beast Choker", { implicits: ["+20 to Intelligence"], explicits: ["+40 to maximum Life", "35% increased Spell Damage"] });
  const theirs = item("Plague Idol", { explicits: ["+92 to maximum Life", "+30 to Intelligence", "+20% to Fire Resistance"] });

  expect([...sharedStats(yours, theirs)].sort()).toEqual(["# to intelligence", "# to maximum life"]);
});

test("an empty slot shares nothing", () => {
  expect(sharedStats(null, item("Plague Idol")).size).toBe(0);
});
