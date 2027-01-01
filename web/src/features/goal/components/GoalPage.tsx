import { ChevronLeftIcon } from "lucide-react";
import { Suspense, startTransition, use, useActionState, useState } from "react";
import { Button } from "@/shared/components/ui/button";
import { type RanWith, resultFor } from "../../../shared/utils/ranWith";
import { WearItem } from "../../characters/hooks/wearItemContext";
import type { Character } from "../../characters/types/character";
import type { SlotView } from "../../gear/types/gear";
import { loadLeagues } from "../../trade/api/trade";
import { WornNote } from "../../trade/components/WornNote";
import { searchGoal } from "../api/goal";
import { useGoalForm } from "../hooks/useGoalForm";
import type { GoalForm, GoalProgress, GoalResult } from "../types/goal";
import { GoalResultView } from "./GoalResultView";
import { GoalSearchForm } from "./GoalSearchForm";

const EMPTY: GoalResult = { kind: "empty" };
const STALE: GoalResult = { kind: "stale" };
const NOT_RUN: RanWith<GoalResult> = { inputs: null, result: EMPTY };

interface GoalPageProps {
  character: Character;
  views: SlotView[];
  onBack: () => void;
}

export function GoalPage({ character, views, onBack }: GoalPageProps): React.ReactNode {
  const wearer = use(WearItem);
  return (
    <section className="mx-auto grid max-w-5xl gap-6 p-8" aria-label="Reach a goal">
      <header className="grid gap-2">
        <Button variant="ghost" size="sm" className="-ml-2 justify-self-start text-muted-foreground" onClick={onBack}>
          <ChevronLeftIcon /> All gear
        </Button>
        <h1 className="text-3xl font-bold tracking-tight">Reach a goal</h1>
        <p className="text-muted-foreground">Finds items for several slots that reach a total together.</p>
        {wearer && wearer.changedSlots.length > 0 && <WornNote onUndo={wearer.undo} />}
      </header>
      <Suspense fallback={<p className="text-muted-foreground">Loading the trade leagues…</p>}>
        <GoalTrade character={character} views={views} />
      </Suspense>
    </section>
  );
}

function GoalTrade({ character, views }: { character: Character; views: SlotView[] }): React.ReactNode {
  const list = use(loadLeagues());
  const leagues = list.kind === "ready" ? list.leagues : [];
  const search = useGoalForm(leagues, character);
  const [progress, setProgress] = useState<GoalProgress | null>(null);
  const [ran, submit, isPending] = useActionState(
    async (_previous: RanWith<GoalResult>, form: GoalForm): Promise<RanWith<GoalResult>> => ({ inputs: JSON.stringify(form), result: await runSearch(form, setProgress) }),
    NOT_RUN,
  );
  const { form } = search;
  const result = resultFor(ran, JSON.stringify(form), { empty: EMPTY, stale: STALE });
  const run = (): void => {
    if (form) {
      startTransition(() => submit(form));
    }
  };
  if (list.kind === "failed") {
    return <p className="text-loss">Could not load the trade leagues: {list.message}</p>;
  }
  return (
    <>
      <GoalSearchForm leagues={leagues} views={views} code={character.myCode} search={search} isPending={isPending} onSearch={run} />
      <section className="grid gap-4" aria-label="Sets found">
        <GoalResultView result={result} template={form?.template ?? ""} isPending={isPending} progress={progress} onRetry={run} />
      </section>
    </>
  );
}

async function runSearch(form: GoalForm, onProgress: (progress: GoalProgress | null) => void): Promise<GoalResult> {
  onProgress(null);
  try {
    return { kind: "done", reply: await searchGoal(form, onProgress) };
  } catch (error: unknown) {
    return { kind: "failed", message: error instanceof Error ? error.message : String(error) };
  }
}
