import { ItemIcon } from "@/shared/components/ItemIcon";
import { Card } from "@/shared/components/ui/card";
import type { ListedReport } from "../types/listed";
import { listingMeta } from "../utils/listingMeta";
import { HideoutButton } from "./HideoutButton";
import { ListingMods } from "./ListingMods";
import { PriceTag } from "./PriceTag";
import { PropertyLines } from "./ResultParts";
import { WearButton } from "./WearButton";

export function ListedView({ report }: { report: ListedReport }): React.ReactNode {
  return (
    <section className="grid gap-4">
      <p className="text-sm text-muted-foreground">
        PoB counts your main set only, so these {report.listings.length} of {report.total} listings are not scored. Cheapest first.
      </p>
      {report.listings.map(({ listing, price }) => (
        <Card key={listing.id} className="flex-row gap-4 px-5 py-4">
          <div className="grid size-14 shrink-0 place-items-center rounded-lg border bg-secondary p-2">
            <ItemIcon request={listing.icon === null ? null : { kind: "url", url: listing.icon }} itemType="" alt="" />
          </div>
          <div className="grid min-w-0 flex-1 content-start gap-2">
            <div>
              <h3 className="font-semibold">{listing.name}</h3>
              <p className="text-[13px] text-muted-foreground">{listingMeta(listing)}</p>
            </div>
            <PropertyLines properties={listing.properties} />
            <ListingMods listing={listing} />
          </div>
          <div className="grid shrink-0 content-start justify-items-end gap-2">
            <span className="text-xl font-bold text-warn">
              <PriceTag amount={price} currency={report.currency} />
            </span>
            <span className="text-xs text-muted-foreground">{listing.seller}</span>
            {listing.hideout_token !== null && <HideoutButton listingId={listing.id} queryId={listing.query_id} />}
            <WearButton itemText={listing.item_text} />
          </div>
        </Card>
      ))}
    </section>
  );
}
