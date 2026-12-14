import { Suspense } from "react";
import type { Character } from "../../characters/types/character";
import type { SlotView } from "../../gear/types/gear";
import { slotLabel } from "../../gear/utils/dollLayout";
import { slotLine } from "../../gear/utils/gapText";
import { LoginBar } from "./LoginBar";
import { SlotTrade } from "./SlotTrade";
import { VersusPanel } from "./VersusPanel";

interface SlotDrawerProps {
  character: Character;
  gap: SlotView;
  onClose: () => void;
}

const NO_SEARCH = {
  no_socket: "Your tree has no free jewel socket for this jewel, so there is nothing to search.",
  locked: "Your belt does not open this charm slot.",
} as const;

export function SlotDrawer({ character, gap, onClose }: SlotDrawerProps): React.ReactNode {
  const { pair } = gap;
  const blocked = pair.placement === "no_socket" || pair.placement === "locked" ? NO_SEARCH[pair.placement] : null;
  return (
    <aside className="drawer" aria-label={`${slotLabel(pair.slot)}: compare and trade search`}>
      <div className="dh">
        <div>
          <h2 className="cond">{slotLabel(pair.slot)}</h2>
          <div className="gain">{slotLine(gap)}</div>
        </div>
        <LoginBar />
        <button type="button" className="x" aria-label={`Close ${slotLabel(pair.slot)}`} onClick={onClose}>
          ×
        </button>
      </div>
      <div className="body">
        <VersusPanel pair={pair} />
        {blocked && <p className="note">{blocked}</p>}
        {!blocked && pair.target === null && <p className="note">The target wears nothing here, so there is nothing to search for.</p>}
        {!blocked && pair.target !== null && (
          <Suspense fallback={<p className="mut">Loading the trade leagues…</p>}>
            <SlotTrade character={character} pair={pair} />
          </Suspense>
        )}
      </div>
    </aside>
  );
}
