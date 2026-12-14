import type { GearEvent, GearForm, GearState, SlotGap, SlotView } from "../types/gear";
import type { SavedGaps } from "./savedGaps";

type Compare = (form: GearForm, onEvent: (event: GearEvent) => void) => Promise<SlotGap[]>;

export interface GearCache {
  read: (key: string) => GearState;
  start: (key: string, form: GearForm) => void;
  retry: (key: string, form: GearForm) => void;
  subscribe: (listener: () => void) => () => void;
}

const STARTING: GearState = { kind: "comparing", slots: [] };

/** One compare per form, kept in saved across launches; retry always compares again. */
export function createGearCache(compare: Compare, saved: SavedGaps): GearCache {
  const states = new Map<string, GearState>();
  const listeners = new Set<() => void>();
  const set = (key: string, state: GearState): void => {
    states.set(key, state);
    listeners.forEach((listener) => listener());
  };
  const run = (key: string, form: GearForm): void => {
    set(key, STARTING);
    compare(form, (event) => set(key, withEvent(states.get(key) ?? STARTING, event))).then(
      (gaps) => {
        saved.save(key, gaps);
        set(key, { kind: "done", slots: gaps });
      },
      (error: unknown) => set(key, { kind: "failed", message: String(error) }),
    );
  };
  return {
    read: (key) => states.get(key) ?? STARTING,
    start: (key, form) => {
      if (states.has(key)) {
        return;
      }
      const known = saved.read(key);
      if (known === null) {
        run(key, form);
      } else {
        set(key, { kind: "done", slots: known });
      }
    },
    retry: run,
    subscribe: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

export function withEvent(state: GearState, event: GearEvent): GearState {
  if (state.kind !== "comparing") {
    return state;
  }
  if (event.kind === "pairs") {
    return { kind: "comparing", slots: event.pairs.map((pair): SlotView => ({ pair, gap: null })) };
  }
  const slots = state.slots.map((slot, at) => (at === event.index ? { ...slot, gap: event.gap } : slot));
  return { kind: "comparing", slots };
}
