import type { Listing } from "../types/trade";

/** The listing's lines; implicits, runes and enchants in grey above its explicits. */
export function ListingMods({ listing }: { listing: Listing }): React.ReactNode {
  const quiet = [...listing.enchants, ...listing.runes, ...listing.implicits];
  return (
    <ul>
      {quiet.map((line, at) => (
        <li key={`quiet-${at}-${line}`} className="same">
          {line}
        </li>
      ))}
      {listing.explicits.map((line, at) => (
        <li key={`explicit-${at}-${line}`}>{line}</li>
      ))}
    </ul>
  );
}
