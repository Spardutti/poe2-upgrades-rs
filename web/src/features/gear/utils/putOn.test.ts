import { expect, it } from "vitest";
import { isWearable, putOn } from "./putOn";

it("R1 an item that went on is worn", async () => {
  expect(await putOn(() => Promise.resolve())).toEqual({ kind: "worn" });
});

it("R2 a refused item keeps the reason", async () => {
  const refused = (): Promise<void> => Promise.reject("this item does not go in Boots");

  expect(await putOn(refused)).toEqual({ kind: "failed", message: "this item does not go in Boots" });
});

it("a thrown error gives its message alone", async () => {
  expect(await putOn(() => Promise.reject(new Error("no answer")))).toEqual({ kind: "failed", message: "no answer" });
});

it("R10 a jewel socket takes no item, a swap weapon and a charm do", () => {
  expect(["Jewel 32763", "Weapon 1 Swap", "Charm 1"].map(isWearable)).toEqual([false, true, true]);
});
