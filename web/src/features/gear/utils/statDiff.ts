import type { SlotItem } from "../types/gear";
import { DEFENCE_LABELS } from "./itemText";
import { modLines, modStat } from "./modMatch";

export interface StatRow {
  label: string;
  yours: number;
  target: number;
  unit: "" | "%";
}

const REQUIREMENTS = [
  ["Required level", "level"],
  ["Required Strength", "str"],
  ["Required Dexterity", "dex"],
  ["Required Intelligence", "int"],
] as const;

const NUMBERS = /[+-]?\d+(?:\.\d+)?/g;

/** Defences, then every mod stat either item rolls, then requirements; rows where both are 0 are left out. */
export function statRows(yours: SlotItem | null, target: SlotItem | null): StatRow[] {
  const rows: StatRow[] = DEFENCE_LABELS.map(([key, label]) => ({ label, yours: yours?.defences[key] ?? 0, target: target?.defences[key] ?? 0, unit: "" }));
  const mine = modValues(yours);
  const theirs = modValues(target);
  for (const stat of new Set([...mine.keys(), ...theirs.keys()])) {
    rows.push({ label: rowLabel(stat), yours: mine.get(stat) ?? 0, target: theirs.get(stat) ?? 0, unit: stat.includes("#%") ? "%" : "" });
  }
  rows.push(...REQUIREMENTS.map(([label, key]) => ({ label, yours: yours?.requirements[key] ?? 0, target: target?.requirements[key] ?? 0, unit: "" as const })));
  return rows.filter((row) => row.yours !== 0 || row.target !== 0);
}

/** "+#% to fire resistance" reads "Fire resistance". */
export function modLabel(stat: string): string {
  const words = stat.replace(/^[+-]?#%?\s*/, "").replace(/^to /, "");
  return words.charAt(0).toUpperCase() + words.slice(1);
}

function rowLabel(stat: string): string {
  const label = modLabel(stat);
  const defence = DEFENCE_LABELS.some(([, name]) => name.toLowerCase() === label.toLowerCase());
  return defence ? `${label} (mod)` : label;
}

// Lines with two numbers ("Adds 5 to 10 Fire Damage") have no single value to compare, so they are skipped.
function modValues(item: SlotItem | null): Map<string, number> {
  const values = new Map<string, number>();
  for (const line of modLines(item)) {
    const numbers = line.match(NUMBERS);
    if (numbers?.length === 1) {
      const stat = modStat(line);
      values.set(stat, Math.round(((values.get(stat) ?? 0) + Number(numbers[0])) * 100) / 100);
    }
  }
  return values;
}
