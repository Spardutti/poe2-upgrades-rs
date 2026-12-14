import { Suspense, use } from "react";
import { loadItemSets } from "../api/variants";
import type { ItemSetChoice } from "../types/character";

interface VariantPickerProps {
  targetCode: string;
  value: ItemSetChoice | null;
  onChange: (choice: ItemSetChoice) => void;
}

export function VariantPicker(props: VariantPickerProps): React.ReactNode {
  return (
    <fieldset className="vars" id="fVar">
      <legend>Target variant</legend>
      {props.targetCode.trim() === "" ? (
        <Unread />
      ) : (
        <Suspense fallback={<span className="mut small">Reading the variants…</span>}>
          <Choices {...props} />
        </Suspense>
      )}
    </fieldset>
  );
}

function Choices({ targetCode, value, onChange }: VariantPickerProps): React.ReactNode {
  const sets = use(loadItemSets(targetCode));
  if (sets === null || sets.length === 0) {
    return <Unread />;
  }
  return sets.map((set) => (
    <label key={set.id}>
      <input type="radio" name="variant" checked={value?.id === set.id} onChange={() => onChange(set)} />
      {set.title}
    </label>
  ));
}

function Unread(): React.ReactNode {
  return <span className="mut small">The variants show once the target code can be read.</span>;
}
