import type { Unscored } from "../types/trade";
import { Fold } from "./Fold";
import { ListingMods } from "./ListingMods";

export function CantScoreList({ unscored }: { unscored: Unscored[] }): React.ReactNode {
  if (unscored.length === 0) {
    return null;
  }
  return (
    <Fold title={`PoB could not score ${unscored.length}`}>
      <ul className="grid gap-3">
        {unscored.map(({ listing, message }) => (
          <li key={listing.id} className="grid gap-1 text-sm">
            <p>
              <b className="font-semibold">{listing.name}</b> <span className="text-muted-foreground">{listing.base}</span>
            </p>
            <p className="text-loss">{message}</p>
            <ListingMods listing={listing} />
          </li>
        ))}
      </ul>
    </Fold>
  );
}
