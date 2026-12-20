import { cn } from "cn";
import { Card } from "@/shared/components/ui/card";
import type { SlotPair } from "../../gear/types/gear";
import { type StatRow, statRows } from "../../gear/utils/statDiff";

export function StatDiffTable({ pair }: { pair: SlotPair }): React.ReactNode {
  const rows = statRows(pair.yours, pair.target);
  if (rows.length === 0) {
    return null;
  }
  return (
    <Card className="gap-0 overflow-hidden py-0">
      <table className="w-full text-sm">
        <thead className="bg-secondary text-left text-xs text-muted-foreground">
          <tr>
            <th className="px-4 py-2.5 font-medium">Stat</th>
            <th className="px-4 py-2.5 text-right font-medium">You wear</th>
            <th className="px-4 py-2.5 text-right font-medium">Target wears</th>
            <th className="px-4 py-2.5 text-right font-medium">Difference</th>
          </tr>
        </thead>
        <tbody className="divide-y">
          {rows.map((row) => (
            <Row key={row.label} row={row} />
          ))}
        </tbody>
      </table>
    </Card>
  );
}

function Row({ row }: { row: StatRow }): React.ReactNode {
  const change = Math.round((row.target - row.yours) * 10) / 10;
  const requirement = row.label.startsWith("Required");
  return (
    <tr>
      <td className="px-4 py-2">{row.label}</td>
      <td className="px-4 py-2 text-right">{`${row.yours}${row.unit}`}</td>
      <td className="px-4 py-2 text-right">{`${row.target}${row.unit}`}</td>
      <td className={cn("px-4 py-2 text-right font-semibold", requirement || change === 0 ? "text-muted-foreground" : change > 0 ? "text-gain" : "text-loss")}>
        {`${change > 0 ? "+" : ""}${change}${row.unit}`}
      </td>
    </tr>
  );
}
