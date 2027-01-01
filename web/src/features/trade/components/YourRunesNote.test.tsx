import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { YourRunesNote } from "./YourRunesNote";

it("says to add your runes, lists each one, and warns that they do not move over", () => {
  const html = renderToStaticMarkup(<YourRunesNote runes={["+18% to Fire Resistance", "Bonded: +20 to maximum Life"]} />);

  expect(html.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim()).toBe(
    "Needs your runes to reach these numbers +18% to Fire Resistance Bonded: +20 to maximum Life Runes do not move between items, so you need new ones. They replace any runes already on it.",
  );
});
