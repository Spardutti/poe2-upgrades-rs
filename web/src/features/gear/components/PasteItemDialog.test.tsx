import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { PasteItemForm } from "./PasteItemDialog";

it("R3 an empty box cannot be saved", () => {
  const html = renderToStaticMarkup(<PasteItemForm onWear={() => Promise.resolve()} onClose={() => undefined} />);

  expect(html).toMatch(/<button[^>]* disabled=""[^>]*>I&#x27;m wearing this<\/button>/);
});
