import type { Listing } from "../types/trade";
import { HideoutButton } from "./HideoutButton";
import { PriceTag } from "./PriceTag";

interface PriceBlockProps {
  listing: Listing;
  price: number | null;
  currency: string;
  queryId: string;
}

export function PriceBlock({ listing, price, currency, queryId }: PriceBlockProps): React.ReactNode {
  return (
    <div className="price">
      <b>
        <PriceTag amount={price} currency={currency} />
      </b>
      {listing.price && (
        <span className="mut small">
          listed at <PriceTag amount={listing.price.amount} currency={listing.price.currency} />
        </span>
      )}
      <span className="mut small">{listing.seller}</span>
      {listing.hideout_token !== null && <HideoutButton listingId={listing.id} queryId={queryId} />}
    </div>
  );
}
