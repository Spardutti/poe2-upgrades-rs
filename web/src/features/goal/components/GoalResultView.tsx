import { LoaderCircleIcon } from "lucide-react";
import { Notice } from "../../trade/components/Notice";
import { RateLimitWait } from "../../trade/components/RateLimitWait";
import { waitSeconds } from "../../trade/utils/waitSeconds";
import type { GoalProgress, GoalReply, GoalResult } from "../types/goal";
import { progressText, withAmount } from "../utils/goalText";
import { GoalSetCard } from "./GoalSetCard";

interface GoalResultViewProps {
  result: GoalResult;
  template: string;
  isPending: boolean;
  progress: GoalProgress | null;
  onRetry: () => void;
}

export function GoalResultView({ result, template, isPending, progress, onRetry }: GoalResultViewProps): React.ReactNode {
  if (isPending) {
    return (
      <p role="status" className="flex items-center gap-2 rounded-xl border bg-card px-5 py-4 font-medium">
        <LoaderCircleIcon className="size-4 animate-spin text-primary motion-reduce:animate-none" />
        {progressText(progress)}
      </p>
    );
  }
  if (result.kind === "empty") {
    return <Notice title="No search yet">Tick the slots, pick a mod and a total, then press Find sets. The best 3 sets show here, least loss first.</Notice>;
  }
  if (result.kind === "stale") {
    return <p role="status" className="text-sm text-muted-foreground">Inputs changed, run again.</p>;
  }
  if (result.kind === "failed") {
    return <Failed message={result.message} onRetry={onRetry} />;
  }
  return <Reply reply={result.reply} template={template} />;
}

function Failed({ message, onRetry }: { message: string; onRetry: () => void }): React.ReactNode {
  const seconds = waitSeconds(message);
  return seconds === null ? (
    <Notice title="The search did not finish" tone="bad" role="alert">{message}</Notice>
  ) : (
    <RateLimitWait seconds={seconds} onRetry={onRetry} />
  );
}

function Reply({ reply, template }: { reply: GoalReply; template: string }): React.ReactNode {
  if (reply.kind === "out_of_reach") {
    return <Notice title="Out of reach">With these slots you reach {withAmount(template, reply.most)} at most. Tick more slots or lower the total.</Notice>;
  }
  if (reply.sets.length === 0) {
    return (
      <Notice title="No set works">
        The listings found reach your total, but none of their sets keeps your resistances at 75%, your spirit and your max spend. Tick more slots, lower the total or raise the max spend.
      </Notice>
    );
  }
  return (
    <>
      {reply.wait_secs !== null && (
        <p role="status" className="text-sm text-warn">The trade site cut this search short, so better sets may exist. You can search again in {reply.wait_secs} s.</p>
      )}
      {reply.sets.map((set, at) => (
        <GoalSetCard key={set.items.map((item) => item.listing.id).join()} rank={at + 1} set={set} template={template} currency={reply.currency} />
      ))}
    </>
  );
}
