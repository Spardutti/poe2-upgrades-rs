import { LoaderCircleIcon } from "lucide-react";
import { assertNever } from "../../upgrade/utils/assertNever";
import type { Progress, TradeForm, TradeResult } from "../types/trade";
import { withBase } from "../utils/tradeForm";
import { waitSeconds } from "../utils/waitSeconds";
import { BoardView } from "./BoardView";
import { ListedView } from "./ListedView";
import { LowerBaseQuestion } from "./LowerBaseQuestion";
import { Notice } from "./Notice";
import { RateLimitWait } from "./RateLimitWait";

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
      return (
        <Notice title="No search yet">
          Set your limits above, then press Search trade. Listings show here, scored in your build, biggest gain first.
        </Notice>
      );
    case "stale":
      return <p role="status" className="text-sm text-muted-foreground">Inputs changed, run again.</p>;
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
    <Notice title="The search did not finish" tone="bad" role="alert">
      {message}
    </Notice>
  );
}

function Pending({ progress }: { progress: Progress | null }): React.ReactNode {
  return (
    <div className="grid gap-3 rounded-xl border bg-card px-5 py-4" role="status">
      <p className="flex items-center gap-2 font-medium">
        <LoaderCircleIcon className="size-4 animate-spin text-primary motion-reduce:animate-none" />
        {progress ? `Scoring listings in your build: ${progress.scored} of ${progress.total}` : "Searching the trade site…"}
      </p>
      {progress && (
        <div className="h-2 overflow-hidden rounded-full bg-muted" aria-hidden="true">
          <div className="h-full rounded-full bg-primary transition-[width]" style={{ width: `${(progress.scored * 100) / Math.max(progress.total, 1)}%` }} />
        </div>
      )}
    </div>
  );
}
