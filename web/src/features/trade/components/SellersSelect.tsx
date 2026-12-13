import { type Sellers } from "../types/trade";
import { isSellers } from "../utils/tradeForm";

const SELLER_LABELS: Record<Sellers, string> = {
  instant_buyout: "Instant buyout only",
  all: "All sellers",
};

interface SellersSelectProps {
  value: Sellers;
  onChange: (sellers: Sellers) => void;
}

export function SellersSelect({ value, onChange }: SellersSelectProps): React.ReactNode {
  return (
    <select id="sellers" value={value} onChange={(event) => isSellers(event.target.value) && onChange(event.target.value)}>
      {Object.entries(SELLER_LABELS).map(([sellers, label]) => (
        <option key={sellers} value={sellers}>
          {label}
        </option>
      ))}
    </select>
  );
}
