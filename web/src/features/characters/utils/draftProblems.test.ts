import { expect, test } from "vitest";
import { character } from "../test/characters";
import { draftProblems } from "./draftProblems";

const ready = { ...character("Sparky"), itemSet: { id: "2", title: "Endgame - CoA Comet" } };

test("a full draft has no problems", () => {
  expect(draftProblems(ready)).toEqual([]);
});

test("a blank name and no variant give two problems in form order", () => {
  const texts = draftProblems({ ...ready, name: "  ", itemSet: null }).map((problem) => problem.text);

  expect(texts).toEqual(["Give the character a name", "Pick a target variant"]);
});

test("R4 a blank target code and no variant give no problems", () => {
  expect(draftProblems({ ...ready, targetCode: " ", itemSet: null })).toEqual([]);
});

test("R4 a target code with no variant still asks to pick a target variant", () => {
  expect(draftProblems({ ...ready, itemSet: null })).toEqual([{ field: "fVar", text: "Pick a target variant" }]);
});
