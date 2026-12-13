import type { Unscored } from "../types/trade";
import { ListingMods } from "./ListingMods";

export function CantScoreList({ unscored }: { unscored: Unscored[] }): React.ReactNode {
  if (unscored.length === 0) {
    return null;
  }
  return (
    <details>
      <summary>PoB could not score {unscored.length}</summary>
      <ul className="listings">
        {unscored.map(({ listing, message }) => (
          <li key={listing.id}>
            <strong>{listing.name}</strong> {listing.base} — <span className="down">{message}</span>
            <ListingMods listing={listing} />
          </li>
        ))}
      </ul>
    </details>
  );
}
