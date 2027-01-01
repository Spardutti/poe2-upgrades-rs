import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { PasteItemForm } from "./PasteItemDialog";

function form(problem: string | null, isPending: boolean): string {
  return renderToStaticMarkup(<PasteItemForm problem={problem} isPending={isPending} onSubmit={() => undefined} />);
}

it("R3 an empty box cannot be saved", () => {
  expect(form(null, false)).toMatch(/<button[^>]* disabled=""[^>]*>I&#x27;m wearing this<\/button>/);
});

it("while the item goes on the button says so", () => {
  expect(form(null, true)).toMatch(/<button[^>]* disabled=""[^>]*>Putting it on…<\/button>/);
});

it("R2 a refused item shows the reason as an alert", () => {
  expect(form("this item does not go in Boots", false)).toMatch(/<p role="alert"[^>]*>this item does not go in Boots<\/p>/);
});
