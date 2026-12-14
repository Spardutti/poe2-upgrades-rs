import { type BaseMode } from "../types/trade";
import { isBaseMode } from "../utils/tradeForm";

const BASE_LABELS: Record<BaseMode, string> = {
  similar: "Similar bases (same defences on armour)",
  exact: "Same base only",
  any: "Any base",
};

interface BaseSelectProps {
  value: BaseMode;
  onChange: (mode: BaseMode) => void;
}

export function BaseSelect({ value, onChange }: BaseSelectProps): React.ReactNode {
  return (
    <select id="base-mode" value={value} onChange={(event) => isBaseMode(event.target.value) && onChange(event.target.value)}>
      {Object.entries(BASE_LABELS).map(([mode, label]) => (
        <option key={mode} value={mode}>
          {label}
        </option>
      ))}
    </select>
  );
}
