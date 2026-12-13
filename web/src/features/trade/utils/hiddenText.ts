import type { HiddenCounts } from "../types/trade";

const REASON_TEXT = {
  not_better: "no change",
  ehp_loss_too_big: "lose too much EHP",
  dps_loss_too_big: "lose too much DPS",
  spirit_short: "not enough spirit",
} as const satisfies Record<keyof HiddenCounts, string>;

const REASONS = Object.keys(REASON_TEXT) as (keyof HiddenCounts)[];

export function hiddenTotal(counts: HiddenCounts): number {
  return REASONS.reduce((sum, reason) => sum + counts[reason], 0);
}

/** "100 hidden (60 no change, 30 lose too much EHP, 10 lose too much DPS)"; reasons at 0 are left out. */
export function hiddenText(counts: HiddenCounts): string {
  const parts = REASONS.filter((reason) => counts[reason] > 0).map(
    (reason) => `${counts[reason]} ${REASON_TEXT[reason]}`,
  );
  const total = `${hiddenTotal(counts)} hidden`;
  return parts.length === 0 ? total : `${total} (${parts.join(", ")})`;
}
