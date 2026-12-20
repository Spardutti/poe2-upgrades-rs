import type { CharacterStats, Gap, Placement, SlotGap, SlotItem } from "../types/gear";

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
    item_level: null,
    defences: { armour: 0, evasion: 0, energy_shield: 0 },
    requirements: { level: 0, str: 0, dex: 0, int: 0 },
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

export function characterStats(overrides: Partial<CharacterStats> = {}): CharacterStats {
  return {
    life: 2104,
    energy_shield: 1320,
    mana: 980,
    spirit: 119,
    spirit_unreserved: 19,
    evasion: 1850,
    armour: 0,
    movement_speed: 20,
    fire_res: 61,
    cold_res: 75,
    lightning_res: 52,
    chaos_res: -12,
    ...overrides,
  };
}
