import type { AttributeFlag, Gain, ResistFlag, SpeedDrop } from "../types/trade";

export function formatGain(gain: Gain): string {
  const text = `${signed(gain.dps_pct)} DPS, ${signed(gain.ehp_pct)} EHP`;
  const points = Math.round(gain.res_points);
  return points === 0 ? text : `${text}, ${points > 0 ? "+" : ""}${points} res`;
}

export function formatFlag(flag: ResistFlag): string {
  return "LowersUncapped" in flag
    ? `lowers your uncapped ${flag.LowersUncapped.toLowerCase()} resistance`
    : `drops ${flag.DropsBelowCap.toLowerCase()} resistance below cap`;
}

export function formatAttributeFlag(flag: AttributeFlag): string {
  return `needs ${flag.needs} ${flag.attribute}, you would have ${flag.has}`;
}

export function formatSpeedDrop(drop: SpeedDrop): string {
  return `${drop.listing}% movement speed, your boots have ${drop.yours}%`;
}

export function formatAmount(amount: number | null, currency: string): string {
  return amount === null ? "price unknown" : `${Number(amount.toFixed(1))} ${currency}`;
}

function signed(pct: number): string {
  return `${pct >= 0 ? "+" : ""}${pct.toFixed(1)}%`;
}
