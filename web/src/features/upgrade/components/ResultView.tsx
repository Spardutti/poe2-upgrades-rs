import type { ScreenResult } from "../types/outcome";
import { assertNever } from "../utils/assertNever";
import { StatsTable } from "./StatsTable";
import { TrialTables } from "./TrialTables";

/** The spinner while PoB works, then the stats, the slot tables or the error. */
export function ResultView({ result, isPending }: { result: ScreenResult; isPending: boolean }): React.ReactNode {
  if (isPending) {
    return (
      <p role="status" className="working">
        <span className="spinner" aria-hidden="true" />
        PoB is working… the first build takes a few seconds.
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
      return result.outcome.kind === "stats" ? (
        <StatsTable stats={result.outcome.stats} />
      ) : (
        <TrialTables slots={result.outcome.slots} />
      );
    default:
      return assertNever(result);
  }
}
