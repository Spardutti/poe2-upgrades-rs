import { use } from "react";
import { ItemIcon } from "@/shared/components/ItemIcon";
import { Card } from "@/shared/components/ui/card";
import { WearItem } from "../../characters/hooks/wearItemContext";
import { slotLabel } from "../../gear/utils/dollLayout";
import { CharmSlotsBadge } from "../../trade/components/CharmSlotsBadge";
import { HideoutButton } from "../../trade/components/HideoutButton";
import { ListingMods } from "../../trade/components/ListingMods";
import { PriceTag } from "../../trade/components/PriceTag";
import { TotalsList } from "../../trade/components/TotalsList";
import { PutOnButton } from "../../trade/components/WearButton";
import type { Currency } from "../../trade/types/trade";
import { formatAttributeFlag, formatGain } from "../../trade/utils/upgradeText";
import type { GoalSet, SetItem } from "../types/goal";
import { withAmount } from "../utils/goalText";

interface GoalSetCardProps {
  rank: number;
  set: GoalSet;
  template: string;
  currency: Currency;
}

export function GoalSetCard({ rank, set, template, currency }: GoalSetCardProps): React.ReactNode {
  const wearer = use(WearItem);
  const worn = set.items.map(({ slot, listing }) => ({ slot, itemText: listing.item_text }));
  return (
    <Card className="gap-4 px-5 py-5">
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <p className="text-xs text-muted-foreground">Set {rank}</p>
          <h3 className="text-lg font-semibold">{withAmount(template, set.reached)}</h3>
          <p className="text-sm">{formatGain(set.gain)}</p>
          {set.charm_slots && <CharmSlotsBadge change={set.charm_slots} />}
        </div>
        <div className="text-right">
          <p className="text-xs text-muted-foreground">Whole set</p>
          <p className="text-xl font-bold text-warn">
            <PriceTag amount={set.price} currency={currency} />
          </p>
        </div>
      </header>
      {set.attribute_flags.map((flag) => (
        <p key={flag.attribute} className="rounded-lg bg-warn-soft px-3 py-1.5 text-sm text-warn">
          Warning: {formatAttributeFlag(flag)}
        </p>
      ))}
      <TotalsList totals={set.totals} />
      <ul className="grid gap-3">
        {set.items.map((item) => (
          <SetItemRow key={item.slot} item={item} currency={currency} />
        ))}
      </ul>
      {wearer && (
        <div className="border-t pt-4">
          <PutOnButton label={worn.length === 1 ? "I'm wearing this" : `I'm wearing all ${worn.length}`} onWear={() => wearer.wear(worn)} />
        </div>
      )}
    </Card>
  );
}

function SetItemRow({ item, currency }: { item: SetItem; currency: Currency }): React.ReactNode {
  const { listing } = item;
  return (
    <li className="flex gap-4 rounded-lg border px-4 py-3">
      <div className="grid size-12 shrink-0 place-items-center">
        <ItemIcon request={listing.icon === null ? null : { kind: "url", url: listing.icon }} itemType="" alt="" />
      </div>
      <div className="grid min-w-0 flex-1 gap-1">
        <p className="text-xs text-muted-foreground">{slotLabel(item.slot)}</p>
        <p className="font-semibold">{listing.name}</p>
        <p className="text-[13px] text-muted-foreground">{listing.base}</p>
        <ListingMods listing={listing} />
      </div>
      <div className="grid shrink-0 content-start justify-items-end gap-2">
        <b className="text-warn">
          <PriceTag amount={item.price} currency={currency} />
        </b>
        <span className="text-xs text-muted-foreground">{listing.seller}</span>
        {listing.hideout_token !== null && <HideoutButton listingId={listing.id} queryId={listing.query_id} />}
      </div>
    </li>
  );
}
