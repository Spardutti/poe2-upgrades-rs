import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import type { SlotView } from "../types/gear";
import { slotLabel } from "../utils/dollLayout";
import { pct } from "../utils/gapText";

export function GainChart({ slots, onPick }: { slots: SlotView[]; onPick: (view: SlotView) => void }): React.ReactNode {
  const rows = slots.flatMap((view) => (view.gap?.kind === "gain" && (view.gap.gain.dps_pct > 0 || view.gap.gain.ehp_pct > 0) ? [{ view, gain: view.gap.gain }] : []));
  if (rows.length === 0) {
    return null;
  }
  const best = Math.max(...rows.map(({ gain }) => Math.max(gain.dps_pct, gain.ehp_pct)));
  const width = (value: number): string => `${(Math.max(value, 0) * 100) / best}%`;
  return (
    <Card>
      <CardHeader>
        <CardTitle>What each slot would gain</CardTitle>
        <CardDescription>The target's item in each slot, scored in your build. Click a slot to shop it.</CardDescription>
      </CardHeader>
      <CardContent className="grid gap-1">
        <div className="mb-2 flex gap-4 text-xs text-muted-foreground">
          <span className="flex items-center gap-1.5">
            <span className="size-2.5 rounded-sm bg-primary" /> DPS
          </span>
          <span className="flex items-center gap-1.5">
            <span className="size-2.5 rounded-sm bg-gain" /> EHP
          </span>
        </div>
        {rows.map(({ view, gain }) => (
          <button key={view.pair.slot} type="button" onClick={() => onPick(view)} className="grid grid-cols-[120px_1fr] items-center gap-3 rounded-lg px-2 py-1.5 text-left hover:bg-secondary">
            <span className="text-sm">{slotLabel(view.pair.slot)}</span>
            <span className="grid gap-1">
              <Bar color="bg-primary" width={width(gain.dps_pct)} text={`${pct(gain.dps_pct)} DPS`} />
              <Bar color="bg-gain" width={width(gain.ehp_pct)} text={`${pct(gain.ehp_pct)} EHP`} />
            </span>
          </button>
        ))}
      </CardContent>
    </Card>
  );
}

function Bar({ color, width, text }: { color: string; width: string; text: string }): React.ReactNode {
  return (
    <span className="flex items-center gap-2">
      <span className="h-2 max-w-[75%] rounded-full" style={{ width }}>
        <span className={`block h-full rounded-full ${color}`} />
      </span>
      <span className="text-xs text-muted-foreground">{text}</span>
    </span>
  );
}
