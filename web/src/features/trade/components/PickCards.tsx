import type { Board, Labels } from "../types/trade";
import { formatAmount, formatAttributeFlag, formatGain, formatSpeedDrop } from "../utils/upgradeText";
import { HideoutButton } from "./HideoutButton";

const PICKS: { label: keyof Labels; title: string }[] = [
  { label: "best_dps", title: "Best DPS" },
  { label: "best_ehp", title: "Best EHP" },
  { label: "cheapest_dps", title: "Cheapest DPS" },
  { label: "cheapest_ehp", title: "Cheapest EHP" },
];

/** Up to four cards: Best DPS, Best EHP, Cheapest DPS, Cheapest EHP; a listing with two labels shows both. */
export function PickCards({ board, queryId }: { board: Board; queryId: string }): React.ReactNode {
  return (
    <div className="picks">
      {PICKS.map(({ label, title }) => {
        const index = board.labels[label];
        const upgrade = index === null ? undefined : board.upgrades[index];
        if (!upgrade) {
          return null;
        }
        return (
          <section key={label} className="pick">
            <h3>{title}</h3>
            <strong>{upgrade.listing.name}</strong>
            <p className="up">{formatGain(upgrade.gain)}</p>
            <p>{formatAmount(upgrade.price, board.currency)}</p>
            {upgrade.attribute_flags.map((flag) => (
              <p key={flag.attribute} className="down">
                Warning: {formatAttributeFlag(flag)}
              </p>
            ))}
            {upgrade.slower && <p className="down">Warning: {formatSpeedDrop(upgrade.slower)}</p>}
            {upgrade.listing.hideout_token !== null && (
              <HideoutButton key={upgrade.listing.id} listingId={upgrade.listing.id} queryId={queryId} />
            )}
          </section>
        );
      })}
    </div>
  );
}
