import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import type { ResistPenalty } from "../types/resistPenalty";
import { ResistPenaltySelect } from "./ResistPenaltySelect";

function selectedLabel(value: ResistPenalty | null): string | undefined {
  const html = renderToStaticMarkup(<ResistPenaltySelect value={value} onChange={() => undefined} />);
  return /<option[^>]*selected=""[^>]*>([^<]*)<\/option>/.exec(html)?.[1];
}

test('"Act3" shows "Act 3 (-20%)" as the selected option', () => {
  expect(selectedLabel("Act3")).toBe("Act 3 (-20%)");
});

test('no penalty shows "From the build" as the selected option', () => {
  expect(selectedLabel(null)).toBe("From the build");
});
