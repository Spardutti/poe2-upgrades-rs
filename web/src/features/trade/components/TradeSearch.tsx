import { startTransition, use, useActionState, useState } from "react";
import { BuildSummaryText } from "../../../shared/components/BuildSummaryText";
import { loadLeagues, searchAndScore } from "../api/trade";
import { useTradeForm } from "../hooks/useTradeForm";
import { type RanWith, resultFor } from "../../../shared/utils/ranWith";
import type { Progress, TradeForm, TradeResult } from "../types/trade";
import { searchKey } from "../utils/tradeForm";
import { SearchFields } from "./SearchFields";
import { TradeResultView } from "./TradeResultView";

const EMPTY: TradeResult = { kind: "empty" };
const STALE: TradeResult = { kind: "stale" };
const NOT_RUN: RanWith<TradeResult> = { inputs: null, result: EMPTY };

/** The search form on useActionState; suspends until the league list loads. */
export function TradeSearch(): React.ReactNode {
  const list = use(loadLeagues());
  const leagues = list.kind === "ready" ? list.leagues : [];
  const { fields, set, form } = useTradeForm(leagues);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [ran, submit, isPending] = useActionState(
    async (_previous: RanWith<TradeResult>, search: TradeForm): Promise<RanWith<TradeResult>> => ({
      inputs: searchKey(search),
      result: await runSearch(search, setProgress),
    }),
    NOT_RUN,
  );
  const result = resultFor(ran, searchKey(form), { empty: EMPTY, stale: STALE });
  const runForm = (search: TradeForm): void => startTransition(() => submit(search));
  if (list.kind === "failed") {
    return <p className="down">Could not load the trade leagues: {list.message}</p>;
  }
  return (
    <>
      {/* onSubmit, not action: React's reset after an action snaps controlled selects back to their first value */}
      <form
        onSubmit={(event) => {
          event.preventDefault();
          runForm(form);
        }}
      >
        <label htmlFor="current">
          Your build's PoB code (saved)
          <BuildSummaryText code={fields.current} />
        </label>
        <textarea id="current" rows={3} value={fields.current} onChange={(event) => set.current(event.target.value)} />
        <label htmlFor="target">
          The target build's PoB code (saved)
          <BuildSummaryText code={fields.target} />
        </label>
        <textarea id="target" rows={3} value={fields.target} onChange={(event) => set.target(event.target.value)} />
        <SearchFields leagues={leagues} values={fields} on={set} />
        <button type="submit" disabled={isPending}>
          Search
        </button>
      </form>
      <hr />
      <TradeResultView result={result} isPending={isPending} progress={progress} onSearch={runForm} />
    </>
  );
}

async function runSearch(form: TradeForm, onProgress: (progress: Progress | null) => void): Promise<TradeResult> {
  onProgress(null);
  try {
    const reply = await searchAndScore(form, onProgress);
    return reply.kind === "done" ? { kind: "done", report: reply } : { kind: "lowerBase", offer: reply, form };
  } catch (error) {
    return { kind: "failed", message: error instanceof Error ? error.message : String(error) };
  }
}
