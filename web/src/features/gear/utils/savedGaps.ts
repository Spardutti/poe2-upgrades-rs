import type { SlotGap } from "../types/gear";

export interface SavedGaps {
  read: (key: string) => SlotGap[] | null;
  save: (key: string, gaps: SlotGap[]) => void;
}

interface Entry {
  key: string;
  gaps: SlotGap[];
}

const STORE_KEY = "gear-compares-v1";
const KEEP = 8;

/** The last 8 finished compares in storage, newest first; a bad or missing store reads as empty. */
export function createSavedGaps(storage: Pick<Storage, "getItem" | "setItem">): SavedGaps {
  const entries = (): Entry[] => parseEntries(storage.getItem(STORE_KEY));
  return {
    read: (key) => entries().find((entry) => entry.key === key)?.gaps ?? null,
    save: (key, gaps) => {
      const kept = entries().filter((entry) => entry.key !== key);
      storage.setItem(STORE_KEY, JSON.stringify([{ key, gaps }, ...kept].slice(0, KEEP)));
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
  return typeof value === "object" && value !== null && "key" in value && "gaps" in value
    && typeof value.key === "string" && Array.isArray(value.gaps);
}
