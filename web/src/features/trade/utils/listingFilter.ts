import type { ScoredListing } from "../types/trade";

export function listingMatches({ listing }: ScoredListing, query: string): boolean {
  const words = query.trim().toLowerCase();
  const text = [listing.name, listing.base, listing.seller, ...listing.implicits, ...listing.explicits].join("\n").toLowerCase();
  return text.includes(words);
}
