import { startTransition, use, useActionState, useState } from "react";
import type { Character } from "../../characters/types/character";
import type { SlotPair } from "../../gear/types/gear";
import { type RanWith, resultFor } from "../../../shared/utils/ranWith";
import { loadLeagues, searchAndScore } from "../api/trade";
import { useSlotSearch } from "../hooks/useSlotSearch";
import type { Progress, TradeForm, TradeResult } from "../types/trade";
import { searchKey } from "../utils/tradeForm";
import { SlotSearchForm } from "./SlotSearchForm";
import { TradeResultView } from "./TradeResultView";

const EMPTY: TradeResult = { kind: "empty" };
const STALE: TradeResult = { kind: "stale" };
const NOT_RUN: RanWith<TradeResult> = { inputs: null, result: EMPTY };

/** The search options, then the results; suspends until the league list loads. */
export function SlotTrade({ character, pair }: { character: Character; pair: SlotPair }): React.ReactNode {
  const list = use(loadLeagues());
  const leagues = list.kind === "ready" ? list.leagues : [];
  const search = useSlotSearch(leagues, character, pair);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [ran, submit, isPending] = useActionState(
    async (_previous: RanWith<TradeResult>, form: TradeForm): Promise<RanWith<TradeResult>> => ({
      inputs: searchKey(form),
      result: await runSearch(form, setProgress),
    }),
    NOT_RUN,
  );
  const result = resultFor(ran, searchKey(search.form), { empty: EMPTY, stale: STALE });
  const runForm = (form: TradeForm): void => startTransition(() => submit(form));
  if (list.kind === "failed") {
    return <p className="text-loss">Could not load the trade leagues: {list.message}</p>;
  }
  return (
    <>
      <SlotSearchForm leagues={leagues} pair={pair} search={search} isPending={isPending} onSearch={() => runForm(search.form)} />
      <section className="grid gap-4" aria-label="Trade results">
        <TradeResultView result={result} isPending={isPending} progress={progress} onSearch={runForm} onPickSpirit={search.spirit.save} />
      </section>
    </>
  );
}

async function runSearch(form: TradeForm, onProgress: (progress: Progress | null) => void): Promise<TradeResult> {
  onProgress(null);
  try {
    const reply = await searchAndScore(form, onProgress);
    if (reply.kind === "listed") {
      return { kind: "listed", report: reply };
    }
    return reply.kind === "done" ? { kind: "done", report: reply } : { kind: "lowerBase", offer: reply, form };
  } catch (error) {
    return { kind: "failed", message: error instanceof Error ? error.message : String(error), form };
  }
}
