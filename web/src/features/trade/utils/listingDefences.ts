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

export function otherProperties(properties: string[]): string[] {
  const defences = new Set(listingDefences(properties).map((stat) => `${stat.label}: ${stat.value}`));
  return properties.filter((line) => line.includes(": ") && !defences.has(line));
}
