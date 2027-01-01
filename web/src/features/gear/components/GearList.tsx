import { SearchIcon, TargetIcon } from "lucide-react";
import { useState } from "react";
import { Button } from "@/shared/components/ui/button";
import { InputGroup, InputGroupAddon, InputGroupInput } from "@/shared/components/ui/input-group";
import type { GearState, SlotView } from "../types/gear";
import { dollArea } from "../utils/dollLayout";
import { matchesSlot } from "../utils/slotSearch";
import { GearListRow } from "./GearListRow";

interface GearListProps {
  state: GearState;
  selected: string | null;
  onPick: (view: SlotView) => void;
  onGoal: () => void;
}

export function GearList({ state, selected, onPick, onGoal }: GearListProps): React.ReactNode {
  const [query, setQuery] = useState("");
  const slots = state.kind === "failed" ? [] : state.slots;
  const known = slots.filter((view) => view.gap !== null).length;
  const shown = slots.filter((view) => matchesSlot(view, query));
  const row = (view: SlotView): React.ReactNode => <GearListRow key={view.pair.slot} view={view} selected={selected === view.pair.slot} onPick={onPick} />;
  const extras = shown.filter((view) => dollArea(view.pair.slot) === null);
  return (
    <aside className="flex w-[340px] shrink-0 flex-col border-r bg-background" aria-label="Your gear">
      <div className="grid gap-3 p-4">
        <div className="flex items-baseline justify-between gap-2">
          <h2 className="font-semibold">Your gear</h2>
          {slots.length > 0 && (
            <span className="text-xs text-muted-foreground">
              Compared {known} of {slots.length} slots
            </span>
          )}
        </div>
        {state.kind === "comparing" && (
          <div className="h-1.5 overflow-hidden rounded-full bg-muted" aria-hidden="true">
            <div className="h-full rounded-full bg-primary transition-[width]" style={{ width: `${(known * 100) / Math.max(slots.length, 1)}%` }} />
          </div>
        )}
        <Button variant="outline" disabled={state.kind !== "done"} onClick={onGoal}>
          <TargetIcon /> Reach a goal
        </Button>
        <InputGroup>
          <InputGroupAddon>
            <SearchIcon />
          </InputGroupAddon>
          <InputGroupInput placeholder="Find a slot or item…" aria-label="Find a slot or item" value={query} onChange={(e) => setQuery(e.target.value)} />
        </InputGroup>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto px-2 pb-8">
        {shown.filter((view) => dollArea(view.pair.slot) !== null).map(row)}
        {extras.length > 0 && <p className="px-3 pt-4 pb-1 text-xs font-medium text-muted-foreground">Flasks, charms, jewels and weapon swap</p>}
        {extras.map(row)}
        {slots.length > 0 && shown.length === 0 && <p className="px-3 py-6 text-sm text-muted-foreground">No slot or item matches "{query}".</p>}
      </div>
    </aside>
  );
}
