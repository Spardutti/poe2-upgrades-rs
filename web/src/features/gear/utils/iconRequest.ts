import type { IconRequest } from "../../../shared/api/itemIcon";
import type { SlotItem } from "../types/gear";

export function iconRequest(item: SlotItem): IconRequest {
  const unique = item.rarity === "UNIQUE" || item.rarity === "RELIC";
  return { kind: "item", name: item.name, base: item.base, unique };
}
