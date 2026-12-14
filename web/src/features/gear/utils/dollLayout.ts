import type { SlotView } from "../types/gear";

export type DollArea = "w1" | "w2" | "hm" | "bd" | "gl" | "bt" | "am" | "r1" | "r2" | "be";

export interface BandGroup {
  caption: string;
  gaps: SlotView[];
}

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

export function bandGroups(gaps: SlotView[]): BandGroup[] {
  const pick = (test: (slot: string) => boolean): SlotView[] => gaps.filter((gap) => test(gap.pair.slot));
  const charms = pick((slot) => slot.startsWith("Charm "));
  const open = charms.filter((gap) => gap.pair.placement !== "locked").length;
  const groups: BandGroup[] = [
    { caption: "Weapon swap", gaps: pick((slot) => slot.endsWith(" Swap")) },
    { caption: "Flasks", gaps: pick((slot) => slot.startsWith("Flask ")) },
    { caption: `Charms · belt has ${open} of ${charms.length}`, gaps: charms },
    { caption: "Jewels in your passive tree", gaps: pick((slot) => slot.startsWith("Jewel ")) },
  ];
  return groups.filter((group) => group.gaps.length > 0);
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
