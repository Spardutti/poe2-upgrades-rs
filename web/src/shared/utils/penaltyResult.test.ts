import { expect, test } from "vitest";
import type { ResistPenalty } from "../types/resistPenalty";
import { resultFor } from "./penaltyResult";

test.each<{ ran: ResistPenalty | null; current: ResistPenalty | null; expected: string }>([
  { ran: "Act3", current: "Act3", expected: "result" },
  { ran: "Act3", current: "Endgame", expected: "empty" },
  { ran: null, current: "Act1", expected: "empty" },
  { ran: "Act2", current: null, expected: "empty" },
  { ran: null, current: null, expected: "result" },
])("ran with $ran, current $current gives $expected", ({ ran, current, expected }) => {
  expect(resultFor({ penalty: ran, result: "result" }, current, "empty")).toBe(expected);
});
