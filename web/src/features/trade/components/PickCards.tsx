import { ItemIcon } from "@/shared/components/ItemIcon";
import type { Board, Labels } from "../types/trade";
import { PICKS } from "../utils/pickBadges";
import { formatGain } from "../utils/upgradeText";
import { PriceTag } from "./PriceTag";

const NONE: Record<keyof Labels, string> = {
  best_dps: "No DPS gain",
  cheapest_dps: "No DPS gain",
  best_ehp: "No EHP gain",
  cheapest_ehp: "No EHP gain",
};

const CARD = "flex min-w-0 gap-3 rounded-xl border bg-card p-3";

/** Best DPS, Best EHP, Cheapest DPS, Cheapest EHP; a card with no winner says so. Clicking one jumps to its listing. */
export function PickCards({ board }: { board: Board }): React.ReactNode {
  return (
    <div className="grid grid-cols-2 gap-3 xl:grid-cols-4">
      {PICKS.map(({ label, title }) => {
        const index = board.labels[label];
        const upgrade = index === null ? undefined : board.upgrades[index];
        if (!upgrade) {
          return (
            <div key={label} className={`${CARD} flex-col gap-0`}>
              <small className="text-xs text-muted-foreground">{title}</small>
              <span className="text-sm text-muted-foreground">{NONE[label]}</span>
            </div>
          );
        }
        const { listing } = upgrade;
        const icon = listing.icon === null ? null : { kind: "url" as const, url: listing.icon };
        return (
          <a key={label} className={`${CARD} items-center hover:border-primary`} href={`#res-${listing.id}`}>
            <span className="grid size-10 shrink-0 place-items-center">
              <ItemIcon request={icon} itemType="" alt="" />
            </span>
            <span className="min-w-0">
              <small className="block text-xs text-muted-foreground">{title}</small>
              <b className="block truncate text-sm font-semibold" title={listing.name}>
                {listing.name}
              </b>
              <small className="block text-xs text-muted-foreground">
                {formatGain(upgrade.gain)} · <PriceTag amount={upgrade.price} currency={board.currency} />
              </small>
            </span>
          </a>
        );
      })}
    </div>
  );
}
