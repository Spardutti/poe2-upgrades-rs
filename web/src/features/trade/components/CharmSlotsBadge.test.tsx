import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { CharmSlotsBadge } from "./CharmSlotsBadge";

test.each([
  { listing: 1, yours: 2, text: "Fewer charm slots: 1, yours has 2", color: "bg-warn-soft" },
  { listing: 3, yours: 2, text: "More charm slots: 3, yours has 2", color: "bg-gain-soft" },
])("a belt with $listing slots against your $yours reads '$text'", ({ listing, yours, text, color }) => {
  const html = renderToStaticMarkup(<CharmSlotsBadge change={{ listing, yours }} />);

  expect([html.includes(text), html.includes(color)]).toEqual([true, true]);
});
