import { invoke } from "@tauri-apps/api/core";
import type { ItemSetChoice } from "../types/character";

const sets = new Map<string, Promise<ItemSetChoice[] | null>>();

export function loadItemSets(code: string): Promise<ItemSetChoice[] | null> {
  let found = sets.get(code);
  if (found === undefined) {
    found = invoke<ItemSetChoice[]>("target_variants", { code }).catch(() => null);
    sets.set(code, found);
  }
  return found;
}
