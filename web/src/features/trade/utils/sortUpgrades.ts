import type { ResultSort, ScoredListing } from "../types/trade";

const COMPARE: Record<ResultSort, (a: ScoredListing, b: ScoredListing) => number> = {
  gain: (a, b) => b.gain.dps_pct + b.gain.ehp_pct - (a.gain.dps_pct + a.gain.ehp_pct),
  price: (a, b) => (a.price ?? Number.MAX_VALUE) - (b.price ?? Number.MAX_VALUE),
  dps: (a, b) => b.gain.dps_pct - a.gain.dps_pct,
  ehp: (a, b) => b.gain.ehp_pct - a.gain.ehp_pct,
  res: (a, b) => b.gain.res_points - a.gain.res_points,
  value: (a, b) => (costPerEhp(a) ?? Number.POSITIVE_INFINITY) - (costPerEhp(b) ?? Number.POSITIVE_INFINITY),
};

export function costPerEhp(upgrade: ScoredListing): number | null {
  return upgrade.price === null || upgrade.gain.ehp_pct <= 0 ? null : upgrade.price / upgrade.gain.ehp_pct;
}

export function sortUpgrades(upgrades: ScoredListing[], by: ResultSort): ScoredListing[] {
  return [...upgrades].sort(COMPARE[by]);
}
