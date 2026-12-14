import { ItemIcon } from "../../../shared/components/ItemIcon";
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

/** Best DPS, Best EHP, Cheapest DPS, Cheapest EHP; a card with no winner says so. Clicking one jumps to its listing. */
export function PickCards({ board }: { board: Board }): React.ReactNode {
  return (
    <div className="picks">
      {PICKS.map(({ label, title }) => {
        const index = board.labels[label];
        const upgrade = index === null ? undefined : board.upgrades[index];
        if (!upgrade) {
          return (
            <div key={label} className="pick none">
              <small className="cond">{title}</small>
              <span className="mut">{NONE[label]}</span>
            </div>
          );
        }
        const { listing } = upgrade;
        const icon = listing.icon === null ? null : { kind: "url" as const, url: listing.icon };
        return (
          <a key={label} className="pick" href={`#res-${listing.id}`}>
            <ItemIcon request={icon} itemType="" alt="" />
            <span>
              <small className="cond">{title}</small>
              <b title={listing.name}>{listing.name}</b>
              <small>
                {formatGain(upgrade.gain)} · <PriceTag amount={upgrade.price} currency={board.currency} />
              </small>
            </span>
          </a>
        );
      })}
    </div>
  );
}
