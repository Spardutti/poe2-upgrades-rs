import { expect, test, vi } from "vitest";
import { createCodeStore } from "./codeStore";

function memoryStorage(): Pick<Storage, "getItem" | "setItem"> {
  const items = new Map<string, string>();
  return {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => void items.set(key, value),
  };
}

test("a saved my-build code reads back", () => {
  const store = createCodeStore(memoryStorage());

  store.save("my-build", "eJyzCUgs");

  expect(store.read("my-build")).toBe("eJyzCUgs");
});

test("an unsaved key reads as an empty string", () => {
  expect(createCodeStore(memoryStorage()).read("target-build")).toBe("");
});

test("saving tells every listener once", () => {
  const store = createCodeStore(memoryStorage());
  const first = vi.fn();
  const second = vi.fn();
  store.subscribe(first);
  store.subscribe(second);

  store.save("target-build", "eJzLSM3J");

  expect([first.mock.calls.length, second.mock.calls.length]).toEqual([1, 1]);
});

test("an unsubscribed listener hears nothing", () => {
  const store = createCodeStore(memoryStorage());
  const listener = vi.fn();
  store.subscribe(listener)();

  store.save("my-build", "x");

  expect(listener).not.toHaveBeenCalled();
});
