import { CURRENCIES, SLOTS, type Budget, type Currency, type Slot } from "../types/trade";

export function isSlot(value: string): value is Slot {
  return SLOTS.some((slot) => slot === value);
}

export function isCurrency(value: string): value is Currency {
  return CURRENCIES.some((currency) => currency === value);
}

/** A blank or unreadable max spend means no budget. */
export function toBudget(max: string, currency: Currency): Budget | null {
  const amount = Number(max);
  return max.trim() === "" || !Number.isFinite(amount) ? null : { max: amount, currency };
}
