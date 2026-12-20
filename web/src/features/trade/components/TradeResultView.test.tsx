import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { TradeResultView } from "./TradeResultView";

test("a stale result announces the run-again note as a status", () => {
  const html = renderToStaticMarkup(
    <TradeResultView result={{ kind: "stale" }} isPending={false} progress={null} onSearch={() => undefined} onPickSpirit={() => undefined} />,
  );
  expect(html).toBe('<p role="status" class="text-sm text-muted-foreground">Inputs changed, run again.</p>');
});
