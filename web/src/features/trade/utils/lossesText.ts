import type { StatChange } from "../../upgrade/types/outcome";
import { describeStat, formatChange } from "../../upgrade/utils/statFormat";

export function formatLosses(losses: StatChange[]): string {
  const parts = losses.map(({ stat, change }) => {
    const look = describeStat(stat);
    return `${look.label} ${formatChange(change, look)}`;
  });
  return `You'd lose ${parts.join(", ")}. Cover these elsewhere first.`;
}
