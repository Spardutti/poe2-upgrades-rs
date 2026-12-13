import { startTransition, use, useActionState, useState } from "react";
import { loadLeagues, searchAndScore } from "../api/trade";
import { useTradeForm } from "../hooks/useTradeForm";
import type { Progress, TradeForm, TradeResult } from "../types/trade";
import { SearchFields } from "./SearchFields";
import { TradeResultView } from "./TradeResultView";

const EMPTY: TradeResult = { kind: "empty" };

/** The search form on useActionState; suspends until the league list loads. */
export function TradeSearch(): React.ReactNode {
  const list = use(loadLeagues());
  const leagues = list.kind === "ready" ? list.leagues : [];
  const { fields, set, form } = useTradeForm(leagues);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [result, submit, isPending] = useActionState(
    (_previous: TradeResult, baseOverride: string | null) => runSearch({ ...form, base_override: baseOverride }, setProgress),
    EMPTY,
  );
  const searchBase = (base: string | null): void => startTransition(() => submit(base));
  if (list.kind === "failed") {
    return <p className="down">Could not load the trade leagues: {list.message}</p>;
  }
  return (
    <>
      {/* onSubmit, not action: React's reset after an action snaps controlled selects back to their first value */}
      <form
        onSubmit={(event) => {
          event.preventDefault();
          searchBase(null);
        }}
      >
        <label htmlFor="current">Your build's PoB code (saved)</label>
        <textarea id="current" rows={3} value={fields.current} onChange={(event) => set.current(event.target.value)} />
        <label htmlFor="target">The target build's PoB code (saved)</label>
        <textarea id="target" rows={3} value={fields.target} onChange={(event) => set.target(event.target.value)} />
        <SearchFields leagues={leagues} values={fields} on={set} />
        <button type="submit" disabled={isPending}>
          Search
        </button>
      </form>
      <hr />
      <TradeResultView result={result} isPending={isPending} progress={progress} onSearchBase={searchBase} />
    </>
  );
}

async function runSearch(form: TradeForm, onProgress: (progress: Progress | null) => void): Promise<TradeResult> {
  onProgress(null);
  try {
    const reply = await searchAndScore(form, onProgress);
    return reply.kind === "done" ? { kind: "done", report: reply } : { kind: "lowerBase", offer: reply };
  } catch (error) {
    return { kind: "failed", message: error instanceof Error ? error.message : String(error) };
  }
}
