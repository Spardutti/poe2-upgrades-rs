import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { type ItemWearer, WearItem } from "../../characters/hooks/wearItemContext";
import { goalSet, setItem } from "../test/goalSets";
import type { GoalSet } from "../types/goal";
import { GoalSetCard } from "./GoalSetCard";

const wearer: ItemWearer = { wear: () => Promise.resolve(), changedSlots: [], undo: () => undefined };

function card(set: GoalSet): string {
  return renderToStaticMarkup(<WearItem value={wearer}><GoalSetCard rank={1} set={set} template="#% increased Rarity of Items found" currency="divine" /></WearItem>);
}

function buttons(html: string): string[] {
  return [...html.matchAll(/<button[^>]*>([^<]*)<\/button>/g)].map((found) => found[1] ?? "");
}

it("R3 the card says 102% is reached", () => {
  expect(card(goalSet())).toContain("102% increased Rarity of Items found</h3>");
});

it("R3 the card says what the set costs in damage and toughness", () => {
  expect(card(goalSet())).toContain("-11.0% DPS, +1.5% EHP");
});

it("R3 the card shows cold going from 73% to 75%", () => {
  expect(card(goalSet()).replace(/<[^>]+>/g, "")).toContain("73% → 75%");
});

it("R3 a set that leaves you 3 Dexterity short says so", () => {
  const html = card(goalSet({ attribute_flags: [{ attribute: "Dex", needs: 25, has: 22 }] }));

  expect(html).toContain("Warning: needs 25 Dex, you would have 22");
});

it("R8 R9 a set of 2 has a Visit hideout button per item, then one button to wear all 2", () => {
  expect(buttons(card(goalSet()))).toEqual(["Visit hideout", "Visit hideout", "I&#x27;m wearing all 2"]);
});

it("R8 an item sold in person has no Visit hideout button", () => {
  const html = card(goalSet({ items: [setItem("Ring 1", { hideout_token: null })] }));

  expect(buttons(html)).toEqual(["I&#x27;m wearing this"]);
});

it("a belt with 1 charm slot in place of 2 is marked", () => {
  expect(card(goalSet({ charm_slots: { listing: 1, yours: 2 } }))).toContain("Fewer charm slots: 1, yours has 2");
});
