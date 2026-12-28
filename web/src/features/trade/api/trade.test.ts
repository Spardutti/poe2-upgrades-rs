import { beforeEach, expect, test, vi } from "vitest";
import type { TradeForm } from "../types/trade";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke, Channel: class {} }));

beforeEach(() => {
  vi.resetModules();
  invoke.mockReset();
});

test("a failed league load is tried again on the next call", async () => {
  invoke.mockRejectedValueOnce("site down").mockResolvedValueOnce([{ id: "Standard", text: "Standard" }]);
  const { loadLeagues } = await import("./trade");

  await loadLeagues();
  const second = await loadLeagues();

  expect(second).toEqual({ kind: "ready", leagues: [{ id: "Standard", text: "Standard" }] });
});

test("a loaded league list is fetched once", async () => {
  invoke.mockResolvedValue([{ id: "Standard", text: "Standard" }]);
  const { loadLeagues } = await import("./trade");

  await loadLeagues();
  await loadLeagues();

  expect(invoke).toHaveBeenCalledTimes(1);
});

test('visitHideout("abc", "q1") invokes visit_hideout with { listingId: "abc", queryId: "q1" }', async () => {
  invoke.mockResolvedValue(undefined);
  const { visitHideout } = await import("./trade");

  await visitHideout("abc", "q1");

  expect(invoke).toHaveBeenCalledWith("visit_hideout", { listingId: "abc", queryId: "q1" });
});

test("a failed must-have list is kept, so a re-render does not ask PoB again", async () => {
  invoke.mockRejectedValueOnce("PoB failed").mockResolvedValueOnce(["# to Spirit"]);
  const { loadMustHaveOptions } = await import("./trade");
  const form = { target_code: "t", target_item_set: null, target_slot: "Body Armour" } as TradeForm;

  await loadMustHaveOptions(form);
  const second = await loadMustHaveOptions(form);

  expect(second).toEqual({ kind: "failed", message: "PoB failed" });
});

test("R1 the same target with a new current_code loads the mod list again", async () => {
  invoke.mockResolvedValueOnce(["# to Spirit"]).mockResolvedValueOnce(["# to maximum Life"]);
  const { loadMustHaveOptions } = await import("./trade");
  const form = { current_code: "old", slot: "Body Armour", target_code: "t" } as TradeForm;

  await loadMustHaveOptions(form);
  const second = await loadMustHaveOptions({ ...form, current_code: "new" });

  expect(second).toEqual({ kind: "ready", mods: ["# to maximum Life"] });
});
