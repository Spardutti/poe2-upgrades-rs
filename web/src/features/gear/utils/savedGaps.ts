import type { CharacterStats, SlotGap } from "../types/gear";

export interface SavedCompare {
  gaps: SlotGap[];
  stats: CharacterStats | null;
}

export interface SavedGaps {
  read: (key: string) => SavedCompare | null;
  save: (key: string, compare: SavedCompare) => void;
}

interface Entry extends SavedCompare {
  key: string;
}

// v1 items lack item_level, defences and requirements; a new key lets them compare again.
const STORE_KEY = "gear-compares-v2";
const KEEP = 8;

/** The last 8 finished compares in storage, newest first; a bad or missing store reads as empty. */
export function createSavedGaps(storage: Pick<Storage, "getItem" | "setItem">): SavedGaps {
  const entries = (): Entry[] => parseEntries(storage.getItem(STORE_KEY));
  return {
    read: (key) => {
      const found = entries().find((entry) => entry.key === key);
      return found ? { gaps: found.gaps, stats: found.stats } : null;
    },
    save: (key, compare) => {
      const kept = entries().filter((entry) => entry.key !== key);
      storage.setItem(STORE_KEY, JSON.stringify([{ key, ...compare }, ...kept].slice(0, KEEP)));
    },
  };
}

function parseEntries(json: string | null): Entry[] {
  try {
    const value: unknown = JSON.parse(json ?? "[]");
    return Array.isArray(value) ? value.filter(isEntry) : [];
  } catch {
    return [];
  }
}

function isEntry(value: unknown): value is Entry {
  return typeof value === "object" && value !== null && "key" in value && "gaps" in value && "stats" in value
    && typeof value.key === "string" && Array.isArray(value.gaps);
}
