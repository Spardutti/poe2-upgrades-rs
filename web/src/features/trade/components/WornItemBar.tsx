import { use, useState } from "react";
import { Button } from "@/shared/components/ui/button";
import { WearItem } from "../../characters/hooks/wearItemContext";
import { PasteItemDialog } from "../../gear/components/PasteItemDialog";
import { isWearable } from "../../gear/utils/putOn";
import { WornNote } from "./WornNote";

export function WornItemBar({ slot }: { slot: string }): React.ReactNode {
  const wearer = use(WearItem);
  const [pasting, setPasting] = useState(false);
  if (wearer === null || !isWearable(slot)) {
    return null;
  }
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Button variant="outline" size="sm" onClick={() => setPasting(true)}>
        I changed this item
      </Button>
      {wearer.changedSlots.includes(slot) && <WornNote onUndo={wearer.undo} />}
      {pasting && <PasteItemDialog slot={slot} onWear={(text) => wearer.wear([{ slot, itemText: text }])} onClose={() => setPasting(false)} />}
    </div>
  );
}
