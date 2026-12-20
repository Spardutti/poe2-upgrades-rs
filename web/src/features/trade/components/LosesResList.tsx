import type { Board } from "../types/trade";
import { sortUpgrades } from "../utils/sortUpgrades";
import { Fold } from "./Fold";
import { ResultCard } from "./ResultCard";

export function LosesResList({ board }: { board: Board }): React.ReactNode {
  if (board.loses_res.length === 0) {
    return null;
  }
  return (
    <Fold title={`Lose resistance (${board.loses_res.length})`}>
      {sortUpgrades(board.loses_res, "gain").map((upgrade) => (
        <ResultCard key={upgrade.listing.id} upgrade={upgrade} currency={board.currency} badges={[]} />
      ))}
    </Fold>
  );
}
