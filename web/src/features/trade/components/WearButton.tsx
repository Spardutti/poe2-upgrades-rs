import { use, useActionState } from "react";
import { Button } from "@/shared/components/ui/button";
import { WearItem } from "../../characters/hooks/wearItemContext";
import { isWearable, type PutOn, putOn } from "../../gear/utils/putOn";
import { WearSlot } from "../hooks/wearSlot";

export function WearButton({ itemText }: { itemText: string }): React.ReactNode {
  const wearer = use(WearItem);
  const slot = use(WearSlot);
  if (wearer === null || slot === null || !isWearable(slot)) {
    return null;
  }
  return <PutOnButton onWear={() => wearer.wear(slot, itemText)} />;
}

function PutOnButton({ onWear }: { onWear: () => Promise<void> }): React.ReactNode {
  const [result, wear, isPending] = useActionState((): Promise<PutOn> => putOn(onWear), { kind: "idle" });
  return (
    <form action={wear} className="flex items-center gap-3">
      <Button type="submit" variant="outline" size="sm" disabled={isPending}>
        {isPending ? "Putting it on…" : "I'm wearing this"}
      </Button>
      {result.kind === "failed" && <span role="alert" className="text-sm text-loss">{result.message}</span>}
    </form>
  );
}
