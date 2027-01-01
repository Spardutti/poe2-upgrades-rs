import type { Currency } from "../../trade/types/trade";
import type { GoalSet } from "../types/goal";

interface GoalSetCardProps {
  rank: number;
  set: GoalSet;
  template: string;
  currency: Currency;
}

export function GoalSetCard(_props: GoalSetCardProps): React.ReactNode {
  throw new Error("stub");
}
