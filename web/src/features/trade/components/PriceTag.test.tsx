import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { PriceTag } from "./PriceTag";

test.each([
  { amount: 92.894, shown: "92.9" },
  { amount: 1, shown: "1" },
])("$amount exalted shows $shown before the currency", ({ amount, shown }) => {
  const html = renderToStaticMarkup(<PriceTag amount={amount} currency="exalted" />);

  expect(html).toBe(`<span class="price-tag">${shown}<span class="cur-name">exalted</span></span>`);
});

test("no amount reads 'price unknown'", () => {
  expect(renderToStaticMarkup(<PriceTag amount={null} currency="exalted" />)).toContain("price unknown");
});
