import type { SlotItem } from "../types/gear";
import { defenceStats, requirementText } from "../utils/itemText";
import { modLines, modStat } from "../utils/modMatch";

export function DefenceTiles({ item }: { item: SlotItem }): React.ReactNode {
  const stats = defenceStats(item);
  if (stats.length === 0) {
    return null;
  }
  return (
    <div className="grid grid-cols-2 gap-2">
      {stats.map((stat) => (
        <div key={stat.label} className="rounded-lg bg-secondary px-3 py-2">
          <div className="text-xs text-muted-foreground">{stat.label}</div>
          <div className="text-lg font-semibold">{stat.value}</div>
        </div>
      ))}
    </div>
  );
}

export function RequirementLine({ item }: { item: SlotItem }): React.ReactNode {
  const text = requirementText(item);
  return text === "" ? null : <p className="text-[13px] text-muted-foreground">{text}</p>;
}

export function ModList({ item, shared }: { item: SlotItem; shared: Set<string> }): React.ReactNode {
  const lines = modLines(item);
  if (lines.length === 0) {
    return <p className="text-sm text-muted-foreground">No mods</p>;
  }
  return (
    <ul className="grid gap-0.5 text-sm">
      {lines.map((line, at) => {
        const match = shared.has(modStat(line));
        return (
          <li key={`${at}-${line}`} className={match ? "-mx-1 rounded bg-gain-soft px-1" : undefined} title={match ? "Both items roll this" : undefined}>
            {line}
          </li>
        );
      })}
    </ul>
  );
}
