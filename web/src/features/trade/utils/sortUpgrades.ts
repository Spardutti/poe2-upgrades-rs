import type { Gain, ResultSort, ScoredListing } from "../types/trade";

const RES_POINT_PCT = 0.5;

const COMPARE: Record<ResultSort, (a: ScoredListing, b: ScoredListing) => number> = {
  gain: (a, b) => b.gain.dps_pct - a.gain.dps_pct || ehpScore(b.gain) - ehpScore(a.gain),
  price: (a, b) => (a.price ?? Number.MAX_VALUE) - (b.price ?? Number.MAX_VALUE),
  dps: (a, b) => b.gain.dps_pct - a.gain.dps_pct,
  ehp: (a, b) => ehpScore(b.gain) - ehpScore(a.gain),
};

export function sortUpgrades(upgrades: ScoredListing[], by: ResultSort): ScoredListing[] {
  return [...upgrades].sort(COMPARE[by]);
}

function ehpScore(gain: Gain): number {
  return gain.ehp_pct + gain.res_points * RES_POINT_PCT;
}
