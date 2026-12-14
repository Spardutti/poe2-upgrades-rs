import { expect, test } from "vitest";
import { waitSeconds } from "./waitSeconds";

test("'the trade site asks us to wait 24 s' is 24", () => {
  expect(waitSeconds("the trade site asks us to wait 24 s")).toBe(24);
});

test("any other error is null", () => {
  expect(waitSeconds("could not reach the trade site: timeout")).toBeNull();
});
