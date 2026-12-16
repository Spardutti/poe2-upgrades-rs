import { assertNever } from "../../upgrade/utils/assertNever";
import type { Progress, TradeForm, TradeResult } from "../types/trade";
import { withBase } from "../utils/tradeForm";
import { waitSeconds } from "../utils/waitSeconds";
import { BoardView } from "./BoardView";
import { ListedView } from "./ListedView";
import { RateLimitWait } from "./RateLimitWait";
import { LowerBaseQuestion } from "./LowerBaseQuestion";

interface TradeResultViewProps {
  result: TradeResult;
  isPending: boolean;
  progress: Progress | null;
  onSearch: (form: TradeForm) => void;
  onPickSpirit: (added: number) => void;
}

/** The search, then a "Scored 30 of 100" line while PoB works, then the board, a lower-base question, or the error. */
export function TradeResultView({ result, isPending, progress, onSearch, onPickSpirit }: TradeResultViewProps): React.ReactNode {
  if (isPending) {
    return <Pending progress={progress} />;
  }
  switch (result.kind) {
    case "empty":
      return <NoSearchYet />;
    case "stale":
      return <p role="status" className="same">Inputs changed, run again.</p>;
    case "failed":
      return <SearchFailed message={result.message} onRetry={() => onSearch(result.form)} />;
    case "done":
      return <BoardView report={result.report} onPickSpirit={onPickSpirit} />;
    case "lowerBase":
      return <LowerBaseQuestion offer={result.offer} onSearch={(base) => onSearch(withBase(result.form, base))} />;
    case "listed":
      return <ListedView report={result.report} />;
    default:
      return assertNever(result);
  }
}

function SearchFailed({ message, onRetry }: { message: string; onRetry: () => void }): React.ReactNode {
  const seconds = waitSeconds(message);
  if (seconds !== null) {
    return <RateLimitWait seconds={seconds} onRetry={onRetry} />;
  }
  return (
    <div className="empty" role="alert">
      <b>The search did not finish</b>
      {message}
    </div>
  );
}

function Pending({ progress }: { progress: Progress | null }): React.ReactNode {
  return (
    <div className="empty" role="status">
      <span className="spin" aria-hidden="true" />
      <b>{progress ? `Scoring listings in your build: ${progress.scored} of ${progress.total}` : "Searching the trade site…"}</b>
      {progress && (
        <div className="bar">
          <i style={{ width: `${(progress.scored * 100) / Math.max(progress.total, 1)}%` }} />
        </div>
      )}
    </div>
  );
}

function NoSearchYet(): React.ReactNode {
  return (
    <div className="empty">
      <b>No search yet</b>
      Set your limits above, then press Search trade. Listings show here, scored in your build, biggest gain first.
    </div>
  );
}
