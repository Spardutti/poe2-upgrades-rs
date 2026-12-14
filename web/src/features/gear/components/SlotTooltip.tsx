import type { SlotView } from "../types/gear";
import { slotLabel } from "../utils/dollLayout";
import { slotLine } from "../utils/gapText";

export function SlotTooltip({ gap }: { gap: SlotView }): React.ReactNode {
  const { yours, target } = gap.pair;
  const mods = yours ? [...yours.implicits, ...yours.explicits] : [];
  return (
    <span className="tip" role="tooltip">
      <b>{yours?.name ?? `${slotLabel(gap.pair.slot)} is empty`}</b> <span className="mut">{yours?.base}</span>
      {mods.map((line, at) => (
        <span key={`${at}-${line}`} className="tip-mod">
          {line}
        </span>
      ))}
      <span className="tip-gap">{slotLine(gap)}</span>
      {target && <span className="mut">Target wears {target.name}</span>}
    </span>
  );
}
