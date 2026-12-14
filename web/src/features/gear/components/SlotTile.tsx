import { ItemIcon } from "../../../shared/components/ItemIcon";
import type { SlotView } from "../types/gear";
import { dollArea, slotLabel } from "../utils/dollLayout";
import { type GapChip, gapChips, slotLine } from "../utils/gapText";
import { iconRequest } from "../utils/iconRequest";
import { SlotTooltip } from "./SlotTooltip";

interface SlotTileProps {
  gap: SlotView;
  small: boolean;
  selected: boolean;
  onPick: (gap: SlotView) => void;
}

export function SlotTile({ gap, small, selected, onPick }: SlotTileProps): React.ReactNode {
  const { slot, yours, target, placement } = gap.pair;
  if (placement === "locked") {
    return <LockedTile />;
  }
  const shown = yours ?? target;
  const area = small ? null : dollArea(slot);
  const name = yours?.name ?? (target ? `Target: ${target.name}` : "Empty");
  const label = `${slotLabel(slot)}: ${yours?.name ?? "empty"}. ${slotLine(gap)}`;
  const classes = ["slot", small && "sm", selected && "on", yours === null && "empty"].filter(Boolean).join(" ");
  return (
    <button type="button" className={classes} style={area ? { gridArea: area } : undefined} aria-label={label} onClick={() => onPick(gap)}>
      <Chips chips={gap.gap === null ? [{ text: "…", tone: "flat" }] : gapChips(gap.gap)} />
      <span className="art">
        {shown && <ItemIcon request={iconRequest(shown)} itemType={shown.item_type} alt="" />}
      </span>
      <span className="nm" aria-hidden="true">
        {name}
      </span>
      <SlotTooltip gap={gap} />
    </button>
  );
}

function LockedTile(): React.ReactNode {
  return (
    <div className="slot sm lock" title="Your belt does not open this charm slot">
      Locked
    </div>
  );
}

function Chips({ chips }: { chips: GapChip[] }): React.ReactNode {
  return (
    <span className="chips" aria-hidden="true">
      {chips.map((chip) => (
        <span key={chip.text} className={`chip ${chip.tone}`}>
          {chip.text}
        </span>
      ))}
    </span>
  );
}
