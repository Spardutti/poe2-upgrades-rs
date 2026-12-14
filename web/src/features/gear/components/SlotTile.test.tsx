import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { gain, slotGap } from "../test/gaps";
import { SlotTile } from "./SlotTile";

function tile(gap = slotGap("Boots", gain(0, 12)), small = false): string {
  return renderToStaticMarkup(<SlotTile gap={gap} small={small} selected={false} onPick={() => undefined} />);
}

test("Boots +12% EHP has a label naming the slot, your item and the gap", () => {
  expect(tile()).toContain('aria-label="Boots: your Boots. Target&#x27;s item: +12% EHP, +0% DPS"');
});

test("Ring 1 shows both tags, DPS then EHP, before the picture", () => {
  const html = tile(slotGap("Ring 1", gain(8, 1)), true);

  expect(html).toContain('<span class="chips" aria-hidden="true"><span class="chip gain">+8% DPS</span><span class="chip gain">+1% EHP</span></span><span class="art">');
});

test("a locked charm renders 'Locked' and no button", () => {
  const html = tile(slotGap("Charm 3", { kind: "nothing_there" }, "locked"));

  expect([html.includes("Locked"), html.includes("<button")]).toEqual([true, false]);
});
