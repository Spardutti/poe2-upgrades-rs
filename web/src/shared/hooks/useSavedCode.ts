import { useSyncExternalStore } from "react";
import { createCodeStore, type SavedCodeKey } from "../utils/codeStore";

const store = createCodeStore(localStorage);

/** A pasted PoB code kept on this computer; every screen using the same key sees each change. */
export function useSavedCode(key: SavedCodeKey): [string, (code: string) => void] {
  const code = useSyncExternalStore(store.subscribe, () => store.read(key));
  return [code, (next) => store.save(key, next)];
}
