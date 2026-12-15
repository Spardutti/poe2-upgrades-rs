import { Suspense, use, useState } from "react";
import { loadMustHaveOptions } from "../api/trade";
import type { TradeForm } from "../types/trade";
import { mustHaveMatches } from "../utils/mustHaveMatch";

interface MustHaveFieldProps {
  form: TradeForm;
  chosen: string[];
  onChange: (mods: string[]) => void;
}

export function MustHaveField(props: MustHaveFieldProps): React.ReactNode {
  return (
    <div className="fld must">
      <label htmlFor="must">Must have</label>
      <ChosenMods chosen={props.chosen} onChange={props.onChange} />
      <Suspense fallback={<p className="same">Loading the mods this slot can roll…</p>}>
        <MustHavePicker {...props} />
      </Suspense>
    </div>
  );
}

function MustHavePicker({ form, chosen, onChange }: MustHaveFieldProps): React.ReactNode {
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
      <input id="must" placeholder="Type a mod, e.g. spirit" value={query} onChange={(e) => setQuery(e.target.value)} />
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

function ChosenMods({ chosen, onChange }: Omit<MustHaveFieldProps, "form">): React.ReactNode {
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
