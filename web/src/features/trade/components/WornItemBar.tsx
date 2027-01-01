import { use, useState } from "react";
import { Button } from "@/shared/components/ui/button";
import { WearItem } from "../../characters/hooks/wearItemContext";
import { PasteItemDialog } from "../../gear/components/PasteItemDialog";
import { isWearable } from "../../gear/utils/putOn";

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
      {wearer.changedSlot === slot && (
        <p role="status" className="flex items-center gap-2 text-sm text-gain">
          Your build is updated.
          <Button variant="link" size="sm" onClick={wearer.undo}>
            Undo
          </Button>
        </p>
      )}
      {pasting && <PasteItemDialog slot={slot} onWear={(text) => wearer.wear(slot, text)} onClose={() => setPasting(false)} />}
    </div>
  );
}
