import type { Gain, ResultSort, ScoredListing } from "../types/trade";

const RES_POINT_PCT = 0.5;

const COMPARE: Record<ResultSort, (a: ScoredListing, b: ScoredListing) => number> = {
  gain: (a, b) => b.gain.dps_pct - a.gain.dps_pct || ehpScore(b.gain) - ehpScore(a.gain),
  price: (a, b) => (a.price ?? Number.MAX_VALUE) - (b.price ?? Number.MAX_VALUE),
  dps: (a, b) => b.gain.dps_pct - a.gain.dps_pct,
  ehp: (a, b) => ehpScore(b.gain) - ehpScore(a.gain),
  res: (a, b) => b.gain.res_points - a.gain.res_points,
  value: (a, b) => (costPerEhp(a) ?? Number.POSITIVE_INFINITY) - (costPerEhp(b) ?? Number.POSITIVE_INFINITY),
};

/** The price of 1% EHP in the board's currency; null when the price is unknown or the listing adds no EHP. */
export function costPerEhp(upgrade: ScoredListing): number | null {
  return upgrade.price === null || upgrade.gain.ehp_pct <= 0 ? null : upgrade.price / upgrade.gain.ehp_pct;
}

export function sortUpgrades(upgrades: ScoredListing[], by: ResultSort): ScoredListing[] {
  return [...upgrades].sort(COMPARE[by]);
}

function ehpScore(gain: Gain): number {
  return gain.ehp_pct + gain.res_points * RES_POINT_PCT;
}
