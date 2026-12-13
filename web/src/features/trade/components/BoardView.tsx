import { useState } from "react";
import type { TradeReport, UpgradeSort } from "../types/trade";
import { sortUpgrades } from "../utils/sortUpgrades";
import { ListingMods } from "./ListingMods";
import { PickCards } from "./PickCards";
import { UpgradeRow } from "./UpgradeRow";

const SORT_TEXT = {
  likeness: "most like the target first",
  price: "cheapest first (the site would not sort by likeness)",
} as const;

/** Header, the pick cards, the sort switch, the upgrade rows, the hidden count, then what PoB could not score. */
export function BoardView({ report }: { report: TradeReport }): React.ReactNode {
  const [sort, setSort] = useState<UpgradeSort>("gain");
  const { board } = report;
  const checked = board.upgrades.length + board.hidden + board.cant_score.length;
  return (
    <section>
      <p>
        Checked {checked} of {report.total} listings, {SORT_TEXT[report.sort]}. {board.upgrades.length} beat your build,{" "}
        {board.hidden} hidden as not upgrades.
      </p>
      {report.skipped_mods.length > 0 && <p className="same">Not searched: {report.skipped_mods.join(", ")}</p>}
      {report.wait_secs !== null && (
        <p className="down">The trade site asked to wait {report.wait_secs} s, so the list stops early.</p>
      )}
      {board.upgrades.length === 0 ? (
        <p>No upgrade found in these listings.</p>
      ) : (
        <>
          <PickCards board={board} />
          <div className="row">
            <label htmlFor="upgrade-sort">Sort by</label>
            <select id="upgrade-sort" value={sort} onChange={(event) => setSort(event.target.value === "gain" ? "gain" : "gain-per-price")}>
              <option value="gain">biggest gain</option>
              <option value="gain-per-price">gain per {board.currency}</option>
            </select>
          </div>
          <ol className="listings">
            {sortUpgrades(board.upgrades, sort).map((upgrade) => (
              <UpgradeRow key={upgrade.listing.id} upgrade={upgrade} currency={board.currency} />
            ))}
          </ol>
        </>
      )}
      {board.cant_score.length > 0 && (
        <details>
          <summary>PoB could not score {board.cant_score.length}</summary>
          <ul className="listings">
            {board.cant_score.map(({ listing, message }) => (
              <li key={listing.id}>
                <strong>{listing.name}</strong> {listing.base} — <span className="down">{message}</span>
                <ListingMods listing={listing} />
              </li>
            ))}
          </ul>
        </details>
      )}
    </section>
  );
}
