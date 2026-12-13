import type { BuildStats, Stat } from "../types/outcome";
import { describeStat, formatValue } from "../utils/statFormat";

/** The six stats, one row each, in sidebar order. */
export function StatsTable({ stats }: { stats: BuildStats }): React.ReactNode {
  const rows: [Stat, number][] = [
    ["CombinedDps", stats.combined_dps],
    ["Life", stats.life],
    ["FireRes", stats.fire_res],
    ["ColdRes", stats.cold_res],
    ["LightningRes", stats.lightning_res],
    ["ChaosRes", stats.chaos_res],
  ];
  return (
    <table>
      <tbody>
        {rows.map(([stat, value]) => {
          const look = describeStat(stat);
          return (
            <tr key={stat}>
              <td>{look.label}</td>
              <td>{formatValue(value, look)}</td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}
