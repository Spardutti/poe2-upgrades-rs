import { Suspense, use } from "react";
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList } from "@/shared/components/ui/combobox";
import { Field } from "../../trade/components/SearchFields";
import { loadGoalMods } from "../api/goal";

interface GoalModFieldProps {
  code: string;
  slots: string[];
  chosen: string | null;
  onChange: (template: string | null) => void;
}

export function GoalModField(props: GoalModFieldProps): React.ReactNode {
  return (
    <Field id="goal-mod" label="Mod">
      {props.slots.length === 0 ? (
        <p className="text-xs text-muted-foreground">Tick a slot first, to see the mods it can have.</p>
      ) : (
        <Suspense fallback={<p className="text-xs text-muted-foreground">Loading the mods these slots can have…</p>}>
          <ModPicker {...props} />
        </Suspense>
      )}
    </Field>
  );
}

function ModPicker({ code, slots, chosen, onChange }: GoalModFieldProps): React.ReactNode {
  const mods = use(loadGoalMods(code, slots));
  if (mods.kind === "failed") {
    return <p className="text-xs text-loss">Could not load the mods: {mods.message}</p>;
  }
  return (
    <Combobox items={mods.mods} value={chosen} onValueChange={(mod: string | null) => onChange(mod)}>
      <ComboboxInput id="goal-mod" placeholder="Search mods…" className="w-full" />
      <ComboboxContent>
        <ComboboxEmpty>No mod matches.</ComboboxEmpty>
        <ComboboxList>
          {(mod: string) => (
            <ComboboxItem key={mod} value={mod}>
              {mod}
            </ComboboxItem>
          )}
        </ComboboxList>
      </ComboboxContent>
    </Combobox>
  );
}
