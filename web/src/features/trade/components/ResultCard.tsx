import { ChartColumnIcon } from "lucide-react";
import { use } from "react";
import { ItemIcon } from "@/shared/components/ItemIcon";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card } from "@/shared/components/ui/card";
import { ListingPreview } from "../hooks/listingPreview";
import type { ScoredListing } from "../types/trade";
import { listingMeta } from "../utils/listingMeta";
import { spiritAdded } from "../utils/spiritAdded";
import { CharmSlotsBadge } from "./CharmSlotsBadge";
import { HideoutButton } from "./HideoutButton";
import { ListingMods } from "./ListingMods";
import { PriceTag } from "./PriceTag";
import { PropertyLines, GainTiles, Warnings } from "./ResultParts";
import { TotalsList } from "./TotalsList";
import { WearButton } from "./WearButton";
import { YourRunesNote } from "./YourRunesNote";

export interface ResultCardProps {
  upgrade: ScoredListing;
  currency: string;
  badges: string[];
  /** Set when your spirit is short: saves this listing as the spirit pick. */
  onUseForSpirit?: ((upgrade: ScoredListing) => void) | null;
}

export function ResultCard({ upgrade, currency, badges, onUseForSpirit }: ResultCardProps): React.ReactNode {
  const { listing } = upgrade;
  const preview = use(ListingPreview);
  return (
    <Card className="scroll-mt-4 gap-4 px-5 py-5 target:ring-2 target:ring-primary" id={`res-${listing.id}`}>
      <div className="flex gap-4">
        <div className="grid size-16 shrink-0 place-items-center rounded-lg border bg-secondary p-2">
          <ItemIcon request={listing.icon === null ? null : { kind: "url", url: listing.icon }} itemType="" alt="" />
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <h3 className="text-base font-semibold">{listing.name}</h3>
            {badges.map((title) => (
              <Badge key={title} variant="brand">
                {title}
              </Badge>
            ))}
            {upgrade.charm_slots && <CharmSlotsBadge change={upgrade.charm_slots} />}
          </div>
          <p className="text-[13px] text-muted-foreground">{listingMeta(listing)}</p>
          <PropertyLines properties={listing.properties} />
        </div>
        <div className="grid shrink-0 content-start justify-items-end gap-1 text-right">
          <span className="text-xl font-bold text-warn">
            <PriceTag amount={upgrade.price} currency={currency} />
          </span>
          {listing.price && (
            <span className="text-xs text-muted-foreground">
              listed at <PriceTag amount={listing.price.amount} currency={listing.price.currency} />
            </span>
          )}
          <span className="max-w-40 truncate text-xs text-muted-foreground" title={listing.seller}>
            {listing.seller}
          </span>
        </div>
      </div>
      <GainTiles upgrade={upgrade} currency={currency} />
      {listing.your_runes && <YourRunesNote runes={listing.your_runes} />}
      <Warnings upgrade={upgrade} />
      <div className="grid gap-4 md:grid-cols-2">
        <div>
          <h4 className="mb-1 text-xs font-medium text-muted-foreground">Your totals with it</h4>
          <TotalsList totals={upgrade.totals} />
        </div>
        <div>
          <h4 className="mb-1 text-xs font-medium text-muted-foreground">Mods</h4>
          <ListingMods listing={listing} />
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-2 border-t pt-4">
        {preview && (
          <Button variant="outline" size="sm" onClick={() => preview(upgrade)}>
            <ChartColumnIcon /> Show in my stats
          </Button>
        )}
        {onUseForSpirit && spiritAdded(upgrade) > 0 && (
          <Button variant="outline" size="sm" onClick={() => onUseForSpirit(upgrade)}>
            Use this for spirit
          </Button>
        )}
        <WearButton itemText={listing.item_text} />
        <span className="ml-auto">{listing.hideout_token !== null && <HideoutButton listingId={listing.id} queryId={listing.query_id} />}</span>
      </div>
    </Card>
  );
}
