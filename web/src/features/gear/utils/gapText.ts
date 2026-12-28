import { assertNever } from "../../upgrade/utils/assertNever";
import type { Gap, Placement, SlotView } from "../types/gear";

export type Tone = "gain" | "loss" | "flat";

export interface GapChip {
  text: string;
  tone: Tone;
}

const UNPLACED: Record<Placement, string> = {
  scored: "Nothing to gain here",
  swap_only: "PoB counts your main set only",
  no_socket: "No free jewel socket in your tree",
  locked: "Your belt does not open this charm slot",
};

export function gapLine(gap: Gap, unique: boolean): string {
  switch (gap.kind) {
    case "gain": {
      const parts = statParts(gap.gain.dps_pct, gap.gain.ehp_pct).map(([value, stat]) => `${pct(value)} ${stat}`);
      return `Target's item: ${parts.join(", ")}${unique ? " (unique)" : ""}`;
    }
    case "nothing_there":
      return "No target item to compare";
    case "unplaced":
      return UNPLACED[gap.placement];
    case "cant_score":
      return `Can't compare: ${gap.message}`;
    default:
      return assertNever(gap);
  }
}

/** gapLine for a doll slot, or a waiting line while PoB has not tried the target's item. */
export function slotLine({ pair, gap }: SlotView): string {
  return gap === null ? "Comparing with the target's item…" : gapLine(gap, pair.target?.rarity === "UNIQUE");
}

/** One tag per stat, the larger first; both at 0 is one "Same" tag; nothing when there is nothing to compare. */
export function gapChips(gap: Gap): GapChip[] {
  if (gap.kind !== "gain") {
    return [];
  }
  const parts = statParts(gap.gain.dps_pct, gap.gain.ehp_pct);
  if (parts.every(([value]) => round(value) === 0)) {
    return [{ text: "Same", tone: "flat" }];
  }
  return parts.map(([value, stat]) => ({ text: `${pct(value)} ${stat}`, tone: tone(value) }));
}

export function pct(value: number): string {
  const shown = round(value);
  return `${shown >= 0 ? "+" : ""}${shown}%`;
}

function statParts(dps: number, ehp: number): [[number, string], [number, string]] {
  return dps >= ehp ? [[dps, "DPS"], [ehp, "EHP"]] : [[ehp, "EHP"], [dps, "DPS"]];
}

function tone(value: number): Tone {
  const shown = round(value);
  return shown > 0 ? "gain" : shown < 0 ? "loss" : "flat";
}

function round(value: number): number {
  return Number(value.toFixed(Math.abs(value) >= 10 ? 0 : 1)) || 0;
}
