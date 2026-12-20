import type { SlotItem } from "../types/gear";

const ATTRIBUTES = [
  ["str", "Str"],
  ["dex", "Dex"],
  ["int", "Int"],
] as const;

export const DEFENCE_LABELS = [
  ["armour", "Armour"],
  ["evasion", "Evasion Rating"],
  ["energy_shield", "Energy Shield"],
] as const;

export function requirementText(item: SlotItem): string {
  const { level } = item.requirements;
  const attributes = ATTRIBUTES.filter(([key]) => item.requirements[key] > 0).map(([key, short]) => `${item.requirements[key]} ${short}`);
  const needs = [level > 0 ? `requires level ${level}` : "", attributes.join(", ")].filter(Boolean).join(", ");
  return [item.item_level === null ? "" : `Item level ${item.item_level}`, needs].filter(Boolean).join(" · ");
}

export function defenceStats(item: SlotItem): { label: string; value: number }[] {
  return DEFENCE_LABELS.map(([key, label]) => ({ label, value: item.defences[key] })).filter((stat) => stat.value > 0);
}
