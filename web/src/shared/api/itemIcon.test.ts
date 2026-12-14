import { afterEach, expect, test, vi } from "vitest";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke, convertFileSrc: (path: string) => `asset://${path}` }));

afterEach(() => {
  vi.useRealTimers();
  vi.resetModules();
  invoke.mockReset();
});

test("a failed lookup is not asked again within a minute", async () => {
  vi.useFakeTimers();
  invoke.mockRejectedValue("rate limited");
  const { itemIcon } = await import("./itemIcon");
  const request = { kind: "item", name: "Sorrow Roar", base: "Gelid Staff", unique: false } as const;

  await itemIcon(request);
  vi.advanceTimersByTime(30_000);
  await itemIcon(request);

  expect(invoke).toHaveBeenCalledTimes(1);
});

test("a failed lookup is asked again after a minute", async () => {
  vi.useFakeTimers();
  invoke.mockRejectedValue("rate limited");
  const { itemIcon } = await import("./itemIcon");
  const request = { kind: "item", name: "Sorrow Roar", base: "Gelid Staff", unique: false } as const;

  await itemIcon(request);
  vi.advanceTimersByTime(61_000);
  await itemIcon(request);

  expect(invoke).toHaveBeenCalledTimes(2);
});
