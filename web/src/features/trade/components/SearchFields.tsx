import { CURRENCIES, SLOTS, type Currency, type League, type Slot } from "../types/trade";
import { isCurrency, isSlot } from "../utils/tradeForm";
import { LeagueSelect } from "./LeagueSelect";

interface SearchFieldValues {
  slot: Slot;
  league: string;
  max: string;
  currency: Currency;
}

interface SearchFieldsProps {
  leagues: League[];
  values: SearchFieldValues;
  on: { slot: (slot: Slot) => void; league: (league: string) => void; max: (max: string) => void; currency: (currency: Currency) => void };
}

/** Slot, league, max spend and the currency prices are shown in. */
export function SearchFields({ leagues, values, on }: SearchFieldsProps): React.ReactNode {
  return (
    <>
      <div className="row">
        <label htmlFor="slot">Slot</label>
        <select id="slot" value={values.slot} onChange={(event) => isSlot(event.target.value) && on.slot(event.target.value)}>
          {SLOTS.map((name) => (
            <option key={name}>{name}</option>
          ))}
        </select>
        <label htmlFor="league">League</label>
        <LeagueSelect leagues={leagues} value={values.league} onChange={on.league} />
      </div>
      <div className="row">
        <label htmlFor="max">Max spend (blank for no limit)</label>
        <input id="max" type="number" min="0" step="any" value={values.max} onChange={(event) => on.max(event.target.value)} />
        <select
          aria-label="Currency"
          value={values.currency}
          onChange={(event) => isCurrency(event.target.value) && on.currency(event.target.value)}
        >
          {CURRENCIES.map((name) => (
            <option key={name}>{name}</option>
          ))}
        </select>
      </div>
    </>
  );
}
