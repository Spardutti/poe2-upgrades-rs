import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { YourRunesNote } from "./YourRunesNote";

it("says the numbers count your runes as totals, and asks only for the ones the item lacks", () => {
  const html = renderToStaticMarkup(<YourRunesNote runes={["+18% to Fire Resistance", "Bonded: +20 to maximum Life"]} />);

  expect(html.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim()).toBe(
    "These numbers count your runes, not the ones on it +18% to Fire Resistance Bonded: +20 to maximum Life Each line is a total, so it can come from two runes. Runes do not move between items: add only the ones this item does not have yet.",
  );
});
