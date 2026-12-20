export interface PropertyStat {
  label: string;
  value: string;
}

const DEFENCES: readonly string[] = ["Armour", "Evasion Rating", "Energy Shield", "Block chance", "Spirit"];

export function listingDefences(properties: string[]): PropertyStat[] {
  return properties.flatMap((line) => {
    const [label = "", value] = line.split(": ");
    return value !== undefined && DEFENCES.includes(label) ? [{ label, value }] : [];
  });
}
