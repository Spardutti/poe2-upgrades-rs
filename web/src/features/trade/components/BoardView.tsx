import type { TradeReport } from "../types/trade";
import { BoardSummary } from "./BoardSummary";
import { CantScoreList } from "./CantScoreList";
import { PickCards } from "./PickCards";
import { UpgradeList } from "./UpgradeList";

/** The summary, the pick cards and the upgrades, then what PoB could not score. */
export function BoardView({ report }: { report: TradeReport }): React.ReactNode {
  const { board } = report;
  return (
    <section>
      <BoardSummary report={report} />
      {board.upgrades.length === 0 ? (
        <p>No upgrade found in these listings.</p>
      ) : (
        <>
          <PickCards board={board} queryId={report.query_id} />
          <UpgradeList board={board} queryId={report.query_id} />
        </>
      )}
      <CantScoreList unscored={board.cant_score} />
    </section>
  );
}
