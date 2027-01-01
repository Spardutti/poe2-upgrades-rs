import { expect, it } from "vitest";
import { character } from "../test/characters";
import { undoWorn, wearOnLatest, withWornCode } from "./wornChange";

const change = { slots: ["Boots"], before: "old", after: "new" };
const amuletPick = { slot: "Amulet", added: 49, myCode: "old" };

it("R5 undo on boots gives back the code from before the boots", () => {
  expect(undoWorn(character("Sparky", { myCode: "new" }), change)?.myCode).toBe("old");
});

it("R5 a code pasted in Settings after the change leaves nothing to undo", () => {
  expect(undoWorn(character("Sparky", { myCode: "pasted" }), change)).toBeNull();
});

it("new boots keep an amulet picked for spirit", () => {
  const worn = withWornCode(character("Sparky", { myCode: "old", spiritPick: amuletPick }), change);

  expect([worn.myCode, worn.spiritPick]).toEqual(["new", { ...amuletPick, myCode: "new" }]);
});

it("the picked amulet itself, once worn, is no longer a pick for the new code", () => {
  const worn = withWornCode(character("Sparky", { myCode: "old", spiritPick: amuletPick }), { ...change, slots: ["Amulet"] });

  expect(worn.spiritPick).toEqual(amuletPick);
});

it("a pick made on an older code stays out of date", () => {
  const stale = { ...amuletPick, myCode: "older" };

  expect(withWornCode(character("Sparky", { myCode: "old", spiritPick: stale }), change).spiritPick).toEqual(stale);
});

it("undo takes the amulet pick back to the old code", () => {
  const worn = character("Sparky", { myCode: "new", spiritPick: { ...amuletPick, myCode: "new" } });

  expect(undoWorn(worn, change)?.spiritPick).toEqual(amuletPick);
});

it("a helmet put on while the boots were pending keeps both", async () => {
  let saved = "gear";
  const store = { read: () => saved, save: (_before: string, after: string) => { saved = after; } };
  const slowBoots = async (code: string): Promise<string> => {
    await Promise.resolve();
    return `${code}+boots`;
  };

  const boots = wearOnLatest(store, slowBoots);
  saved = "gear+helmet";
  await boots;

  expect(saved).toBe("gear+helmet+boots");
});

it("a refused item saves nothing", async () => {
  const saves: string[] = [];
  const store = { read: () => "gear", save: (_before: string, after: string) => { saves.push(after); } };

  await expect(wearOnLatest(store, () => Promise.reject(new Error("no")))).rejects.toThrow("no");

  expect(saves).toEqual([]);
});

it("R9 a set that changes the Amulet leaves the amulet picked for spirit on the old code", () => {
  const worn = withWornCode(character("Sparky", { myCode: "old", spiritPick: amuletPick }), { ...change, slots: ["Ring 1", "Amulet"] });

  expect(worn.spiritPick).toEqual(amuletPick);
});
