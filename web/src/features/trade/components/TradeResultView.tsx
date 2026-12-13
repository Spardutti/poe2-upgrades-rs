import { assertNever } from "../../upgrade/utils/assertNever";
import type { Progress, TradeResult } from "../types/trade";
import { BoardView } from "./BoardView";

interface TradeResultViewProps {
  result: TradeResult;
  isPending: boolean;
  progress: Progress | null;
}

/** The search, then a "Scored 30 of 100" line while PoB works, then the board or the error. */
export function TradeResultView({ result, isPending, progress }: TradeResultViewProps): React.ReactNode {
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
    case "failed":
      return <p className="down">{result.message}</p>;
    case "done":
      return <BoardView report={result.report} />;
    default:
      return assertNever(result);
  }
}
