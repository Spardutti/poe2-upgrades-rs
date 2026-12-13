import type { TradeFieldSetters, TradeFields } from "../hooks/useTradeForm";
import { CURRENCIES, SLOTS, type League } from "../types/trade";
import { isCurrency, isSlot } from "../utils/tradeForm";
import { LeagueSelect } from "./LeagueSelect";
import { SellersSelect } from "./SellersSelect";

interface SearchFieldsProps {
  leagues: League[];
  values: Pick<TradeFields, "slot" | "league" | "max" | "currency" | "sellers" | "keepMoveSpeed" | "sameBase">;
  on: Pick<TradeFieldSetters, "slot" | "league" | "max" | "currency" | "sellers" | "keepMoveSpeed" | "sameBase">;
}

/** Slot, league, max spend, the currency prices are shown in, which sellers to search, the base toggle, and for boots the speed toggle. */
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
        <SellersSelect value={values.sellers} onChange={on.sellers} />
      </div>
      <div className="row">
        <input id="same-base" type="checkbox" checked={values.sameBase} onChange={(event) => on.sameBase(event.target.checked)} />
        <label htmlFor="same-base">Same base only</label>
      </div>
      {values.slot === "Boots" && (
        <div className="row">
          <input
            id="keep-move-speed"
            type="checkbox"
            checked={values.keepMoveSpeed}
            onChange={(event) => on.keepMoveSpeed(event.target.checked)}
          />
          <label htmlFor="keep-move-speed">Same or more movement speed</label>
        </div>
      )}
    </>
  );
}
