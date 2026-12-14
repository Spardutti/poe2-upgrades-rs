import { useActionState, useState } from "react";
import { BuildSummaryText } from "../../../shared/components/BuildSummaryText";
import { useResistPenalty } from "../../../shared/hooks/useResistPenalty";
import { useSavedCode } from "../../../shared/hooks/useSavedCode";
import type { ResistPenalty } from "../../../shared/types/resistPenalty";
import { type RanWith, resultFor } from "../../../shared/utils/ranWith";
import { calculate } from "../api/calculate";
import type { ScreenResult } from "../types/outcome";
import { ResultView } from "./ResultView";

const EMPTY: ScreenResult = { kind: "empty" };
const STALE: ScreenResult = { kind: "stale" };
const NOT_RUN: RanWith<ScreenResult> = { inputs: null, result: EMPTY };

/** A form (code box, item box, Calculate) on useActionState, then the spinner, the result or the error. */
export function UpgradeScreen(): React.ReactNode {
  // Controlled boxes: React clears uncontrolled fields after a form action, losing the pasted code.
  const [code, setCode] = useSavedCode("my-build");
  const [item, setItem] = useState("");
  const [penalty] = useResistPenalty();
  const inputs = JSON.stringify([code, item, penalty]);
  const [ran, submit, isPending] = useActionState(
    async (): Promise<RanWith<ScreenResult>> => ({ inputs, result: await runCalculation(code, item, penalty) }),
    NOT_RUN,
  );
  const result = resultFor(ran, inputs, { empty: EMPTY, stale: STALE });
  return (
    <main>
      <form action={submit}>
        <label htmlFor="code">
          Your build's PoB code (saved)
          <BuildSummaryText code={code} />
        </label>
        <textarea id="code" rows={4} value={code} onChange={(event) => setCode(event.target.value)} />
        <label htmlFor="item">Item to try (Ctrl+C in game), or leave empty</label>
        <textarea id="item" rows={6} value={item} onChange={(event) => setItem(event.target.value)} />
        <button type="submit" disabled={isPending}>
          Calculate
        </button>
      </form>
      <hr />
      <ResultView result={result} isPending={isPending} />
    </main>
  );
}

async function runCalculation(code: string, item: string, penalty: ResistPenalty | null): Promise<ScreenResult> {
  try {
    return { kind: "done", outcome: await calculate(code, item, penalty) };
  } catch (error) {
    return { kind: "failed", message: error instanceof Error ? error.message : String(error) };
  }
}
