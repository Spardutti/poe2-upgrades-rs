import { expect, test } from "vitest";
import { resultFor } from "./ranWith";

test.each<{ ran: string | null; current: string; expected: string }>([
  { ran: "a", current: "a", expected: "result" },
  { ran: "a", current: "b", expected: "stale" },
  { ran: null, current: "", expected: "empty" },
])("ran with $ran, current $current gives $expected", ({ ran, current, expected }) => {
  expect(resultFor({ inputs: ran, result: "result" }, current, { empty: "empty", stale: "stale" })).toBe(expected);
});
