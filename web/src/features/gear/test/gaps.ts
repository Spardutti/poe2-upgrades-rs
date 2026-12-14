import type { Gap, Placement, SlotGap, SlotItem } from "../types/gear";

export function item(name: string, overrides: Partial<SlotItem> = {}): SlotItem {
  return {
    rarity: "RARE",
    name,
    base: "Studded Sandals",
    base_level: 1,
    item_type: "Boots",
    enchants: [],
    runes: [],
    implicits: [],
    explicits: ["+64 to maximum Mana"],
    sub_type: null,
    ...overrides,
  };
}

export function slotGap(slot: string, gap: Gap, placement: Placement = "scored"): SlotGap {
  return {
    pair: { slot, target_slot: slot, yours: item(`your ${slot}`), target: item(`target ${slot}`), placement },
    gap,
  };
}

export function gain(dps_pct: number, ehp_pct: number): Gap {
  return { kind: "gain", gain: { dps_pct, ehp_pct, res_points: 0 } };
}
