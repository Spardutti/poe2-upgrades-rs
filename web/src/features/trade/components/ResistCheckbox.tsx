import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import type { SlotSearch } from "../hooks/useSlotSearch";

interface ResistCheckboxProps {
  slot: string;
  search: SlotSearch;
}

export function ResistCheckbox({ slot, search }: ResistCheckboxProps): React.ReactNode {
  if (slot.startsWith("Jewel ") || slot.endsWith(" Swap")) {
    return null;
  }
  return (
    <Label className="flex items-center gap-2.5 font-normal">
      <Checkbox checked={search.fields.keepResists} onCheckedChange={(on) => search.set.keepResists(on)} />
      Keep my resistances capped
    </Label>
  );
}
