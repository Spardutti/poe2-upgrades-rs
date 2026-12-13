import type { Price } from "../types/trade";

export function formatPrice(price: Price | null): string {
  return price ? `${price.amount} ${price.currency}` : "no price";
}
