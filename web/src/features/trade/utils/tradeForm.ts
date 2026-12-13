import { BASE_MODES, CURRENCIES, SELLERS, SLOTS, type BaseMode, type Budget, type Currency, type Sellers, type Slot, type TradeForm } from "../types/trade";

/** The form that produced a lower-base offer, now searching that lower base. */
export function withBase(form: TradeForm, base: string): TradeForm {
  return { ...form, base_override: base };
}

export function searchKey(form: TradeForm): string {
  return JSON.stringify({ ...form, base_override: null });
}

export function isSlot(value: string): value is Slot {
  return SLOTS.some((slot) => slot === value);
}

export function isCurrency(value: string): value is Currency {
  return CURRENCIES.some((currency) => currency === value);
}

export function isSellers(value: string): value is Sellers {
  return SELLERS.some((sellers) => sellers === value);
}

export function toBudget(max: string, currency: Currency): Budget | null {
  const amount = Number(max);
  return max.trim() === "" || !Number.isFinite(amount) ? null : { max: amount, currency };
}

export function isBaseMode(value: string): value is BaseMode {
  return BASE_MODES.some((mode) => mode === value);
}
