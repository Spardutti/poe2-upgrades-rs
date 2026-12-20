import { cn } from "cn";
import { XIcon } from "lucide-react";
import { Suspense, use } from "react";
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList } from "@/shared/components/ui/combobox";
import { Label } from "@/shared/components/ui/label";
import { loadMustHaveOptions } from "../api/trade";
import type { TradeForm } from "../types/trade";

interface MustHaveFieldProps {
  label: string;
  id: string;
  form: TradeForm;
  chosen: string[];
  onChange: (mods: string[]) => void;
}

export function MustHaveField(props: MustHaveFieldProps): React.ReactNode {
  return (
    <div className="grid content-start gap-1.5">
      <Label htmlFor={props.id}>{props.label}</Label>
      <Suspense fallback={<p className="text-xs text-muted-foreground">Loading the mods this slot can roll…</p>}>
        <ModPicker {...props} />
      </Suspense>
      <ChosenMods {...props} />
    </div>
  );
}

function ModPicker({ id, form, chosen, onChange }: MustHaveFieldProps): React.ReactNode {
  const options = use(loadMustHaveOptions(form));
  if (options.kind === "failed") {
    return <p className="text-xs text-loss">Could not load the mods: {options.message}</p>;
  }
  if (options.mods.length === 0) {
    return <p className="text-xs text-muted-foreground">PoB lists no mods for this slot.</p>;
  }
  const open = options.mods.filter((mod) => !chosen.includes(mod));
  return (
    <Combobox items={open} value={null} onValueChange={(mod: string | null) => mod !== null && onChange([...chosen, mod])}>
      <ComboboxInput id={id} placeholder="Search mods…" className="w-full" />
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

function ChosenMods({ id, chosen, onChange }: MustHaveFieldProps): React.ReactNode {
  if (chosen.length === 0) {
    return null;
  }
  return (
    <ul className="flex flex-wrap gap-1.5">
      {chosen.map((mod) => (
        <li key={mod} className={cn("flex items-center gap-1 rounded-full py-0.5 pr-1 pl-2.5 text-xs font-medium", id === "avoid" ? "bg-loss-soft text-loss" : "bg-gain-soft text-gain")}>
          {mod}
          <button type="button" className="rounded-full p-0.5 hover:bg-foreground/10" aria-label={`Remove ${mod}`} onClick={() => onChange(chosen.filter((kept) => kept !== mod))}>
            <XIcon className="size-3" />
          </button>
        </li>
      ))}
    </ul>
  );
}
