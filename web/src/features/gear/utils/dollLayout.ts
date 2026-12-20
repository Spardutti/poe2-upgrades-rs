import type { SlotView } from "../types/gear";

export type DollArea = "w1" | "w2" | "hm" | "bd" | "gl" | "bt" | "am" | "r1" | "r2" | "be";

const AREAS: Record<string, DollArea> = {
  "Weapon 1": "w1",
  "Weapon 2": "w2",
  Helmet: "hm",
  "Body Armour": "bd",
  Gloves: "gl",
  Boots: "bt",
  Amulet: "am",
  "Ring 1": "r1",
  "Ring 2": "r2",
  Belt: "be",
};

const LABELS: Record<string, string> = {
  "Weapon 1 Swap": "Weapon 1 swap",
  "Weapon 2 Swap": "Weapon 2 swap",
  "Flask 1": "Life flask",
  "Flask 2": "Mana flask",
};

export function dollArea(slot: string): DollArea | null {
  return AREAS[slot] ?? null;
}

export function slotLabel(slot: string): string {
  return slot.startsWith("Jewel ") ? "Jewel" : (LABELS[slot] ?? slot);
}

export function farthestSlot(gaps: SlotView[]): SlotView | null {
  let best: SlotView | null = null;
  let bestGain = 0;
  for (const gap of gaps) {
    const gain = gap.gap?.kind === "gain" ? Math.max(gap.gap.gain.dps_pct, gap.gap.gain.ehp_pct) : 0;
    if (gain > bestGain) {
      best = gap;
      bestGain = gain;
    }
  }
  return best;
}
