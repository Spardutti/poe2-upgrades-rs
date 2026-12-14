import { Suspense, use } from "react";
import { summarizeBuild } from "../../../shared/api/buildSummary";
import { buildSummaryText } from "../../../shared/utils/buildSummaryText";

export function ClassLine({ code }: { code: string }): React.ReactNode {
  return (
    <Suspense fallback={null}>
      <Line code={code} />
    </Suspense>
  );
}

function Line({ code }: { code: string }): React.ReactNode {
  const summary = use(summarizeBuild(code));
  return summary === null ? null : buildSummaryText(summary);
}
