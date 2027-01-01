import type { Listing } from "./listing";
import type { Currency } from "./trade";

export interface PricedListing {
  listing: Listing;
  price: number | null;
}

export interface ListedReport {
  query_id: string;
  currency: Currency;
  total: number;
  listings: PricedListing[];
}
