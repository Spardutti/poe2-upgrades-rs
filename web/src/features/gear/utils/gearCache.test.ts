import { expect, test, vi } from "vitest";
import { characterStats, slotGap } from "../test/gaps";
import type { GearForm, GearState } from "../types/gear";
import { createGearCache, withEvent } from "./gearCache";
import { createSavedGaps } from "./savedGaps";

const form: GearForm = { current_code: "a", target_code: "b", target_item_set: null, resist_penalty: null };
const boots = slotGap("Boots", { kind: "nothing_there" });
const ring = slotGap("Ring 1", { kind: "nothing_there" });
const pending = () => new Promise<never>(() => undefined);

function noneSaved() {
  const items = new Map<string, string>();
  return createSavedGaps({ getItem: (key) => items.get(key) ?? null, setItem: (key, value) => void items.set(key, value) });
}

test("an unstarted key reads as comparing with no slots", () => {
  expect(createGearCache(vi.fn(), noneSaved()).read("k")).toEqual({ kind: "comparing", slots: [], stats: null });
});

test("the pairs event shows every slot with no gap yet", () => {
  const state = withEvent({ kind: "comparing", slots: [], stats: null }, { kind: "pairs", pairs: [boots.pair, ring.pair] });

  expect(state).toEqual({ kind: "comparing", slots: [{ pair: boots.pair, gap: null }, { pair: ring.pair, gap: null }], stats: null });
});

test("a gap event at index 1 fills only Ring 1", () => {
  const before: GearState = { kind: "comparing", slots: [{ pair: boots.pair, gap: null }, { pair: ring.pair, gap: null }], stats: null };

  const state = withEvent(before, { kind: "gap", index: 1, gap: ring.gap });

  expect(state).toEqual({ kind: "comparing", slots: [{ pair: boots.pair, gap: null }, ring], stats: null });
});

test("the stats event keeps the slots and adds your totals", () => {
  const before: GearState = { kind: "comparing", slots: [{ pair: boots.pair, gap: null }], stats: null };

  const state = withEvent(before, { kind: "stats", stats: characterStats() });

  expect(state).toEqual({ kind: "comparing", slots: [{ pair: boots.pair, gap: null }], stats: characterStats() });
});

test("events streamed by the compare reach the cache", () => {
  const cache = createGearCache((_form, onEvent) => {
    onEvent({ kind: "pairs", pairs: [boots.pair] });
    return pending();
  }, noneSaved());

  cache.start("k", form);

  expect(cache.read("k")).toEqual({ kind: "comparing", slots: [{ pair: boots.pair, gap: null }], stats: null });
});

test("starting the same key twice compares once", () => {
  const compare = vi.fn(pending);
  const cache = createGearCache(compare, noneSaved());

  cache.start("k", form);
  cache.start("k", form);

  expect(compare).toHaveBeenCalledTimes(1);
});

test("a finished compare reads as done with its gaps", async () => {
  const cache = createGearCache(() => Promise.resolve([boots]), noneSaved());

  cache.start("k", form);
  await Promise.resolve();

  expect(cache.read("k")).toEqual({ kind: "done", slots: [boots], stats: null });
});

test("stats streamed before the end stay on the done state and are saved", async () => {
  const saved = noneSaved();
  const cache = createGearCache((_form, onEvent) => {
    onEvent({ kind: "stats", stats: characterStats() });
    return Promise.resolve([boots]);
  }, saved);

  cache.start("k", form);
  await Promise.resolve();

  expect([cache.read("k"), saved.read("k")]).toEqual([
    { kind: "done", slots: [boots], stats: characterStats() },
    { gaps: [boots], stats: characterStats() },
  ]);
});

test("a rejected compare reads as failed with its message", async () => {
  const cache = createGearCache(() => Promise.reject("PoB timed out"), noneSaved());

  cache.start("k", form);
  await Promise.resolve();

  expect(cache.read("k")).toEqual({ kind: "failed", message: "PoB timed out" });
});

test("retry compares the same key again", () => {
  const compare = vi.fn(pending);
  const cache = createGearCache(compare, noneSaved());

  cache.start("k", form);
  cache.retry("k", form);

  expect(compare).toHaveBeenCalledTimes(2);
});

test("a compare saved last launch reads as done without comparing", () => {
  const saved = noneSaved();
  saved.save("k", { gaps: [boots], stats: characterStats() });
  const compare = vi.fn(pending);

  const cache = createGearCache(compare, saved);
  cache.start("k", form);

  expect([cache.read("k"), compare.mock.calls.length]).toEqual([{ kind: "done", slots: [boots], stats: characterStats() }, 0]);
});

test("a finished compare is saved for the next launch", async () => {
  const saved = noneSaved();
  const cache = createGearCache(() => Promise.resolve([boots]), saved);

  cache.start("k", form);
  await Promise.resolve();

  expect(saved.read("k")).toEqual({ gaps: [boots], stats: null });
});

test("retry compares again even when a compare was saved", () => {
  const saved = noneSaved();
  saved.save("k", { gaps: [boots], stats: null });
  const compare = vi.fn(pending);
  const cache = createGearCache(compare, saved);

  cache.start("k", form);
  cache.retry("k", form);

  expect(compare).toHaveBeenCalledTimes(1);
});

test("a compare where PoB failed in a slot is not saved for the next launch", async () => {
  const saved = noneSaved();
  const broken = slotGap("Ring 1", { kind: "cant_score", message: "the PoB worker is gone" });
  const cache = createGearCache(() => Promise.resolve([boots, broken]), saved);

  cache.start("k", form);
  await Promise.resolve();

  expect(saved.read("k")).toBeNull();
});
