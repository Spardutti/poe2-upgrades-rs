import { expect, test } from "vitest";
import { parseResistPenalty } from "./resistPenalty";

test.each([
  { saved: "Act3", expected: "Act3" },
  { saved: "", expected: null },
  { saved: "Act7", expected: null },
])('parseResistPenalty("$saved") is $expected', ({ saved, expected }) => {
  expect(parseResistPenalty(saved)).toBe(expected);
});
