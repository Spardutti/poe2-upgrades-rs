import { renderToStaticMarkup } from "react-dom/server";
import { expect, test, vi } from "vitest";
import type { ResistPenalty } from "../types/resistPenalty";
import { ResistPenaltySelect } from "./ResistPenaltySelect";

const saved = vi.hoisted(() => ({ penalty: null as ResistPenalty | null }));

vi.mock("../hooks/useResistPenalty", () => ({
  useResistPenalty: () => [saved.penalty, () => undefined],
}));

function selectedLabel(): string | undefined {
  return /<option[^>]*selected=""[^>]*>([^<]*)<\/option>/.exec(renderToStaticMarkup(<ResistPenaltySelect />))?.[1];
}

test('saved "Act3" shows "Act 3 (-20%)" as the selected option', () => {
  saved.penalty = "Act3";

  expect(selectedLabel()).toBe("Act 3 (-20%)");
});

test('no saved penalty shows "From the build" as the selected option', () => {
  saved.penalty = null;

  expect(selectedLabel()).toBe("From the build");
});
