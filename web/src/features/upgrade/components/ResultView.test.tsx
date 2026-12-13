import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { ResultView } from "./ResultView";

test("a stale result announces the run-again note as a status", () => {
  const html = renderToStaticMarkup(<ResultView result={{ kind: "stale" }} isPending={false} />);
  expect(html).toBe('<p role="status" class="same">Inputs changed, run again.</p>');
});
