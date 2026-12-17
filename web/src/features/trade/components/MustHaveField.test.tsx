import { renderToStaticMarkup } from "react-dom/server";
import { expect, test, vi } from "vitest";
import type { TradeForm } from "../types/trade";
import { MustHaveField } from "./MustHaveField";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => new Promise(() => undefined), Channel: class {} }));

test("a saved '# to Spirit' shows with its remove button while the mod list loads", () => {
  const html = renderToStaticMarkup(<MustHaveField label="Must have" id="must" form={{} as TradeForm} chosen={["# to Spirit"]} onChange={() => undefined} />);

  expect(html).toContain('aria-label="Remove # to Spirit"');
});
