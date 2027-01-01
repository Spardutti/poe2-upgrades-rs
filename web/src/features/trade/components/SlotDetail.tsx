import { ChevronLeftIcon } from "lucide-react";
import { Suspense } from "react";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import type { Character } from "../../characters/types/character";
import type { SlotView } from "../../gear/types/gear";
import { slotLabel } from "../../gear/utils/dollLayout";
import { gapChips, slotLine } from "../../gear/utils/gapText";
import { WearSlot } from "../hooks/wearSlot";
import { searchBlock } from "../utils/searchBlock";
import { Notice } from "./Notice";
import { SlotTrade } from "./SlotTrade";
import { StatDiffTable } from "./StatDiffTable";
import { VersusPanel } from "./VersusPanel";
import { WornItemBar } from "./WornItemBar";

interface SlotDetailProps {
  character: Character;
  view: SlotView;
  onBack: () => void;
}

export function SlotDetail({ character, view, onBack }: SlotDetailProps): React.ReactNode {
  const { pair } = view;
  const label = slotLabel(pair.slot);
  const blocked = searchBlock(pair);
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
        <WornItemBar slot={pair.slot} />
      </header>
      <div className="grid gap-4">
        <h2 className="text-lg font-semibold">{pair.target === null ? `Your ${label.toLowerCase()}` : `Your ${label.toLowerCase()} against the target's`}</h2>
        <VersusPanel pair={pair} />
        {pair.target !== null && <StatDiffTable pair={pair} />}
      </div>
      {blocked && <Notice title="Nothing to search here">{blocked}</Notice>}
      {!blocked && (
        <Suspense fallback={<p className="text-muted-foreground">Loading the trade leagues…</p>}>
          <WearSlot value={pair.slot}>
            <SlotTrade character={character} pair={pair} />
          </WearSlot>
        </Suspense>
      )}
    </section>
  );
}
