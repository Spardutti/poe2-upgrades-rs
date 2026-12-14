import type { GearCompare } from "../hooks/useGearCompare";
import type { SlotView } from "../types/gear";
import { farthestSlot, slotLabel } from "../utils/dollLayout";
import { slotLine } from "../utils/gapText";

interface FarthestHintProps {
  compare: GearCompare;
  onPick: (gap: SlotView) => void;
}

export function FarthestHint({ compare, onPick }: FarthestHintProps): React.ReactNode {
  const { state, retry } = compare;
  if (state.kind === "comparing") {
    const known = state.slots.filter((slot) => slot.gap !== null).length;
    return (
      <div className="empty" role="status">
        <div className="spin" aria-hidden="true" />
        <b>Comparing your gear with the target's</b>
        {state.slots.length > 0 ? `Compared ${known} of ${state.slots.length} slots` : "Reading both builds"}
      </div>
    );
  }
  if (state.kind === "failed") {
    return (
      <div className="empty" role="alert">
        <b>Could not compare the two builds</b>
        {state.message}
        <button type="button" className="btn" onClick={retry}>
          Try again
        </button>
      </div>
    );
  }
  const far = farthestSlot(state.slots);
  return (
    <div className="hint">
      <h2 className="cond">Pick a slot to compare and shop</h2>
      <p>Each slot's tag is what the target's item would add to your build.</p>
      {far ? (
        <>
          <p>
            {slotLabel(far.pair.slot)} is furthest off: {slotLine(far)}.
          </p>
          <button type="button" className="go" onClick={() => onPick(far)}>
            Compare and shop {slotLabel(far.pair.slot)}
          </button>
        </>
      ) : (
        <p className="mut">No slot gains from the target's item. Your gear already matches it.</p>
      )}
    </div>
  );
}
