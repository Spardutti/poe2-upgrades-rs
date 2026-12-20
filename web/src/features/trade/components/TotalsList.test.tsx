import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { TotalsList } from "./TotalsList";

test("lightning 61 to 75 reads green 'Lightning res 61% → 75% (+14%)'", () => {
  const html = renderToStaticMarkup(<TotalsList totals={[{ stat: "LightningRes", before: 61, after: 75, change: 14 }]} />);

  const text = html.replace(/<!-- -->|<[^>]+>/g, "");
  expect([html.includes('<li class="text-gain">'), text]).toEqual([true, "Lightning res 61% → 75% (+14%)"]);
});

test("cold 75 to 69 is red", () => {
  const html = renderToStaticMarkup(<TotalsList totals={[{ stat: "ColdRes", before: 75, after: 69, change: -6 }]} />);

  expect(html).toContain('<li class="text-loss">');
});

test("a stat that moves less than one shown digit is left out", () => {
  const totals = [{ stat: "Life" as const, before: 600, after: 600.2, change: 0.2 }];

  expect(renderToStaticMarkup(<TotalsList totals={totals} />)).toBe("");
});
