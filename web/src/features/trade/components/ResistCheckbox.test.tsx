import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import type { SlotSearch } from "../hooks/useSlotSearch";
import { ResistCheckbox } from "./ResistCheckbox";

function checkbox(slot: string, keepResists = true): string {
  const search = { fields: { keepResists }, set: {} } as SlotSearch;
  return renderToStaticMarkup(<ResistCheckbox slot={slot} search={search} />);
}

test.each([true, false])("R3 Gloves with keepResists %s shows the box ticked %s", (keepResists) => {
  const html = checkbox("Gloves", keepResists);
  expect(html).toContain("Keep my resistances capped");
  expect(html).toContain(`aria-checked="${keepResists}"`);
});

test.each(["Jewel 123", "Weapon 1 Swap"])("R3 slot %s shows no choice", (slot) => {
  expect(checkbox(slot)).toBe("");
});
