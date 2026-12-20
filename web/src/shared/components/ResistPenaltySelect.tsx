import { RESIST_PENALTIES, type ResistPenalty } from "../types/resistPenalty";
import { parseResistPenalty } from "../utils/resistPenalty";
import { type Option, OptionSelect } from "./OptionSelect";

interface ResistPenaltySelectProps {
  value: ResistPenalty | null;
  onChange: (penalty: ResistPenalty | null) => void;
}

const OPTIONS: readonly Option<ResistPenalty | "">[] = [{ value: "", label: "From the build" }, ...RESIST_PENALTIES];

export function ResistPenaltySelect({ value, onChange }: ResistPenaltySelectProps): React.ReactNode {
  return <OptionSelect id="penalty" options={OPTIONS} value={value ?? ""} onChange={(next) => onChange(parseResistPenalty(next))} />;
}
