import { expect, test } from "vitest";
import { parseResistPenalty } from "./resistPenalty";

test('parseResistPenalty("Act3") is "Act3"', () => {
  expect(parseResistPenalty("Act3")).toBe("Act3");
});

test('parseResistPenalty("") is null', () => {
  expect(parseResistPenalty("")).toBeNull();
});

test('parseResistPenalty("Act7") is null', () => {
  expect(parseResistPenalty("Act7")).toBeNull();
});
