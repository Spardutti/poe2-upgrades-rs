import { expect, test, vi } from "vitest";
import { createCurrencyStore } from "./currencyStore";

function memoryStorage(items: Record<string, string> = {}): Pick<Storage, "getItem" | "setItem"> {
  const saved = new Map(Object.entries(items));
  return {
    getItem: (key) => saved.get(key) ?? null,
    setItem: (key, value) => void saved.set(key, value),
  };
}

test("with nothing saved the currency is exalted", () => {
  expect(createCurrencyStore(memoryStorage()).read()).toBe("exalted");
});

test("divine picked before a restart is still divine after it", () => {
  const storage = memoryStorage();
  createCurrencyStore(storage).save("divine");

  expect(createCurrencyStore(storage).read()).toBe("divine");
});

test("a saved currency the app does not know reads as exalted", () => {
  expect(createCurrencyStore(memoryStorage({ "max-spend-currency": "mirror" })).read()).toBe("exalted");
});

test("save tells a listener once, and not after it unsubscribes", () => {
  const store = createCurrencyStore(memoryStorage());
  const listener = vi.fn();
  const unsubscribe = store.subscribe(listener);

  store.save("chaos");
  unsubscribe();
  store.save("divine");

  expect(listener).toHaveBeenCalledTimes(1);
});
