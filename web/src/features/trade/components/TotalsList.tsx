import type { StatChange } from "../../upgrade/types/outcome";
import { describeStat, formatChange, formatValue } from "../../upgrade/utils/statFormat";

/** "Lightning res 61% → 75% (+14%)" per stat the listing moves, green up and red down. */
export function TotalsList({ totals }: { totals: StatChange[] }): React.ReactNode {
  const moved = totals.filter(shows);
  if (moved.length === 0) {
    return null;
  }
  return (
    <ul className="grid gap-0.5 text-sm" aria-label="Your totals with this item">
      {moved.map((row) => {
        const look = describeStat(row.stat);
        return (
          <li key={row.stat} className={row.change > 0 ? "text-gain" : "text-loss"}>
            <span className="text-muted-foreground">{look.label}</span> {formatValue(row.before, look)} → <b className="font-semibold">{formatValue(row.after, look)}</b> (
            {formatChange(row.change, look)})
          </li>
        );
      })}
    </ul>
  );
}

function shows(row: StatChange): boolean {
  return Number(Math.abs(row.change).toFixed(describeStat(row.stat).decimals)) > 0;
}
