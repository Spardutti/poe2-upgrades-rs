import type { Currency, ScoredListing } from "../types/trade";
import { formatPrice } from "../utils/formatPrice";
import { formatAmount, formatFlag, formatGain } from "../utils/upgradeText";
import { ListingMods } from "./ListingMods";

/** "+2.3% DPS, +0.0% EHP — 1 exalted", resist flags in red, then the listing's mods. */
export function UpgradeRow({ upgrade, currency }: { upgrade: ScoredListing; currency: Currency }): React.ReactNode {
  const { listing } = upgrade;
  return (
    <li>
      <span className="up">{formatGain(upgrade.gain)}</span> — <strong>{listing.name}</strong> {listing.base},{" "}
      {formatAmount(upgrade.price, currency)}{" "}
      <span className="same">
        (listed at {formatPrice(listing.price)}, from {listing.seller})
      </span>
      {upgrade.flags.map((flag) => (
        <p key={JSON.stringify(flag)} className="down">
          Warning: {formatFlag(flag)}
        </p>
      ))}
      <ListingMods listing={listing} />
    </li>
  );
}
