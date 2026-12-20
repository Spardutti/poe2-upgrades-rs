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
    <fieldset className="grid gap-1.5" id="fVar">
      <legend className="mb-1.5 text-sm font-medium">Target variant</legend>
      {props.targetCode.trim() === "" ? (
        <Unread />
      ) : (
        <Suspense fallback={<span className="text-xs text-muted-foreground">Reading the variants…</span>}>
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
  return (
    <div className="grid grid-cols-2 gap-2">
      {sets.map((set) => (
        <label key={set.id} className="flex cursor-pointer items-center gap-2 rounded-lg border px-3 py-2 text-sm has-checked:border-primary has-checked:bg-brand-soft">
          <input type="radio" name="variant" className="accent-primary" checked={value?.id === set.id} onChange={() => onChange(set)} />
          {set.title}
        </label>
      ))}
    </div>
  );
}

function Unread(): React.ReactNode {
  return <span className="text-xs text-muted-foreground">The variants show once the target code can be read.</span>;
}
