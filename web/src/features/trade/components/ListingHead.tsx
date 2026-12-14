import { ItemIcon } from "../../../shared/components/ItemIcon";
import type { Listing } from "../types/trade";

export function ListingHead({ listing }: { listing: Listing }): React.ReactNode {
  const meta = [
    listing.base,
    listing.item_level !== null && `item level ${listing.item_level}`,
    listing.required_level !== null && `requires level ${listing.required_level}`,
  ].filter(Boolean);
  const request = listing.icon === null ? null : { kind: "url" as const, url: listing.icon };
  return (
    <>
      <div className="ic">
        <ItemIcon request={request} itemType="" alt="" />
      </div>
      <h3 className="t">{listing.name}</h3>
      <div className="meta">{meta.join(" · ")}</div>
    </>
  );
}
