import type { SlotView } from "../types/gear";
import { bandGroups } from "../utils/dollLayout";
import { SlotTile } from "./SlotTile";

interface SlotBandProps {
  gaps: SlotView[];
  selected: string | null;
  onPick: (gap: SlotView) => void;
}

export function SlotBand({ gaps, selected, onPick }: SlotBandProps): React.ReactNode {
  return (
    <div className="band">
      {bandGroups(gaps).map((group) => (
        <div key={group.caption} className="grp">
          <span>{group.caption}</span>
          <div>
            {group.gaps.map((gap) => (
              <SlotTile key={gap.pair.slot} gap={gap} small selected={selected === gap.pair.slot} onPick={onPick} />
            ))}
          </div>
        </div>
      ))}
    </div>
  );
}
