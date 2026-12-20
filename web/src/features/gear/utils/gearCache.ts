import type { CharacterStats, GearEvent, GearForm, GearState, SlotGap, SlotView } from "../types/gear";
import type { SavedGaps } from "./savedGaps";

type Compare = (form: GearForm, onEvent: (event: GearEvent) => void) => Promise<SlotGap[]>;

export interface GearCache {
  read: (key: string) => GearState;
  start: (key: string, form: GearForm) => void;
  retry: (key: string, form: GearForm) => void;
  subscribe: (listener: () => void) => () => void;
}

const STARTING: GearState = { kind: "comparing", slots: [], stats: null };

/** One compare per form, kept in saved across launches; retry always compares again. */
export function createGearCache(compare: Compare, saved: SavedGaps): GearCache {
  const states = new Map<string, GearState>();
  const listeners = new Set<() => void>();
  const set = (key: string, state: GearState): void => {
    states.set(key, state);
    listeners.forEach((listener) => listener());
  };
  const run = (key: string, form: GearForm): void => runCompare({ compare, saved, states, set }, key, form);
  return {
    read: (key) => states.get(key) ?? STARTING,
    start: (key, form) => {
      if (!states.has(key)) {
        startCompare({ saved, set, run }, key, form);
      }
    },
    retry: run,
    subscribe: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

interface Runner {
  compare: Compare;
  saved: SavedGaps;
  states: Map<string, GearState>;
  set: (key: string, state: GearState) => void;
}

function runCompare({ compare, saved, states, set }: Runner, key: string, form: GearForm): void {
  set(key, STARTING);
  compare(form, (event) => set(key, withEvent(states.get(key) ?? STARTING, event))).then(
    (gaps) => {
      const stats = statsOf(states.get(key));
      if (!gaps.some((slot) => slot.gap.kind === "cant_score")) {
        saved.save(key, { gaps, stats });
      }
      set(key, { kind: "done", slots: gaps, stats });
    },
    (error: unknown) => set(key, { kind: "failed", message: String(error) }),
  );
}

interface Starter {
  saved: SavedGaps;
  set: (key: string, state: GearState) => void;
  run: (key: string, form: GearForm) => void;
}

function startCompare({ saved, set, run }: Starter, key: string, form: GearForm): void {
  const known = saved.read(key);
  if (known === null) {
    run(key, form);
  } else {
    set(key, { kind: "done", slots: known.gaps, stats: known.stats });
  }
}

export function withEvent(state: GearState, event: GearEvent): GearState {
  if (state.kind !== "comparing") {
    return state;
  }
  if (event.kind === "pairs") {
    return { ...state, slots: event.pairs.map((pair): SlotView => ({ pair, gap: null })) };
  }
  if (event.kind === "stats") {
    return { ...state, stats: event.stats };
  }
  const slots = state.slots.map((slot, at) => (at === event.index ? { ...slot, gap: event.gap } : slot));
  return { ...state, slots };
}

function statsOf(state: GearState | undefined): CharacterStats | null {
  return state?.kind === "comparing" ? state.stats : null;
}
