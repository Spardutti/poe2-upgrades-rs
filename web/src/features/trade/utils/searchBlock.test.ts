import { expect, test } from "vitest";
import type { Placement, SlotItem, SlotPair } from "../../gear/types/gear";
import { searchBlock } from "./searchBlock";

const robe = { name: "Soul Salvation" } as SlotItem;
const WEAPON = "You wear nothing here, and the app cannot search an empty weapon slot yet.";
const UNRANKED = "You wear nothing here, and flasks and charms barely change DPS or EHP, so the app cannot rank them.";

function pair(slot: string, parts: Partial<SlotPair> = {}): SlotPair {
  return { slot, target_slot: slot, yours: null, target: null, placement: "scored" satisfies Placement, ...parts };
}

test.each([
  { name: "R4 a worn robe with no target", pair: pair("Body Armour", { yours: robe }), block: null },
  { name: "R5 an empty Belt with no target", pair: pair("Belt"), block: null },
  { name: "R5 an empty jewel socket with no target", pair: pair("Jewel 7960"), block: null },
  { name: "R5 an empty Weapon 1 with a target staff", pair: pair("Weapon 1", { target: robe }), block: null },
  { name: "R5 an empty Weapon 2 with no target", pair: pair("Weapon 2"), block: WEAPON },
  { name: "R5 an empty Flask 1 with no target", pair: pair("Flask 1"), block: UNRANKED },
  { name: "R5 an empty Charm 2 with no target", pair: pair("Charm 2"), block: UNRANKED },
  { name: "a locked Charm 3", pair: pair("Charm 3", { placement: "locked" }), block: "Your belt does not open this charm slot." },
  {
    name: "a target jewel with no free socket",
    pair: pair("Jewel 9 (target)", { target: robe, placement: "no_socket" }),
    block: "Your tree has no free jewel socket for this jewel, so there is nothing to search.",
  },
])("$name gives $block", ({ pair, block }) => {
  expect(searchBlock(pair)).toBe(block);
});
