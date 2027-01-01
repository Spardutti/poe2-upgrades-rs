import { expect, it } from "vitest";
import { character } from "../test/characters";
import { undoWorn } from "./wornChange";

const sparky = character("Sparky");
const change = { slot: "Boots", before: "old-code", after: "new-code" };

it("R5 undo on boots gives back the code from before the boots", () => {
  expect(undoWorn({ ...sparky, myCode: "new-code" }, change)).toEqual({ ...sparky, myCode: "old-code" });
});

it("R5 a code pasted in Settings after the change leaves nothing to undo", () => {
  expect(undoWorn({ ...sparky, myCode: "pasted-code" }, change)).toBeNull();
});
