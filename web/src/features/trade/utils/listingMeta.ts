import type { Listing } from "../types/trade";

export function listingMeta(listing: Listing): string {
  const parts = [
    listing.base,
    listing.item_level !== null && `item level ${listing.item_level}`,
    listing.required_level !== null && `requires level ${listing.required_level}`,
  ];
  return parts.filter(Boolean).join(" · ");
}
