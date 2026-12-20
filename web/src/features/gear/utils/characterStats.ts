import type { Stat, StatChange } from "../../upgrade/types/outcome";
import type { CharacterStats } from "../types/gear";

const CHANGED_KEY: Partial<Record<Stat, keyof CharacterStats>> = {
  Life: "life",
  EnergyShield: "energy_shield",
  FireRes: "fire_res",
  ColdRes: "cold_res",
  LightningRes: "lightning_res",
  ChaosRes: "chaos_res",
  Spirit: "spirit",
};

export const RES_CAP = 75;

export function withChanges(stats: CharacterStats, changes: StatChange[]): CharacterStats {
  const next = { ...stats };
  for (const change of changes) {
    const key = CHANGED_KEY[change.stat];
    if (key) {
      next[key] = change.after;
    }
    if (change.stat === "Spirit") {
      next.spirit_unreserved += change.change;
    }
  }
  return next;
}

export function capShare(res: number): number {
  return Math.max(0, Math.min(res, RES_CAP)) / RES_CAP;
}
