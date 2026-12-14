import type { ListedReport } from "../types/listed";
import { ListingHead } from "./ListingHead";
import { ListingMods } from "./ListingMods";
import { PriceBlock } from "./PriceBlock";

export function ListedView({ report }: { report: ListedReport }): React.ReactNode {
  return (
    <section>
      <p className="sum">
        PoB counts your main set only, so these {report.listings.length} of {report.total} listings are not scored.
        Cheapest first.
      </p>
      <ul className="list">
        {report.listings.map(({ listing, price }) => (
          <li key={listing.id} className="res">
            <div className="res-main">
              <ListingHead listing={listing} />
            </div>
            <div className="res-mods">
              <ListingMods listing={listing} />
            </div>
            <PriceBlock listing={listing} price={price} currency={report.currency} queryId={report.query_id} />
          </li>
        ))}
      </ul>
    </section>
  );
}
