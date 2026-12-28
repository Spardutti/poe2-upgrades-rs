import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { DefenceTiles, ModList, RequirementLine } from "../../gear/components/ItemStats";
import type { SlotItem, SlotPair } from "../../gear/types/gear";
import { sharedStats } from "../../gear/utils/modMatch";

export function VersusPanel({ pair }: { pair: SlotPair }): React.ReactNode {
  const shared = sharedStats(pair.yours, pair.target);
  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <Side heading="You wear" item={pair.yours} shared={shared} />
      {pair.target !== null && <Side heading="Target wears" item={pair.target} shared={shared} />}
    </div>
  );
}

function Side({ heading, item, shared }: { heading: string; item: SlotItem | null; shared: Set<string> }): React.ReactNode {
  return (
    <Card size="sm">
      <CardHeader>
        <CardDescription>{heading}</CardDescription>
        <CardTitle>{item?.name ?? "Nothing"}</CardTitle>
        {item && item.base !== item.name && <CardDescription>{item.base}</CardDescription>}
      </CardHeader>
      {item && (
        <CardContent className="grid gap-3">
          <DefenceTiles item={item} />
          <RequirementLine item={item} />
          <ModList item={item} shared={shared} />
        </CardContent>
      )}
    </Card>
  );
}
