import { CurrencyIcon } from "../../../shared/components/CurrencyIcon";

export function PriceTag({ amount, currency }: { amount: number | null; currency: string }): React.ReactNode {
  if (amount === null) {
    return <span className="price-tag">price unknown</span>;
  }
  return (
    <span className="price-tag">
      {Number(amount.toFixed(1))}
      <CurrencyIcon currency={currency} />
    </span>
  );
}
