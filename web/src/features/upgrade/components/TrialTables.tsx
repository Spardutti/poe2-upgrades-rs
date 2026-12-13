import type { SlotChanges, StatChange } from "../types/outcome";
import { describeStat, formatChange, formatValue } from "../utils/statFormat";

/** One before / after / change table per slot, or "This item fits no slot in your build." */
export function TrialTables({ slots }: { slots: SlotChanges[] }): React.ReactNode {
  if (slots.length === 0) {
    return <p>This item fits no slot in your build.</p>;
  }
  return slots.map((slot) => (
    <section key={slot.slot}>
      <h3>
        {slot.slot} (replacing {slot.replacing ?? "nothing"})
      </h3>
      <table>
        <thead>
          <tr>
            <th />
            <th>Before</th>
            <th>After</th>
            <th>Change</th>
          </tr>
        </thead>
        <tbody>
          {slot.rows.map((row) => (
            <ChangeRow key={row.stat} row={row} />
          ))}
        </tbody>
      </table>
    </section>
  ));
}

function ChangeRow({ row }: { row: StatChange }): React.ReactNode {
  const look = describeStat(row.stat);
  const direction = row.change > 0 ? "up" : row.change < 0 ? "down" : "same";
  return (
    <tr>
      <td>{look.label}</td>
      <td>{formatValue(row.before, look)}</td>
      <td>{formatValue(row.after, look)}</td>
      <td className={direction}>{formatChange(row.change, look)}</td>
    </tr>
  );
}
