import { cn } from "cn";
import { Button } from "@/shared/components/ui/button";
import { Tabs, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import type { ScoredListing } from "../../trade/types/trade";
import type { CharacterStats, GearState } from "../types/gear";
import { capShare, RES_CAP, withChanges } from "../utils/characterStats";

interface StatsPanelProps {
  state: GearState;
  preview: ScoredListing | null;
  onClearPreview: () => void;
}

const TOTALS = [
  ["Life", "life", true],
  ["Energy Shield", "energy_shield", true],
  ["Mana", "mana", false],
  ["Evasion", "evasion", false],
  ["Armour", "armour", false],
] as const;

const RESISTS = [
  ["Fire", "fire_res", "bg-fire"],
  ["Cold", "cold_res", "bg-cold"],
  ["Lightning", "lightning_res", "bg-lightning"],
  ["Chaos", "chaos_res", "bg-chaos"],
] as const;

export function StatsPanel({ state, preview, onClearPreview }: StatsPanelProps): React.ReactNode {
  const now = state.kind === "failed" ? null : state.stats;
  return (
    <aside className="w-[300px] shrink-0 overflow-y-auto border-l bg-background p-4 pb-8" aria-label="Character stats">
      <h2 className="font-semibold">Character stats</h2>
      <p className="text-[13px] text-muted-foreground">{preview ? `With ${preview.listing.name} equipped.` : "Your totals right now."}</p>
      <Tabs value={preview ? "with" : "now"} className="mt-3">
        <TabsList className="w-full">
          <TabsTrigger value="now" onClick={onClearPreview}>
            Now
          </TabsTrigger>
          <TabsTrigger value="with" disabled={preview === null}>
            With listing
          </TabsTrigger>
        </TabsList>
      </Tabs>
      {now === null ? <p className="mt-6 text-sm text-muted-foreground">Your totals show once the build is read.</p> : <Totals now={now} preview={preview} />}
      {preview === null && now !== null && <p className="mt-4 text-xs text-muted-foreground">Press "Show in my stats" on a trade listing to see its effect here.</p>}
      {preview && (
        <Button variant="outline" size="sm" className="mt-4 w-full" onClick={onClearPreview}>
          Back to my totals
        </Button>
      )}
    </aside>
  );
}

function Totals({ now, preview }: { now: CharacterStats; preview: ScoredListing | null }): React.ReactNode {
  const shown = preview ? withChanges(now, preview.totals) : now;
  return (
    <>
      <dl className="mt-4 divide-y">
        {TOTALS.filter(([, , scored]) => preview === null || scored).map(([label, key]) => (
          <Total key={key} label={label} value={shown[key]} before={now[key]} />
        ))}
        <div className="flex justify-between py-2 text-sm">
          <dt className="text-muted-foreground">Spirit</dt>
          <dd className={cn("font-semibold", shown.spirit_unreserved < 0 && "text-loss")}>
            {Math.round(shown.spirit)} <span className="font-normal text-muted-foreground">({Math.round(shown.spirit_unreserved)} free)</span>
          </dd>
        </div>
        {preview === null && <Total label="Movement speed" value={shown.movement_speed} before={now.movement_speed} unit="%" decimals={1} />}
      </dl>
      {preview && <p className="mt-2 text-xs text-muted-foreground">Mana, evasion, armour and movement speed are not scored for listings.</p>}
      <h3 className="mt-6 font-semibold">Resistances</h3>
      <p className="text-xs text-muted-foreground">Cap is {RES_CAP}%.</p>
      <div className="mt-3 grid gap-3">
        {RESISTS.map(([label, key, color]) => (
          <Resist key={key} label={label} value={shown[key]} before={now[key]} color={color} />
        ))}
      </div>
    </>
  );
}

interface TotalProps {
  label: string;
  value: number;
  before: number;
  unit?: string;
  decimals?: number;
}

function Total({ label, value, before, unit = "", decimals = 0 }: TotalProps): React.ReactNode {
  return (
    <div className="flex justify-between py-2 text-sm">
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="font-semibold">
        {Number(value.toFixed(decimals)).toLocaleString()}
        {unit}
        <Change value={value} before={before} />
      </dd>
    </div>
  );
}

function Resist({ label, value, before, color }: { label: string; value: number; before: number; color: string }): React.ReactNode {
  const capped = value >= RES_CAP;
  return (
    <div>
      <div className="flex justify-between text-sm">
        <span>{label}</span>
        <span className={cn("font-semibold", capped ? "text-gain" : value < 0 ? "text-loss" : "text-warn")}>
          {Math.round(value)}%{capped && " · capped"}
          <Change value={value} before={before} />
        </span>
      </div>
      <div className="mt-1 h-1.5 overflow-hidden rounded-full bg-muted">
        <div className={cn("h-full rounded-full", color)} style={{ width: `${capShare(value) * 100}%` }} />
      </div>
    </div>
  );
}

function Change({ value, before }: { value: number; before: number }): React.ReactNode {
  const change = Math.round(value - before);
  if (change === 0) {
    return null;
  }
  return <span className={cn("ml-1.5 text-xs", change > 0 ? "text-gain" : "text-loss")}>{change > 0 ? `+${change}` : change}</span>;
}
