import type { Board } from "../types/trade";
import { sortUpgrades } from "../utils/sortUpgrades";
import { UpgradeRow } from "./UpgradeRow";

/** "Loses resistance" heading, then those listings by biggest gain; nothing when the group is empty. */
export function LosesResList({ board, queryId }: { board: Board; queryId: string }): React.ReactNode {
  if (board.loses_res.length === 0) {
    return null;
  }
  return (
    <section>
      <h3>Loses resistance</h3>
      <ol className="listings">
        {sortUpgrades(board.loses_res, "gain").map((upgrade) => (
          <UpgradeRow key={upgrade.listing.id} upgrade={upgrade} currency={board.currency} queryId={queryId} badges={[]} />
        ))}
      </ol>
    </section>
  );
}
