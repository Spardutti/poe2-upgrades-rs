import type { SlotItem } from "../types/gear";

const NUMBER = /[+-]?\d+(?:\.\d+)?/g;

export function modStat(line: string): string {
  return line.replace(NUMBER, "#").trim().toLowerCase();
}

export function modLines(item: SlotItem | null): string[] {
  return item ? [...item.enchants, ...item.runes, ...item.implicits, ...item.explicits] : [];
}

export function sharedStats(a: SlotItem | null, b: SlotItem | null): Set<string> {
  const theirs = new Set(modLines(b).map(modStat));
  return new Set(modLines(a).map(modStat).filter((stat) => theirs.has(stat)));
}
