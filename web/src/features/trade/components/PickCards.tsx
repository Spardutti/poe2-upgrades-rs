import type { Board } from "../types/trade";
import { PICKS } from "../utils/pickBadges";
import { formatAmount, formatAttributeFlag, formatGain, formatSpeedDrop } from "../utils/upgradeText";
import { HideoutButton } from "./HideoutButton";
import { ListingMods } from "./ListingMods";

/** Up to four cards with the item's mods: Best DPS, Best EHP, Cheapest DPS, Cheapest EHP; a listing with two labels shows both. */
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
            <strong>{upgrade.listing.name}</strong> {upgrade.listing.base}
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
            <ListingMods listing={upgrade.listing} />
          </section>
        );
      })}
    </div>
  );
}
