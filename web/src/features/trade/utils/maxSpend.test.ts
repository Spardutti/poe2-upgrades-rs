import { expect, test } from "vitest";
import { maxSpendProblem } from "./maxSpend";

test.each([
  { max: "", problem: null },
  { max: "10", problem: null },
  { max: "0.5", problem: null },
  { max: "0", problem: "Max spend needs a number above 0, like 10" },
  { max: "-2", problem: "Max spend needs a number above 0, like 10" },
  { max: "ten", problem: "Max spend needs a number above 0, like 10" },
])("max spend '$max' gives $problem", ({ max, problem }) => {
  expect(maxSpendProblem(max)).toBe(problem);
});
