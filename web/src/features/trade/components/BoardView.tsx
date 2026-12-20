import type { ScoredListing, TradeReport } from "../types/trade";
import { spiritAdded } from "../utils/spiritAdded";
import { BoardSummary } from "./BoardSummary";
import { CantScoreList } from "./CantScoreList";
import { LosesResList } from "./LosesResList";
import { PickCards } from "./PickCards";
import { UpgradeList } from "./UpgradeList";

/** The summary, the pick cards and the upgrades, then those that lose resistance, then what PoB could not score. */
interface BoardViewProps {
  report: TradeReport;
  onPickSpirit: (added: number) => void;
}

export function BoardView({ report, onPickSpirit }: BoardViewProps): React.ReactNode {
  const { board, spirit_gap: gap } = report;
  const onUseForSpirit = gap === null ? null : (upgrade: ScoredListing) => onPickSpirit(spiritAdded(upgrade));
  return (
    <section className="grid gap-4">
      <BoardSummary report={report} />
      {board.upgrades.length === 0 ? (
        <p className="rounded-xl border bg-card px-5 py-4 text-sm">{board.loses_res.length > 0 ? "No upgrade that keeps your resistances." : "No upgrade found in these listings."}</p>
      ) : (
        <>
          <PickCards board={board} />
          <UpgradeList board={board} onUseForSpirit={onUseForSpirit} />
        </>
      )}
      <LosesResList board={board} />
      <CantScoreList unscored={board.cant_score} />
    </section>
  );
}
