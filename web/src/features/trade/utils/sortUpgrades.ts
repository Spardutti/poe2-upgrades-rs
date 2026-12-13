import type { ScoredListing, UpgradeSort } from "../types/trade";

/** gain: DPS gain, then EHP gain, biggest first. gain-per-price: the larger gain per price, unknown prices last. */
export function sortUpgrades(upgrades: ScoredListing[], by: UpgradeSort): ScoredListing[] {
  const compare = by === "gain" ? byGain : byGainPerPrice;
  return [...upgrades].sort(compare);
}

function byGain(a: ScoredListing, b: ScoredListing): number {
  return b.gain.dps_pct - a.gain.dps_pct || b.gain.ehp_pct - a.gain.ehp_pct;
}

function byGainPerPrice(a: ScoredListing, b: ScoredListing): number {
  return perPrice(b) - perPrice(a);
}

function perPrice(upgrade: ScoredListing): number {
  const gain = Math.max(upgrade.gain.dps_pct, upgrade.gain.ehp_pct);
  return upgrade.price && upgrade.price > 0 ? gain / upgrade.price : Number.NEGATIVE_INFINITY;
}
