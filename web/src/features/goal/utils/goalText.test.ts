import { expect, it } from "vitest";
import { progressText, withAmount } from "./goalText";

it("R3 rarity at 102 reads as the mod with 102 in it", () => {
  expect(withAmount("#% increased Rarity of Items found", 102)).toBe("102% increased Rarity of Items found");
});

it("a sum with a rounding tail shows one decimal", () => {
  expect(withAmount("# to Spirit", 0.1 + 0.2)).toBe("0.3 to Spirit");
});

it.each([
  [null, "Reading your build…"],
  [{ step: "slot", slot: "Helmet", progress: { scored: 0, total: 0 } }, "Searching for Helmet…"],
  [{ step: "slot", slot: "Helmet", progress: { scored: 30, total: 100 } }, "Scoring Helmet: 30 of 100"],
  [{ step: "sets", progress: { scored: 5, total: 60 } }, "Testing full sets: 5 of 60"],
] as const)("R11 progress %# reads as its step", (progress, text) => {
  expect(progressText(progress)).toBe(text);
});
