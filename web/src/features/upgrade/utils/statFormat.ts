import type { Stat } from "../types/outcome";
import { assertNever } from "./assertNever";

export interface StatLook {
  label: string;
  decimals: number;
  unit: string;
}

/** Label, decimals and unit for each stat row. */
export function describeStat(stat: Stat): StatLook {
  switch (stat) {
    case "CombinedDps":
      return { label: "Combined DPS", decimals: 1, unit: "" };
    case "Life":
      return { label: "Life", decimals: 0, unit: "" };
    case "EnergyShield":
      return { label: "Energy shield", decimals: 0, unit: "" };
    case "FireRes":
      return { label: "Fire res", decimals: 0, unit: "%" };
    case "ColdRes":
      return { label: "Cold res", decimals: 0, unit: "%" };
    case "LightningRes":
      return { label: "Lightning res", decimals: 0, unit: "%" };
    case "ChaosRes":
      return { label: "Chaos res", decimals: 0, unit: "%" };
    case "Spirit":
      return { label: "Spirit", decimals: 0, unit: "" };
    default:
      return assertNever(stat);
  }
}

export function formatValue(value: number, look: StatLook): string {
  return `${value.toFixed(look.decimals)}${look.unit}`;
}

/** Always signed, so a change of zero reads +0. */
export function formatChange(change: number, look: StatLook): string {
  return `${change >= 0 ? "+" : ""}${formatValue(change, look)}`;
}
