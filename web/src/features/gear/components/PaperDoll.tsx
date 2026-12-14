import type { SlotView } from "../types/gear";
import { dollArea } from "../utils/dollLayout";
import { SlotBand } from "./SlotBand";
import { SlotTile } from "./SlotTile";

interface PaperDollProps {
  gaps: SlotView[];
  selected: string | null;
  onPick: (gap: SlotView) => void;
}

export function PaperDoll({ gaps, selected, onPick }: PaperDollProps): React.ReactNode {
  const main = gaps.filter((gap) => dollArea(gap.pair.slot) !== null);
  return (
    <>
      <div className="doll">
        {main.map((gap) => (
          <SlotTile key={gap.pair.slot} gap={gap} small={false} selected={selected === gap.pair.slot} onPick={onPick} />
        ))}
      </div>
      <SlotBand gaps={gaps} selected={selected} onPick={onPick} />
    </>
  );
}
