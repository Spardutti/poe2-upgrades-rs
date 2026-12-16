import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";
import type { TradeForm } from "../types/trade";
import { SpiritField } from "./SpiritField";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => new Promise(() => undefined), Channel: class {} }));

const form = { current_code: "mine", target_code: "target" } as TradeForm;

function field(showNeed: boolean): string {
  return renderToStaticMarkup(<SpiritField value="" onChange={() => undefined} form={form} pick={null} showNeed={showNeed} />);
}

it("with '# to Spirit' in Must have it works out your spirit", () => {
  expect(field(true)).toContain("Working out your spirit…");
});

it("without '# to Spirit' in Must have it shows no spirit line", () => {
  expect(field(false)).not.toContain("Working out your spirit");
});
