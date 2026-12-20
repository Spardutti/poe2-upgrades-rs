import { Button } from "@/shared/components/ui/button";
import type { LowerBaseOffer } from "../types/trade";
import { Notice } from "./Notice";

interface LowerBaseQuestionProps {
  offer: LowerBaseOffer;
  onSearch: (base: string) => void;
}

export function LowerBaseQuestion({ offer, onSearch }: LowerBaseQuestionProps): React.ReactNode {
  const { base, needs, level, lower } = offer;
  return (
    <Notice title="The target's base is above your level" action={<Button onClick={() => onSearch(lower.name)}>Search {lower.name}</Button>}>
      {base} needs level {needs} and you are level {level}. Search {lower.name} (level {lower.level}) instead?
    </Notice>
  );
}
