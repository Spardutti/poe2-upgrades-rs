import { Suspense, use, useState } from "react";
import { loadMustHaveOptions } from "../api/trade";
import type { TradeForm } from "../types/trade";
import { mustHaveMatches } from "../utils/mustHaveMatch";

interface MustHaveFieldProps {
  label: string;
  id: string;
  form: TradeForm;
  chosen: string[];
  onChange: (mods: string[]) => void;
}

export function MustHaveField(props: MustHaveFieldProps): React.ReactNode {
  return (
    <div className={`fld must ${props.id}`}>
      <label htmlFor={props.id}>{props.label}</label>
      <ChosenMods chosen={props.chosen} onChange={props.onChange} />
      <Suspense fallback={<p className="same">Loading the mods this slot can roll…</p>}>
        <MustHavePicker {...props} />
      </Suspense>
    </div>
  );
}

function MustHavePicker({ id, form, chosen, onChange }: MustHaveFieldProps): React.ReactNode {
  const options = use(loadMustHaveOptions(form));
  const [query, setQuery] = useState("");
  if (options.kind === "failed") {
    return <p className="bad">Could not load the mods: {options.message}</p>;
  }
  if (options.mods.length === 0) {
    return <p className="same">PoB lists no mods for this slot.</p>;
  }
  const add = (mod: string): void => {
    onChange([...chosen, mod]);
    setQuery("");
  };
  return (
    <>
      <input id={id} placeholder="Type a mod" value={query} onChange={(e) => setQuery(e.target.value)} />
      <ul className="picks" aria-label="Matching mods">
        {mustHaveMatches(options.mods, chosen, query).map((mod) => (
          <li key={mod}>
            <button type="button" onClick={() => add(mod)}>
              {mod}
            </button>
          </li>
        ))}
      </ul>
    </>
  );
}

function ChosenMods({ chosen, onChange }: Pick<MustHaveFieldProps, "chosen" | "onChange">): React.ReactNode {
  if (chosen.length === 0) {
    return null;
  }
  return (
    <ul className="tags">
      {chosen.map((mod) => (
        <li key={mod}>
          {mod}
          <button type="button" aria-label={`Remove ${mod}`} onClick={() => onChange(chosen.filter((kept) => kept !== mod))}>
            ✕
          </button>
        </li>
      ))}
    </ul>
  );
}
