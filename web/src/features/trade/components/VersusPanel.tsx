import { ItemIcon } from "../../../shared/components/ItemIcon";
import type { SlotItem, SlotPair } from "../../gear/types/gear";
import { iconRequest } from "../../gear/utils/iconRequest";
import { modLines, modStat, sharedStats } from "../../gear/utils/modMatch";

export function VersusPanel({ pair }: { pair: SlotPair }): React.ReactNode {
  const shared = sharedStats(pair.yours, pair.target);
  return (
    <div className="vs">
      <Side heading="You wear" item={pair.yours} shared={shared} />
      <Side heading="Target wears" item={pair.target} shared={shared} />
    </div>
  );
}

function Side({ heading, item, shared }: { heading: string; item: SlotItem | null; shared: Set<string> }): React.ReactNode {
  const mods = modLines(item);
  return (
    <div className="side">
      <div className="side-pic">{item && <ItemIcon request={iconRequest(item)} itemType={item.item_type} alt="" />}</div>
      <div>
        <h3>{heading}</h3>
        <div className="it">{item?.name ?? "Nothing"}</div>
        <div className="mut small">{item?.base}</div>
        <ul>
          {item && mods.length === 0 && <li className="mut">No mods</li>}
          {mods.map((line, at) => {
            const match = shared.has(modStat(line));
            return (
              <li key={`${at}-${line}`} className={match ? "match" : undefined} title={match ? "Both items roll this" : undefined}>
                {line}
              </li>
            );
          })}
        </ul>
      </div>
    </div>
  );
}
