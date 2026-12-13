import { assertNever } from "../../upgrade/utils/assertNever";
import type { Progress, TradeForm, TradeResult } from "../types/trade";
import { withBase } from "../utils/tradeForm";
import { BoardView } from "./BoardView";
import { LowerBaseQuestion } from "./LowerBaseQuestion";

interface TradeResultViewProps {
  result: TradeResult;
  isPending: boolean;
  progress: Progress | null;
  onSearch: (form: TradeForm) => void;
}

/** The search, then a "Scored 30 of 100" line while PoB works, then the board, a lower-base question, or the error. */
export function TradeResultView({ result, isPending, progress, onSearch }: TradeResultViewProps): React.ReactNode {
  if (isPending) {
    return (
      <p role="status" className="working">
        <span className="spinner" aria-hidden="true" />
        {progress
          ? `PoB scored ${progress.scored} of ${progress.total} listings in your build…`
          : "Searching the trade site…"}
      </p>
    );
  }
  switch (result.kind) {
    case "empty":
      return null;
    case "stale":
      return <p role="status" className="same">Inputs changed, run again.</p>;
    case "failed":
      return <p className="down">{result.message}</p>;
    case "done":
      return <BoardView report={result.report} />;
    case "lowerBase":
      return <LowerBaseQuestion offer={result.offer} onSearch={(base) => onSearch(withBase(result.form, base))} />;
    default:
      return assertNever(result);
  }
}
