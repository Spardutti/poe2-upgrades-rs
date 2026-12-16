import type { Currency, ScoredListing } from "../types/trade";
import { formatLosses } from "../utils/lossesText";
import { spiritAdded } from "../utils/spiritAdded";
import { formatAttributeFlag, formatFlag, formatGain, formatSpeedDrop } from "../utils/upgradeText";
import { ListingHead } from "./ListingHead";
import { ListingMods } from "./ListingMods";
import { PriceBlock } from "./PriceBlock";
import { TotalsList } from "./TotalsList";

interface ResultCardProps {
  upgrade: ScoredListing;
  currency: Currency;
  badges: string[];
  /** Set when your spirit is short: saves this listing as the spirit pick. */
  onUseForSpirit?: ((upgrade: ScoredListing) => void) | null;
}

export function ResultCard({ upgrade, currency, badges, onUseForSpirit }: ResultCardProps): React.ReactNode {
  const { listing } = upgrade;
  const warnings = [
    ...upgrade.flags.map((flag) => `Warning: ${formatFlag(flag)}`),
    ...upgrade.attribute_flags.map((flag) => `Warning: ${formatAttributeFlag(flag)}`),
    ...(upgrade.slower ? [`Warning: ${formatSpeedDrop(upgrade.slower)}`] : []),
    ...(upgrade.losses.length > 0 ? [formatLosses(upgrade.losses)] : []),
  ];
  return (
    <li className="res" id={`res-${listing.id}`}>
      <div className="res-main">
        <ListingHead listing={listing} />
        {badges.map((title) => (
          <span key={title} className="badge">
            {title}
          </span>
        ))}
        <div className="gl">{formatGain(upgrade.gain)}</div>
        {warnings.map((warning) => (
          <div key={warning} className="warn">
            {warning}
          </div>
        ))}
        <TotalsList totals={upgrade.totals} />
        {onUseForSpirit && spiritAdded(upgrade) > 0 && (
          <button type="button" onClick={() => onUseForSpirit(upgrade)}>
            Use this for spirit
          </button>
        )}
      </div>
      <div className="res-mods">
        <ListingMods listing={listing} />
      </div>
      <PriceBlock listing={listing} price={upgrade.price} currency={currency} />
    </li>
  );
}
