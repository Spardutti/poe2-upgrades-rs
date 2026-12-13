import type { Gain, ResistFlag } from "../types/trade";

export function formatGain(gain: Gain): string {
  return `${signed(gain.dps_pct)} DPS, ${signed(gain.ehp_pct)} EHP`;
}

export function formatFlag(flag: ResistFlag): string {
  return "LowersUncapped" in flag
    ? `lowers your uncapped ${flag.LowersUncapped.toLowerCase()} resistance`
    : `drops ${flag.DropsBelowCap.toLowerCase()} resistance below cap`;
}

export function formatAmount(amount: number | null, currency: string): string {
  return amount === null ? "price unknown" : `${Number(amount.toFixed(1))} ${currency}`;
}

function signed(pct: number): string {
  return `${pct >= 0 ? "+" : ""}${pct.toFixed(1)}%`;
}
