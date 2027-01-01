import { Suspense, use, useState } from "react";
import { Button } from "@/shared/components/ui/button";
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList } from "@/shared/components/ui/combobox";
import { Field } from "../../trade/components/SearchFields";
import { forgetGoalMods, loadGoalMods } from "../api/goal";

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
  const [, setTries] = useState(0);
  const mods = use(loadGoalMods(code, slots));
  if (mods.kind === "failed") {
    const retry = (): void => {
      forgetGoalMods(code, slots);
      setTries((tries) => tries + 1);
    };
    return (
      <p className="flex items-center gap-2 text-xs text-loss">
        Could not load the mods: {mods.message}
        <Button variant="link" size="sm" onClick={retry}>
          Try again
        </Button>
      </p>
    );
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
