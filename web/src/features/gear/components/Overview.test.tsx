import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { Overview } from "./Overview";

test("R4 a failed read talks about your gear, not two builds", () => {
  const html = renderToStaticMarkup(<Overview compare={{ state: { kind: "failed", message: "your build: bad code" }, retry: () => undefined }} onPick={() => undefined} />);

  expect(html.replace(/<[^>]+>/g, "|")).toMatch(/Could not read your gear\|+your build: bad code/);
});
