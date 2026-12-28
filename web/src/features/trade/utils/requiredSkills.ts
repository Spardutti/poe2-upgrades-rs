import type { SlotPair } from "../../gear/types/gear";

const GRANTS = /^Grants Skill: (?:Level \d+ )?(.+)$/;

export function requiredSkills({ slot, yours, target }: SlotPair): string[] {
  const start = slot.endsWith(" Swap") ? (target ?? yours) : (yours ?? target);
  if (start === null || start.rarity === "UNIQUE") {
    return [];
  }
  const lines = start.item_type === "Amulet" ? [...start.implicits, ...start.explicits] : start.explicits;
  return lines.flatMap((line) => GRANTS.exec(line)?.[1] ?? []);
}
