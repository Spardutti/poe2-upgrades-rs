import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { type ItemWearer, WearItem } from "../../characters/hooks/wearItemContext";
import { WornItemBar } from "./WornItemBar";

function bar(slot: string, changedSlot: string | null): string {
  const wearer: ItemWearer = { wear: () => Promise.resolve(), changedSlot, undo: () => undefined };
  return renderToStaticMarkup(<WearItem value={wearer}><WornItemBar slot={slot} /></WearItem>);
}

function words(html: string): string {
  return html.replace(/<[^>]+>/g, "");
}

it("R5 after boots change the Boots page offers Undo", () => {
  expect(words(bar("Boots", "Boots"))).toBe("I changed this itemYour build is updated.Undo");
});

it("R5 after boots change the Helmet page has no Undo", () => {
  expect(words(bar("Helmet", "Boots"))).toBe("I changed this item");
});

it("before any change the Boots page offers the paste box alone", () => {
  expect(words(bar("Boots", null))).toBe("I changed this item");
});

it("without a character around it the bar is empty", () => {
  expect(renderToStaticMarkup(<WornItemBar slot="Boots" />)).toBe("");
});

it("R10 slot Jewel 32763 shows no button", () => {
  expect(bar("Jewel 32763", null)).toBe("");
});
