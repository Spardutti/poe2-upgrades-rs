import type { ScoredListing } from "../types/trade";

export function spiritAdded(upgrade: ScoredListing): number {
  return upgrade.totals.find((row) => row.stat === "Spirit")?.change ?? 0;
}
