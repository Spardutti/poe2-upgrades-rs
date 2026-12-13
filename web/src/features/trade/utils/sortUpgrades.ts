import type { Gain, ScoredListing, UpgradeSort } from "../types/trade";

const RES_POINT_PCT = 0.5;

/** gain: DPS gain, then EHP gain with 0.5% per resistance point, biggest first. gain-per-price: the larger gain per price, unknown prices last. */
export function sortUpgrades(upgrades: ScoredListing[], by: UpgradeSort): ScoredListing[] {
  const compare = by === "gain" ? byGain : byGainPerPrice;
  return [...upgrades].sort(compare);
}

function byGain(a: ScoredListing, b: ScoredListing): number {
  return b.gain.dps_pct - a.gain.dps_pct || ehpScore(b.gain) - ehpScore(a.gain);
}

function byGainPerPrice(a: ScoredListing, b: ScoredListing): number {
  return perPrice(b) - perPrice(a);
}

function perPrice(upgrade: ScoredListing): number {
  const gain = Math.max(upgrade.gain.dps_pct, ehpScore(upgrade.gain));
  return upgrade.price && upgrade.price > 0 ? gain / upgrade.price : Number.NEGATIVE_INFINITY;
}

/** Mirrors the Rust `Gain::ehp_score`. */
function ehpScore(gain: Gain): number {
  return gain.ehp_pct + gain.res_points * RES_POINT_PCT;
}
