import type { Labels, ScoredListing } from "../types/trade";

export const PICKS: { label: keyof Labels; title: string }[] = [
  { label: "best_dps", title: "Best DPS" },
  { label: "best_ehp", title: "Best EHP" },
  { label: "cheapest_dps", title: "Cheapest DPS" },
  { label: "cheapest_ehp", title: "Cheapest EHP" },
];

/** Listing id to the pick titles it won, in card order. */
export function pickBadges(labels: Labels, upgrades: ScoredListing[]): Map<string, string[]> {
  const badges = new Map<string, string[]>();
  for (const { label, title } of PICKS) {
    const index = labels[label];
    const upgrade = index === null ? undefined : upgrades[index];
    if (upgrade) {
      badges.set(upgrade.listing.id, [...(badges.get(upgrade.listing.id) ?? []), title]);
    }
  }
  return badges;
}
