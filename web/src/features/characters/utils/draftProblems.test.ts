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

test("a blank target code points at the target code box", () => {
  expect(draftProblems({ ...ready, targetCode: "" })).toEqual([
    { field: "fTgt", text: "Paste the target build's Path of Building code" },
  ]);
});
