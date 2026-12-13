import type { TradeFieldSetters, TradeFields } from "../hooks/useTradeForm";
import { CURRENCIES, SLOTS, type League } from "../types/trade";
import { isCurrency, isSlot } from "../utils/tradeForm";
import { LeagueSelect } from "./LeagueSelect";

interface SearchFieldsProps {
  leagues: League[];
  values: Pick<TradeFields, "slot" | "league" | "max" | "currency">;
  on: Pick<TradeFieldSetters, "slot" | "league" | "max" | "currency">;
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
