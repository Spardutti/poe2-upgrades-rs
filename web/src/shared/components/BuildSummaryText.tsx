import { Suspense, use } from "react";
import { summarizeBuild } from "../api/buildSummary";
import { buildSummaryText } from "../utils/buildSummaryText";

export function BuildSummaryText({ code }: { code: string }): React.ReactNode {
  if (code.trim() === "") {
    return null;
  }
  return (
    <Suspense fallback={null}>
      <Summary code={code} />
    </Suspense>
  );
}

function Summary({ code }: { code: string }): React.ReactNode {
  const summary = use(summarizeBuild(code));
  return summary === null ? null : <span className="same"> — {buildSummaryText(summary)}</span>;
}
