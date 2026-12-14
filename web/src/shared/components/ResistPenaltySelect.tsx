import { RESIST_PENALTIES, type ResistPenalty } from "../types/resistPenalty";
import { parseResistPenalty } from "../utils/resistPenalty";

interface ResistPenaltySelectProps {
  value: ResistPenalty | null;
  onChange: (penalty: ResistPenalty | null) => void;
}

/** Picks the act penalty PoB uses; the first option keeps the build's own. */
export function ResistPenaltySelect({ value, onChange }: ResistPenaltySelectProps): React.ReactNode {
  return (
    <select id="penalty" value={value ?? ""} onChange={(event) => onChange(parseResistPenalty(event.target.value))}>
      <option value="">From the build</option>
      {RESIST_PENALTIES.map(({ value: penalty, label }) => (
        <option key={penalty} value={penalty}>
          {label}
        </option>
      ))}
    </select>
  );
}
