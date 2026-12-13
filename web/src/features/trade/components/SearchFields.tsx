import type { TradeFieldSetters, TradeFields } from "../hooks/useTradeForm";
import { CURRENCIES, SLOTS, type League, type Sellers } from "../types/trade";
import { isCurrency, isSellers, isSlot } from "../utils/tradeForm";
import { LeagueSelect } from "./LeagueSelect";

interface SearchFieldsProps {
  leagues: League[];
  values: Pick<TradeFields, "slot" | "league" | "max" | "currency" | "sellers">;
  on: Pick<TradeFieldSetters, "slot" | "league" | "max" | "currency" | "sellers">;
}

const SELLER_LABELS: Record<Sellers, string> = {
  instant_buyout: "Instant buyout only",
  all: "All sellers",
};

/** Slot, league, max spend, the currency prices are shown in, and which sellers to search. */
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
      <div className="row">
        <label htmlFor="sellers">Sellers</label>
        <select id="sellers" value={values.sellers} onChange={(event) => isSellers(event.target.value) && on.sellers(event.target.value)}>
          {Object.entries(SELLER_LABELS).map(([value, label]) => (
            <option key={value} value={value}>
              {label}
            </option>
          ))}
        </select>
      </div>
    </>
  );
}
