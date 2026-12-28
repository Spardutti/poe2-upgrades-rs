import { LoaderCircleIcon } from "lucide-react";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import type { GearCompare } from "../hooks/useGearCompare";
import type { SlotView } from "../types/gear";
import { farthestSlot, slotLabel } from "../utils/dollLayout";
import { gapChips } from "../utils/gapText";
import { GainChart } from "./GainChart";

interface OverviewProps {
  compare: GearCompare;
  onPick: (view: SlotView) => void;
}

export function Overview({ compare, onPick }: OverviewProps): React.ReactNode {
  const { state, retry } = compare;
  if (state.kind === "failed") {
    return (
      <Page>
        <Card className="border-loss" role="alert">
          <CardHeader>
            <CardTitle>Could not compare the two builds</CardTitle>
            <CardDescription>{state.message}</CardDescription>
          </CardHeader>
          <CardContent>
            <Button onClick={retry}>Try again</Button>
          </CardContent>
        </Card>
      </Page>
    );
  }
  if (state.kind === "comparing") {
    const known = state.slots.filter((view) => view.gap !== null).length;
    return (
      <Page>
        <Card role="status">
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <LoaderCircleIcon className="size-5 animate-spin text-primary motion-reduce:animate-none" />
              Reading your gear
            </CardTitle>
            <CardDescription>{state.slots.length > 0 ? `Compared ${known} of ${state.slots.length} slots` : "Opening your build"}</CardDescription>
          </CardHeader>
        </Card>
      </Page>
    );
  }
  if (state.slots.every((view) => view.pair.target === null)) {
    return (
      <Page>
        <Card>
          <CardHeader>
            <CardTitle className="text-2xl">Pick a slot to find upgrades</CardTitle>
            <CardDescription>The search starts from the item you wear.</CardDescription>
          </CardHeader>
        </Card>
      </Page>
    );
  }
  return (
    <Page>
      <BiggestUpgrade far={farthestSlot(state.slots)} onPick={onPick} />
      <GainChart slots={state.slots} onPick={onPick} />
    </Page>
  );
}

function Page({ children }: { children: React.ReactNode }): React.ReactNode {
  return <div className="mx-auto grid max-w-4xl gap-6 p-8">{children}</div>;
}

function BiggestUpgrade({ far, onPick }: { far: SlotView | null; onPick: (view: SlotView) => void }): React.ReactNode {
  if (far === null || far.gap === null) {
    return (
      <Card>
        <CardHeader>
          <CardTitle className="text-2xl">Your gear already matches the target</CardTitle>
          <CardDescription>No slot gains from the target's item.</CardDescription>
        </CardHeader>
      </Card>
    );
  }
  const label = slotLabel(far.pair.slot);
  return (
    <Card>
      <CardHeader>
        <CardDescription>Biggest upgrade</CardDescription>
        <CardTitle className="text-2xl">{label} is furthest behind the target</CardTitle>
      </CardHeader>
      <CardContent className="grid gap-4">
        <p className="text-sm text-muted-foreground">
          You wear <b className="text-foreground">{far.pair.yours?.name ?? "nothing"}</b>. The target wears{" "}
          <b className="text-foreground">{far.pair.target?.name ?? "nothing"}</b>, which would add:
        </p>
        <div className="flex flex-wrap gap-2">
          {gapChips(far.gap).map((chip) => (
            <Badge key={chip.text} variant={chip.tone} className="h-7 px-3 text-sm">
              {chip.text}
            </Badge>
          ))}
        </div>
        <Button size="lg" className="justify-self-start" onClick={() => onPick(far)}>
          Compare and shop {label}
        </Button>
      </CardContent>
    </Card>
  );
}
