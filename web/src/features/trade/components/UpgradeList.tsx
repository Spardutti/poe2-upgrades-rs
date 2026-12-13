import { useState } from "react";
import type { Board, UpgradeSort } from "../types/trade";
import { pickBadges } from "../utils/pickBadges";
import { sortUpgrades } from "../utils/sortUpgrades";
import { UpgradeRow } from "./UpgradeRow";

/** The sort switch, then one row per upgrade in that order. */
export function UpgradeList({ board, queryId }: { board: Board; queryId: string }): React.ReactNode {
  const [sort, setSort] = useState<UpgradeSort>("gain");
  const badges = pickBadges(board.labels, board.upgrades);
  return (
    <>
      <div className="row">
        <label htmlFor="upgrade-sort">Sort by</label>
        <select id="upgrade-sort" value={sort} onChange={(event) => setSort(event.target.value === "gain" ? "gain" : "gain-per-price")}>
          <option value="gain">biggest gain</option>
          <option value="gain-per-price">gain per {board.currency}</option>
        </select>
      </div>
      <ol className="listings">
        {sortUpgrades(board.upgrades, sort).map((upgrade) => (
          <UpgradeRow key={upgrade.listing.id} upgrade={upgrade} currency={board.currency} queryId={queryId} badges={badges.get(upgrade.listing.id) ?? []} />
        ))}
      </ol>
    </>
  );
}
