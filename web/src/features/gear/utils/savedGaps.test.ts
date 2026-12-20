import { expect, test } from "vitest";
import { characterStats, gain, item, slotGap } from "../test/gaps";
import { createSavedGaps } from "./savedGaps";

function memoryStorage(items: Record<string, string> = {}): Pick<Storage, "getItem" | "setItem"> {
  const saved = new Map(Object.entries(items));
  return {
    getItem: (key) => saved.get(key) ?? null,
    setItem: (key, value) => void saved.set(key, value),
  };
}

const boots = { gaps: [slotGap("Boots", gain(0, 12))], stats: characterStats() };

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
  const saved = createSavedGaps(memoryStorage({ "gear-compares-v2": "{oops" }));

  expect(saved.read("sparky")).toBeNull();
});

test("a compare saved before items had defences reads as null, so it compares again", () => {
  const { defences: _d, requirements: _r, item_level: _l, ...oldBoots } = item("Doom Stride");
  const old = [{ key: "sparky", gaps: [{ pair: { slot: "Boots", target_slot: "Boots", yours: oldBoots, target: null, placement: "scored" }, gap: gain(0, 12) }] }];

  const saved = createSavedGaps(memoryStorage({ "gear-compares-v1": JSON.stringify(old) }));

  expect(saved.read("sparky")).toBeNull();
});

test("a v2 entry without stats reads as null", () => {
  const entry = [{ key: "sparky", gaps: boots.gaps }];

  const saved = createSavedGaps(memoryStorage({ "gear-compares-v2": JSON.stringify(entry) }));

  expect(saved.read("sparky")).toBeNull();
});

test("a compare whose stats never came saves and reads back with null stats", () => {
  const saved = createSavedGaps(memoryStorage());

  saved.save("sparky", { gaps: boots.gaps, stats: null });

  expect(saved.read("sparky")).toEqual({ gaps: boots.gaps, stats: null });
});
