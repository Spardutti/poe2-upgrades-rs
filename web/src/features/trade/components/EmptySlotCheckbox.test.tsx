import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { item } from "../../gear/test/gaps";
import type { SlotItem } from "../../gear/types/gear";
import type { SlotSearch } from "../hooks/useSlotSearch";
import { EmptySlotCheckbox } from "./EmptySlotCheckbox";

const LABEL = "Compare as if this slot is empty";

function checkbox(slot: string, yours: SlotItem | null, ignoreEquipped = false): string {
  const search = { fields: { ignoreEquipped }, set: {} } as SlotSearch;
  return renderToStaticMarkup(<EmptySlotCheckbox pair={{ slot, target_slot: slot, yours, target: null, placement: "scored" }} search={search} />);
}

test("an Amulet slot with Phoenix Idol worn shows the choice unticked", () => {
  const html = checkbox("Amulet", item("Phoenix Idol"));
  expect(html).toContain(LABEL);
  expect(html).toContain('aria-checked="false"');
});

test("ignoreEquipped true shows the choice ticked", () => {
  expect(checkbox("Amulet", item("Phoenix Idol"), true)).toContain('aria-checked="true"');
});

test.each(["Jewel 123", "Weapon 1 Swap", "Weapon 1", "Weapon 2"])("slot %s shows no choice", (slot) => {
  expect(checkbox(slot, item("Phoenix Idol"))).toBe("");
});

test("an Amulet slot with nothing worn shows no choice", () => {
  expect(checkbox("Amulet", null)).toBe("");
});
