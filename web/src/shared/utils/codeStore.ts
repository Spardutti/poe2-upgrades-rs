export type SavedCodeKey = "my-build" | "target-build" | "resist-penalty";

export interface CodeStore {
  read: (key: SavedCodeKey) => string;
  save: (key: SavedCodeKey, code: string) => void;
  subscribe: (listener: () => void) => () => void;
}

/** Saved PoB codes in storage; every listener hears each save. */
export function createCodeStore(storage: Pick<Storage, "getItem" | "setItem">): CodeStore {
  const listeners = new Set<() => void>();
  return {
    read: (key) => storage.getItem(key) ?? "",
    save: (key, code) => {
      storage.setItem(key, code);
      listeners.forEach((listener) => listener());
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}
