import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { type ItemWearer, WearItem } from "../../characters/hooks/wearItemContext";
import { WearSlot } from "../hooks/wearSlot";
import { WearButton } from "./WearButton";

const wearer: ItemWearer = { wear: () => Promise.resolve(), changedSlot: null, undo: () => undefined };

function button(slot: string | null): string | null {
  const html = renderToStaticMarkup(<WearItem value={wearer}><WearSlot value={slot}><WearButton itemText="Rarity: Rare" /></WearSlot></WearItem>);
  return /<button[^>]*>([^<]*)<\/button>/.exec(html)?.[1] ?? null;
}

it("R4 a listing on the Boots page can be worn", () => {
  expect(button("Boots")).toBe("I&#x27;m wearing this");
});

it("R10 a listing that no gear slot can take has no button", () => {
  expect([button("Jewel 32763"), button(null)]).toEqual([null, null]);
});
