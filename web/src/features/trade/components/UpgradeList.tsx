import { useState } from "react";
import type { Board, ResultSort, ScoredListing } from "../types/trade";
import { pickBadges } from "../utils/pickBadges";
import { sortUpgrades } from "../utils/sortUpgrades";
import { ResultCard } from "./ResultCard";

const SORTS = [
  { value: "gain", label: "Biggest gain" },
  { value: "price", label: "Price" },
  { value: "dps", label: "DPS" },
  { value: "ehp", label: "EHP" },
] as const satisfies readonly { value: ResultSort; label: string }[];

interface UpgradeListProps {
  board: Board;
  onUseForSpirit: ((upgrade: ScoredListing) => void) | null;
}

export function UpgradeList({ board, onUseForSpirit }: UpgradeListProps): React.ReactNode {
  const [sort, setSort] = useState<ResultSort>("gain");
  const badges = pickBadges(board.labels, board.upgrades);
  return (
    <>
      <div className="seg" role="group" aria-label="Sort listings">
        {SORTS.map((option) => (
          <button key={option.value} type="button" aria-pressed={sort === option.value} onClick={() => setSort(option.value)}>
            {option.label}
          </button>
        ))}
      </div>
      <ul className="list">
        {sortUpgrades(board.upgrades, sort).map((upgrade) => (
          <ResultCard key={upgrade.listing.id} upgrade={upgrade} currency={board.currency} badges={badges.get(upgrade.listing.id) ?? []} onUseForSpirit={onUseForSpirit} />
        ))}
      </ul>
    </>
  );
}
