import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { VariantPicker } from "./VariantPicker";

test("a blank target code says the variants show once the code can be read", () => {
  const html = renderToStaticMarkup(<VariantPicker targetCode=" " value={null} onChange={() => undefined} />);

  expect(html).toContain("The variants show once the target code can be read.");
});
