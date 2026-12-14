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
    return <Comparing slots={state.slots} />;
  }
  if (state.kind === "failed") {
    return <Failed message={state.message} onRetry={retry} />;
  }
  return <Hint far={farthestSlot(state.slots)} onPick={onPick} />;
}

function Comparing({ slots }: { slots: SlotView[] }): React.ReactNode {
  const known = slots.filter((slot) => slot.gap !== null).length;
  return (
    <div className="empty" role="status">
      <div className="spin" aria-hidden="true" />
      <b>Comparing your gear with the target's</b>
      {slots.length > 0 ? `Compared ${known} of ${slots.length} slots` : "Reading both builds"}
    </div>
  );
}

function Failed({ message, onRetry }: { message: string; onRetry: () => void }): React.ReactNode {
  return (
    <div className="empty" role="alert">
      <b>Could not compare the two builds</b>
      {message}
      <button type="button" className="btn" onClick={onRetry}>
        Try again
      </button>
    </div>
  );
}

function Hint({ far, onPick }: { far: SlotView | null; onPick: (gap: SlotView) => void }): React.ReactNode {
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
