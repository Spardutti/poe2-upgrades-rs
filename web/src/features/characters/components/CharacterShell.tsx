import { useState } from "react";
import { TooltipProvider } from "@/shared/components/ui/tooltip";
import { GearList } from "../../gear/components/GearList";
import { Overview } from "../../gear/components/Overview";
import { StatsPanel } from "../../gear/components/StatsPanel";
import { useGearCompare } from "../../gear/hooks/useGearCompare";
import type { SlotView } from "../../gear/types/gear";
import { GoalPage } from "../../goal/components/GoalPage";
import { SlotDetail } from "../../trade/components/SlotDetail";
import { ListingPreview } from "../../trade/hooks/listingPreview";
import type { ScoredListing } from "../../trade/types/trade";
import { type Characters, useCharacters } from "../hooks/useCharacters";
import { useWearItem } from "../hooks/useWearItem";
import { WearItem } from "../hooks/wearItemContext";
import type { Character } from "../types/character";
import { CharacterDialogs, type DialogKind } from "./CharacterDialogs";
import { Onboarding } from "./Onboarding";
import { TopBar } from "./TopBar";

export function CharacterShell(): React.ReactNode {
  const characters = useCharacters();
  const { current } = characters;
  if (current === null) {
    return <Onboarding onAdd={characters.add} />;
  }
  return (
    <TooltipProvider>
      <CharacterView key={current.id} characters={characters} character={current} />
    </TooltipProvider>
  );
}

function CharacterView({ characters, character }: { characters: Characters; character: Character }): React.ReactNode {
  const [selected, setSelected] = useState<string | null>(null);
  const [preview, setPreview] = useState<{ listing: ScoredListing; myCode: string } | null>(null);
  const [goalOpen, setGoalOpen] = useState(false);
  const [dialog, setDialog] = useState<DialogKind | null>(null);
  const compare = useGearCompare(character);
  const wearer = useWearItem(character);
  const shownPreview = preview?.myCode === character.myCode ? preview.listing : null;
  const slots = compare.state.kind === "failed" ? [] : compare.state.slots;
  const open = slots.find((view) => view.pair.slot === selected);
  const pick = (view: SlotView | null): void => {
    setSelected(view?.pair.slot ?? null);
    setPreview(null);
    setGoalOpen(false);
  };
  const openGoal = (): void => {
    setPreview(null);
    setGoalOpen(true);
  };
  return (
    <div className="flex h-screen flex-col overflow-hidden bg-sunken">
      <TopBar characters={characters} character={character} onAdd={() => setDialog("add")} onSettings={() => setDialog("settings")} />
      <div className="flex min-h-0 flex-1">
        <GearList state={compare.state} selected={goalOpen ? null : selected} onPick={pick} onGoal={openGoal} />
        <main className="min-w-0 flex-1 overflow-y-auto bg-background pb-16">
          <ListingPreview value={(listing) => setPreview({ listing, myCode: character.myCode })}>
            <WearItem value={wearer}>
              {goalOpen ? (
                <GoalPage character={character} views={slots} onBack={() => pick(null)} />
              ) : open ? (
                <SlotDetail key={open.pair.slot} character={character} view={open} onBack={() => pick(null)} />
              ) : (
                <Overview compare={compare} onPick={pick} />
              )}
            </WearItem>
          </ListingPreview>
        </main>
        <StatsPanel state={compare.state} preview={shownPreview} onClearPreview={() => setPreview(null)} />
      </div>
      {dialog && <CharacterDialogs kind={dialog} characters={characters} character={character} onClose={() => setDialog(null)} />}
    </div>
  );
}
