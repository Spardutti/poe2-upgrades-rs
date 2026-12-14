import { expect, test } from "vitest";
import { gain, slotGap } from "../test/gaps";
import { createSavedGaps } from "./savedGaps";

function memoryStorage(items: Record<string, string> = {}): Pick<Storage, "getItem" | "setItem"> {
  const saved = new Map(Object.entries(items));
  return {
    getItem: (key) => saved.get(key) ?? null,
    setItem: (key, value) => void saved.set(key, value),
  };
}

const boots = [slotGap("Boots", gain(0, 12))];

test("a saved compare reads back for its key", () => {
  const saved = createSavedGaps(memoryStorage());

  saved.save("sparky", boots);

  expect(saved.read("sparky")).toEqual(boots);
});

test("another key reads as null", () => {
  const saved = createSavedGaps(memoryStorage());
  saved.save("sparky", boots);

  expect(saved.read("hexbrand")).toBeNull();
});

test("the ninth compare drops the oldest", () => {
  const saved = createSavedGaps(memoryStorage());
  for (const key of ["k1", "k2", "k3", "k4", "k5", "k6", "k7", "k8", "k9"]) {
    saved.save(key, boots);
  }

  expect([saved.read("k1"), saved.read("k2")]).toEqual([null, boots]);
});

test("saving a key again keeps one entry for it", () => {
  const saved = createSavedGaps(memoryStorage());
  for (const key of ["k1", "k2", "k3", "k4", "k5", "k6", "k7", "k8"]) {
    saved.save(key, boots);
  }

  saved.save("k1", boots);
  saved.save("k9", boots);

  expect([saved.read("k1"), saved.read("k2")]).toEqual([boots, null]);
});

test("a broken store reads as empty", () => {
  const saved = createSavedGaps(memoryStorage({ "gear-compares-v1": "{oops" }));

  expect(saved.read("sparky")).toBeNull();
});
