import { useState } from "react";
import type { SlotPair } from "../../gear/types/gear";
import type { SlotSearch } from "../hooks/useSlotSearch";
import { CURRENCIES, type BaseMode, type League, type Sellers, type UniqueMode } from "../types/trade";
import { isCurrency } from "../utils/tradeForm";
import { maxSpendProblem } from "../utils/maxSpend";
import { LeagueSelect } from "./LeagueSelect";
import { Segmented } from "./Segmented";
import { MustHaveField } from "./MustHaveField";
import { SpiritField } from "./SpiritField";

interface SlotSearchFormProps {
  leagues: League[];
  pair: SlotPair;
  search: SlotSearch;
  isPending: boolean;
  onSearch: () => void;
}

const SELLERS = [
  { value: "instant_buyout", label: "Instant buyout only" },
  { value: "all", label: "All sellers" },
] as const satisfies readonly { value: Sellers; label: string }[];

const BASES = [
  { value: "similar", label: "Similar" },
  { value: "exact", label: "Same" },
  { value: "any", label: "Any" },
] as const satisfies readonly { value: BaseMode; label: string }[];

const SPIRIT_MOD = "# to Spirit";

const SPEED = [
  { value: "keep", label: "Same or more" },
  { value: "any", label: "Any" },
] as const;

export function SlotSearchForm({ leagues, pair, search, isPending, onSearch }: SlotSearchFormProps): React.ReactNode {
  const [problem, setProblem] = useState<string | null>(null);
  const { fields, set } = search;
  const unique = pair.target?.rarity === "UNIQUE" ? pair.target.name : null;
  const submit = (event: React.FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    const found = maxSpendProblem(fields.max);
    setProblem(found);
    if (found === null) {
      onSearch();
    }
  };
  return (
    <form className="opts" noValidate onSubmit={submit}>
      {problem && (
        <div className="errs" role="alert">
          <b>Fix 1 thing to search</b>
          <a href="#mx">{problem}</a>
        </div>
      )}
      <div className="fld">
        <label htmlFor="league">League</label>
        <LeagueSelect leagues={leagues} value={fields.league} onChange={set.league} />
      </div>
      <MaxSpendField search={search} />
      <Segmented legend="Sellers" options={SELLERS} value={fields.sellers} onChange={set.sellers} />
      {unique && <UniqueField search={search} unique={unique} />}
      {(!unique || fields.uniqueMode === "rares") && (
        <>
          <Segmented legend="Bases" options={BASES} value={fields.base} onChange={set.base} />
          <MustHaveField label="Must have" id="must" form={search.form} chosen={search.mustHave} onChange={search.setMustHave} />
          <MustHaveField label="Avoid" id="avoid" form={search.form} chosen={search.avoid} onChange={search.setAvoid} />
          <SpiritField value={fields.spiritNeeded} onChange={set.spiritNeeded} form={search.form} pick={search.spirit.pick} showNeed={search.mustHave.includes(SPIRIT_MOD)} />
        </>
      )}
      {pair.slot === "Boots" && <SpeedField search={search} />}
      <button className="go" type="submit" disabled={isPending}>
        {isPending ? "Searching…" : "Search trade"}
      </button>
    </form>
  );
}

function MaxSpendField({ search }: { search: SlotSearch }): React.ReactNode {
  const { fields, set } = search;
  return (
    <div className="fld">
      <label htmlFor="mx">Max spend</label>
      <span className="pair">
        <input id="mx" inputMode="decimal" placeholder="no limit" value={fields.max} onChange={(e) => set.max(e.target.value)} />
        <select aria-label="Currency" value={fields.currency} onChange={(e) => isCurrency(e.target.value) && set.currency(e.target.value)}>
          {CURRENCIES.map((name) => (
            <option key={name}>{name}</option>
          ))}
        </select>
      </span>
    </div>
  );
}

function UniqueField({ search, unique }: { search: SlotSearch; unique: string }): React.ReactNode {
  const options = [
    { value: "copies", label: `Copies of ${unique}` },
    { value: "rares", label: "Rares instead" },
  ] as const satisfies readonly { value: UniqueMode; label: string }[];
  return <Segmented legend="Unique" options={options} value={search.fields.uniqueMode} onChange={search.set.uniqueMode} />;
}

function SpeedField({ search }: { search: SlotSearch }): React.ReactNode {
  const { fields, set } = search;
  return (
    <Segmented
      legend="Movement speed"
      options={SPEED}
      value={fields.keepMoveSpeed ? "keep" : "any"}
      onChange={(speed) => set.keepMoveSpeed(speed === "keep")}
    />
  );
}
