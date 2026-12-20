import { cn } from "cn";
import { TriangleAlertIcon } from "lucide-react";
import type { Gain, ScoredListing } from "../types/trade";
import { listingDefences, otherProperties } from "../utils/listingDefences";
import { formatLosses } from "../utils/lossesText";
import { costPerEhp } from "../utils/sortUpgrades";
import { formatAttributeFlag, formatFlag, formatSpeedDrop, signed } from "../utils/upgradeText";
import { PriceTag } from "./PriceTag";

export function GainTiles({ upgrade, currency }: { upgrade: ScoredListing; currency: string }): React.ReactNode {
  const { gain } = upgrade;
  const perEhp = costPerEhp(upgrade);
  return (
    <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
      <Tile label="DPS" value={gain.dps_pct} text={signed(gain.dps_pct)} />
      <Tile label="EHP" value={gain.ehp_pct} text={signed(gain.ehp_pct)} />
      <Tile label="Resistance points" value={gain.res_points} text={resText(gain)} />
      <div className="rounded-lg bg-secondary px-3 py-2">
        <div className="text-xs text-muted-foreground">Cost per 1% EHP</div>
        <div className="text-lg font-semibold">{perEhp === null ? "—" : <PriceTag amount={perEhp} currency={currency} />}</div>
      </div>
    </div>
  );
}

function Tile({ label, value, text }: { label: string; value: number; text: string }): React.ReactNode {
  return (
    <div className="rounded-lg bg-secondary px-3 py-2">
      <div className="text-xs text-muted-foreground">{label}</div>
      <div className={cn("text-lg font-semibold", value > 0 ? "text-gain" : value < 0 ? "text-loss" : "text-muted-foreground")}>{text}</div>
    </div>
  );
}

function resText(gain: Gain): string {
  const points = Math.round(gain.res_points);
  return `${points > 0 ? "+" : ""}${points}`;
}

export function PropertyLines({ properties }: { properties: string[] }): React.ReactNode {
  const others = otherProperties(properties);
  return (
    <>
      <p className="flex flex-wrap gap-x-4 text-sm">
        {listingDefences(properties).map((stat) => (
          <span key={stat.label}>
            <span className="text-muted-foreground">{stat.label}</span> <b className="font-semibold">{stat.value}</b>
          </span>
        ))}
      </p>
      {others.length > 0 && <p className="text-[13px] text-muted-foreground">{others.join(" · ")}</p>}
    </>
  );
}

export function Warnings({ upgrade }: { upgrade: ScoredListing }): React.ReactNode {
  const lines = [
    ...upgrade.flags.map((flag) => `Warning: ${formatFlag(flag)}`),
    ...upgrade.attribute_flags.map((flag) => `Warning: ${formatAttributeFlag(flag)}`),
    ...(upgrade.slower ? [`Warning: ${formatSpeedDrop(upgrade.slower)}`] : []),
    ...(upgrade.losses.length > 0 ? [formatLosses(upgrade.losses)] : []),
  ];
  if (lines.length === 0) {
    return null;
  }
  return (
    <ul className="grid gap-1">
      {lines.map((line) => (
        <li key={line} className="warn flex items-start gap-2 rounded-lg bg-warn-soft px-3 py-1.5 text-sm text-warn">
          <TriangleAlertIcon className="mt-0.5 size-4 shrink-0" />
          {line}
        </li>
      ))}
    </ul>
  );
}
