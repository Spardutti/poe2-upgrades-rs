import { use, useActionState, useState } from "react";
import { loadLeagues, searchAndScore } from "../api/trade";
import { useSavedCode } from "../../../shared/hooks/useSavedCode";
import type { Currency, Progress, Slot, TradeForm, TradeResult } from "../types/trade";
import { toBudget } from "../utils/tradeForm";
import { SearchFields } from "./SearchFields";
import { TradeResultView } from "./TradeResultView";

const EMPTY: TradeResult = { kind: "empty" };

/** The search form on useActionState; suspends until the league list loads. */
export function TradeSearch(): React.ReactNode {
  const list = use(loadLeagues());
  // Controlled fields: React clears uncontrolled ones after a form action.
  const [current, setCurrent] = useSavedCode("my-build");
  const [target, setTarget] = useSavedCode("target-build");
  const [slot, setSlot] = useState<Slot>("Ring 1");
  const [chosenLeague, setLeague] = useState("");
  const [max, setMax] = useState("");
  const [currency, setCurrency] = useState<Currency>("exalted");
  const [progress, setProgress] = useState<Progress | null>(null);
  const leagues = list.kind === "ready" ? list.leagues : [];
  const league = chosenLeague || (leagues[0]?.id ?? "");
  const form: TradeForm = {
    current_code: current,
    target_code: target,
    slot,
    league,
    budget: toBudget(max, currency),
    currency,
  };
  const [result, submit, isPending] = useActionState(() => runSearch(form, setProgress), EMPTY);
  if (list.kind === "failed") {
    return <p className="down">Could not load the trade leagues: {list.message}</p>;
  }
  return (
    <>
      <form action={submit}>
        <label htmlFor="current">Your build's PoB code (saved)</label>
        <textarea id="current" rows={3} value={current} onChange={(event) => setCurrent(event.target.value)} />
        <label htmlFor="target">The target build's PoB code (saved)</label>
        <textarea id="target" rows={3} value={target} onChange={(event) => setTarget(event.target.value)} />
        <SearchFields
          leagues={leagues}
          values={{ slot, league, max, currency }}
          on={{ slot: setSlot, league: setLeague, max: setMax, currency: setCurrency }}
        />
        <button type="submit" disabled={isPending}>
          Search
        </button>
      </form>
      <hr />
      <TradeResultView result={result} isPending={isPending} progress={progress} />
    </>
  );
}

async function runSearch(form: TradeForm, onProgress: (progress: Progress | null) => void): Promise<TradeResult> {
  onProgress(null);
  try {
    return { kind: "done", report: await searchAndScore(form, onProgress) };
  } catch (error) {
    return { kind: "failed", message: error instanceof Error ? error.message : String(error) };
  }
}
