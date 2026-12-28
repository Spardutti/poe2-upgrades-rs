import { expect, test } from "vitest";
import { item } from "../../gear/test/gaps";
import type { SlotItem, SlotPair } from "../../gear/types/gear";
import { requiredSkills } from "./requiredSkills";

const HEART = "Grants Skill: Heart of Ice";
const CAST = "Grants Skill: Level 20 Cast on Critical";
const robe = item("Soul Salvation", { item_type: "Body Armour", explicits: ["+61 to Spirit", HEART] });
const plain = item("Doom Shell", { item_type: "Body Armour", explicits: [], implicits: [] });

function pair(slot: string, yours: SlotItem | null, target: SlotItem | null): SlotPair {
  return { slot, target_slot: slot, yours, target, placement: "scored" };
}

test.each([
  { name: "your robe with Heart of Ice", pair: pair("Body Armour", robe, plain), skills: ["Heart of Ice"] },
  { name: "only the target's robe has it", pair: pair("Body Armour", plain, robe), skills: [] },
  { name: "an empty slot takes the target's", pair: pair("Body Armour", null, robe), skills: ["Heart of Ice"] },
  { name: "a swap slot takes the target's", pair: pair("Weapon 1 Swap", plain, robe), skills: ["Heart of Ice"] },
  { name: "an amulet's level 20 implicit skill", pair: pair("Amulet", item("Idol", { item_type: "Amulet", implicits: [CAST], explicits: [] }), null), skills: ["Cast on Critical"] },
  { name: "a staff's implicit skill", pair: pair("Weapon 1", item("Goad", { item_type: "Staff", implicits: [CAST], explicits: [] }), null), skills: [] },
  { name: "a unique you wear", pair: pair("Body Armour", { ...robe, rarity: "UNIQUE" }, null), skills: [] },
  { name: "both empty", pair: pair("Belt", null, null), skills: [] },
])("$name gives $skills", ({ pair, skills }) => {
  expect(requiredSkills(pair)).toEqual(skills);
});
