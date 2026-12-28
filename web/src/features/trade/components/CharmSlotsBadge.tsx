import { Badge } from "@/shared/components/ui/badge";
import type { CharmSlotChange } from "../types/charmSlots";

export function CharmSlotsBadge({ change }: { change: CharmSlotChange }): React.ReactNode {
  const { listing, yours } = change;
  return (
    <Badge variant={listing < yours ? "warn" : "gain"}>
      {`${listing < yours ? "Fewer" : "More"} charm slots: ${listing}, yours has ${yours}`}
    </Badge>
  );
}
