import type { Listing } from "../types/listing";

export function ListingMods({ listing }: { listing: Listing }): React.ReactNode {
  const quiet = [...listing.enchants, ...listing.runes, ...listing.implicits];
  return (
    <ul className="grid gap-0.5 text-sm">
      {quiet.map((line, at) => (
        <li key={`quiet-${at}-${line}`} className="text-muted-foreground">
          {line}
        </li>
      ))}
      {listing.explicits.map((line, at) => (
        <li key={`explicit-${at}-${line}`}>{line}</li>
      ))}
    </ul>
  );
}
