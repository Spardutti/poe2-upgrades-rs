import { Suspense, use } from "react";
import { summarizeBuild } from "../../../shared/api/buildSummary";
import { buildSummaryText } from "../../../shared/utils/buildSummaryText";

export function CodeReadout({ code }: { code: string }): React.ReactNode {
  if (code.trim() === "") {
    return null;
  }
  return (
    <Suspense fallback={<p className="text-xs text-muted-foreground">Reading the code…</p>}>
      <Readout code={code} />
    </Suspense>
  );
}

function Readout({ code }: { code: string }): React.ReactNode {
  const summary = use(summarizeBuild(code));
  if (summary === null) {
    return <p className="text-xs text-loss">Can't read this code yet. Copy the whole code from Path of Building's Import/Export tab.</p>;
  }
  return <p className="text-xs text-gain">Reads as {buildSummaryText(summary)}</p>;
}
