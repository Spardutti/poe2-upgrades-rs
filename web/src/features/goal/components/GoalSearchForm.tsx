import type { SlotView } from "../../gear/types/gear";
import type { League } from "../../trade/types/trade";
import type { GoalSearch } from "../hooks/useGoalForm";

interface GoalSearchFormProps {
  leagues: League[];
  views: SlotView[];
  code: string;
  search: GoalSearch;
  isPending: boolean;
  onSearch: () => void;
}

export function GoalSearchForm(_props: GoalSearchFormProps): React.ReactNode {
  throw new Error("stub");
}
