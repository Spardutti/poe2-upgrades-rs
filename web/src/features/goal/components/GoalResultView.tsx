import type { GoalProgress, GoalResult } from "../types/goal";

interface GoalResultViewProps {
  result: GoalResult;
  template: string;
  total: number;
  isPending: boolean;
  progress: GoalProgress | null;
  onRetry: () => void;
}

export function GoalResultView(_props: GoalResultViewProps): React.ReactNode {
  throw new Error("stub");
}
