import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import type { SlotPair } from "../../gear/types/gear";
import type { SlotSearch } from "../hooks/useSlotSearch";

export interface EmptySlotCheckboxProps {
  pair: SlotPair;
  search: SlotSearch;
}

export function EmptySlotCheckbox({ pair, search }: EmptySlotCheckboxProps): React.ReactNode {
  const canEmpty = pair.yours !== null && !pair.slot.startsWith("Jewel ") && !pair.slot.startsWith("Weapon ");
  if (!canEmpty) {
    return null;
  }
  return (
    <Label className="flex items-center gap-2.5 font-normal">
      <Checkbox checked={search.fields.ignoreEquipped} onCheckedChange={(on) => search.set.ignoreEquipped(on)} />
      Compare as if this slot is empty
    </Label>
  );
}
