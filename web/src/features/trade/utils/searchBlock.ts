import type { SlotPair } from "../../gear/types/gear";

export function searchBlock(pair: SlotPair): string | null {
  if (pair.placement === "no_socket") {
    return "Your tree has no free jewel socket for this jewel, so there is nothing to search.";
  }
  if (pair.placement === "locked") {
    return "Your belt does not open this charm slot.";
  }
  if (pair.yours !== null || pair.target !== null) {
    return null;
  }
  if (pair.slot.startsWith("Weapon ")) {
    return "You wear nothing here, and the app cannot search an empty weapon slot yet.";
  }
  const unranked = pair.slot.startsWith("Flask ") || pair.slot.startsWith("Charm ");
  return unranked ? "You wear nothing here, and flasks and charms barely change DPS or EHP, so the app cannot rank them." : null;
}
