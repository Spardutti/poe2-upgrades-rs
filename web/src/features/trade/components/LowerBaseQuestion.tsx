import type { LowerBaseOffer } from "../types/trade";

interface LowerBaseQuestionProps {
  offer: LowerBaseOffer;
  onSearch: (base: string) => void;
}

/** "Ironclad Greaves needs level 45 and you are level 33. Search Stone Greaves (level 33) instead?" with a yes button. */
export function LowerBaseQuestion({ offer, onSearch }: LowerBaseQuestionProps): React.ReactNode {
  const { base, needs, level, lower } = offer;
  return (
    <div>
      <p className="down">
        {base} needs level {needs} and you are level {level}. Search {lower.name} (level {lower.level}) instead?
      </p>
      <button type="button" onClick={() => onSearch(lower.name)}>
        Search {lower.name}
      </button>
    </div>
  );
}
