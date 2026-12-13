import { useResistPenalty } from "../hooks/useResistPenalty";
import { RESIST_PENALTIES } from "../types/resistPenalty";
import { parseResistPenalty } from "../utils/resistPenalty";

/** Picks the act penalty PoB uses; the first option keeps the build's own. */
export function ResistPenaltySelect(): React.ReactNode {
  const [penalty, setPenalty] = useResistPenalty();
  return (
    <label className="row penalty">
      Resistance penalty
      <select value={penalty ?? ""} onChange={(event) => setPenalty(parseResistPenalty(event.target.value))}>
        <option value="">From the build</option>
        {RESIST_PENALTIES.map(({ value, label }) => (
          <option key={value} value={value}>
            {label}
          </option>
        ))}
      </select>
    </label>
  );
}
