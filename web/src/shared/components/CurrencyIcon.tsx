import { Suspense, use } from "react";
import { loadCurrencyIcons } from "../api/currencyIcons";
import { itemIcon } from "../api/itemIcon";

export function CurrencyIcon({ currency }: { currency: string }): React.ReactNode {
  return (
    <Suspense fallback={<span className="cur-name">{currency}</span>}>
      <Picture currency={currency} />
    </Suspense>
  );
}

function Picture({ currency }: { currency: string }): React.ReactNode {
  const url = use(loadCurrencyIcons())[currency];
  const src = url === undefined ? null : use(itemIcon({ kind: "url", url }));
  return src === null ? <span className="cur-name">{currency}</span> : <img className="cur" src={src} alt={currency} title={currency} />;
}
