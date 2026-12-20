import { cn } from "cn";
import { ItemIcon } from "@/shared/components/ItemIcon";
import { Badge } from "@/shared/components/ui/badge";
import { HoverCard, HoverCardContent, HoverCardTrigger } from "@/shared/components/ui/hover-card";
import type { SlotItem, SlotView } from "../types/gear";
import { slotLabel } from "../utils/dollLayout";
import { gapChips, gapLine } from "../utils/gapText";
import { iconRequest } from "../utils/iconRequest";
import { DefenceTiles, ModList, RequirementLine } from "./ItemStats";

interface GearListRowProps {
  view: SlotView;
  selected: boolean;
  onPick: (view: SlotView) => void;
}

export function GearListRow({ view, selected, onPick }: GearListRowProps): React.ReactNode {
  const { slot, yours, target, placement } = view.pair;
  const locked = placement === "locked";
  const unique = target?.rarity === "UNIQUE" ? " · target is unique" : "";
  const row = (
    <button
      type="button"
      disabled={locked}
      aria-current={selected ? "true" : undefined}
      onClick={() => onPick(view)}
      className={cn(
        "flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-left transition-colors hover:bg-secondary disabled:opacity-50 disabled:hover:bg-transparent",
        selected && "bg-brand-soft shadow-[inset_3px_0_0_var(--primary)] hover:bg-brand-soft",
      )}
    >
      <span className="grid size-10 shrink-0 place-items-center rounded-lg border bg-secondary p-1.5">
        <SlotPicture item={yours ?? target} />
      </span>
      <span className="min-w-0 flex-1">
        <span className="block text-xs text-muted-foreground">
          {slotLabel(slot)}
          {unique}
        </span>
        <span className="block truncate text-sm">{yours ? <ItemName item={yours} /> : <span className="text-muted-foreground">Nothing equipped</span>}</span>
        <GapBadges view={view} />
      </span>
    </button>
  );
  if (yours === null) {
    return row;
  }
  return (
    <HoverCard>
      <HoverCardTrigger render={<div />}>{row}</HoverCardTrigger>
      <HoverCardContent side="right" align="start" className="grid w-80 gap-3">
        <div>
          <p className="font-semibold">{yours.name}</p>
          <p className="text-sm text-muted-foreground">{yours.base}</p>
        </div>
        <DefenceTiles item={yours} />
        <RequirementLine item={yours} />
        <ModList item={yours} shared={new Set()} />
      </HoverCardContent>
    </HoverCard>
  );
}

function SlotPicture({ item }: { item: SlotItem | null }): React.ReactNode {
  return item && <ItemIcon request={iconRequest(item)} itemType={item.item_type} alt="" />;
}

function ItemName({ item }: { item: SlotItem }): React.ReactNode {
  return (
    <>
      <b className="font-semibold">{item.name}</b>
      {item.base !== item.name && <span className="text-muted-foreground">, {item.base}</span>}
    </>
  );
}

function GapBadges({ view }: { view: SlotView }): React.ReactNode {
  if (view.gap === null) {
    return <span className="mt-1 block text-xs text-muted-foreground">Comparing…</span>;
  }
  const chips = gapChips(view.gap);
  if (chips.length === 0) {
    return <span className="mt-1 block text-xs text-muted-foreground">{gapLine(view.gap, false)}</span>;
  }
  return (
    <span className="mt-1 flex flex-wrap gap-1">
      {chips.map((chip) => (
        <Badge key={chip.text} variant={chip.tone}>
          {chip.text}
        </Badge>
      ))}
    </span>
  );
}
