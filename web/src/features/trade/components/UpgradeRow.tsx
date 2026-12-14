import type { Currency, ScoredListing } from "../types/trade";
import { formatLosses } from "../utils/lossesText";
import { formatPrice } from "../utils/formatPrice";
import { formatAmount, formatAttributeFlag, formatFlag, formatGain, formatSpeedDrop } from "../utils/upgradeText";
import { HideoutButton } from "./HideoutButton";
import { ListingMods } from "./ListingMods";

interface UpgradeRowProps {
  upgrade: ScoredListing;
  currency: Currency;
  queryId: string;
  /** Pick card titles this listing won. */
  badges: string[];
}

/** "+2.3% DPS, +0.0% EHP — 1 exalted", resist and attribute warnings in red, then the listing's mods. */
export function UpgradeRow({ upgrade, currency, queryId, badges }: UpgradeRowProps): React.ReactNode {
  const { listing } = upgrade;
  return (
    <li>
      {badges.map((title) => (
        <span key={title} className="badge">
          {title}
        </span>
      ))}
      <span className="up">{formatGain(upgrade.gain)}</span> — <strong>{listing.name}</strong> {listing.base},{" "}
      {formatAmount(upgrade.price, currency)}{" "}
      <span className="same">
        (listed at {formatPrice(listing.price)}, from {listing.seller})
      </span>
      {upgrade.losses.length > 0 && <p className="down">{formatLosses(upgrade.losses)}</p>}
      {upgrade.flags.map((flag) => (
        <p key={JSON.stringify(flag)} className="down">
          Warning: {formatFlag(flag)}
        </p>
      ))}
      {upgrade.attribute_flags.map((flag) => (
        <p key={flag.attribute} className="down">
          Warning: {formatAttributeFlag(flag)}
        </p>
      ))}
      {upgrade.slower && <p className="down">Warning: {formatSpeedDrop(upgrade.slower)}</p>}
      {listing.hideout_token !== null && <HideoutButton listingId={listing.id} queryId={queryId} />}
      <ListingMods listing={listing} />
    </li>
  );
}
