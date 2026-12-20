import { ChevronLeftIcon } from "lucide-react";
import { Suspense } from "react";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import type { Character } from "../../characters/types/character";
import type { SlotView } from "../../gear/types/gear";
import { slotLabel } from "../../gear/utils/dollLayout";
import { gapChips, slotLine } from "../../gear/utils/gapText";
import { Notice } from "./Notice";
import { SlotTrade } from "./SlotTrade";
import { StatDiffTable } from "./StatDiffTable";
import { VersusPanel } from "./VersusPanel";

interface SlotDetailProps {
  character: Character;
  view: SlotView;
  onBack: () => void;
}

const NO_SEARCH = {
  no_socket: "Your tree has no free jewel socket for this jewel, so there is nothing to search.",
  locked: "Your belt does not open this charm slot.",
} as const;

export function SlotDetail({ character, view, onBack }: SlotDetailProps): React.ReactNode {
  const { pair } = view;
  const label = slotLabel(pair.slot);
  const blocked = pair.placement === "no_socket" || pair.placement === "locked" ? NO_SEARCH[pair.placement] : null;
  return (
    <section className="mx-auto grid max-w-5xl gap-8 p-8" aria-label={`${label}: compare and trade search`}>
      <header className="grid gap-2">
        <Button variant="ghost" size="sm" className="-ml-2 justify-self-start text-muted-foreground" onClick={onBack}>
          <ChevronLeftIcon /> All gear
        </Button>
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-3xl font-bold tracking-tight">{label}</h1>
          {view.gap !== null && gapChips(view.gap).map((chip) => (
            <Badge key={chip.text} variant={chip.tone} className="h-6 px-2.5 text-sm">
              {chip.text}
            </Badge>
          ))}
        </div>
        <p className="text-muted-foreground">{slotLine(view)}</p>
      </header>
      <div className="grid gap-4">
        <h2 className="text-lg font-semibold">Your {label.toLowerCase()} against the target's</h2>
        <VersusPanel pair={pair} />
        <StatDiffTable pair={pair} />
      </div>
      {blocked && <Notice title="Nothing to search here">{blocked}</Notice>}
      {!blocked && pair.target === null && <Notice title="Nothing to search here">The target wears nothing here, so there is nothing to search for.</Notice>}
      {!blocked && pair.target !== null && (
        <Suspense fallback={<p className="text-muted-foreground">Loading the trade leagues…</p>}>
          <SlotTrade character={character} pair={pair} />
        </Suspense>
      )}
    </section>
  );
}
