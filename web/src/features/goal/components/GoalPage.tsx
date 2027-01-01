import type { Character } from "../../characters/types/character";
import type { SlotView } from "../../gear/types/gear";

interface GoalPageProps {
  character: Character;
  views: SlotView[];
  onBack: () => void;
}

export function GoalPage(_props: GoalPageProps): React.ReactNode {
  throw new Error("stub");
}
