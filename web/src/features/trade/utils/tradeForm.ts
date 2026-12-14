import { CURRENCIES, type Budget, type Currency, type TradeForm } from "../types/trade";

export function withBase(form: TradeForm, base: string): TradeForm {
  return { ...form, base_override: base };
}

export function searchKey(form: TradeForm): string {
  return JSON.stringify({ ...form, base_override: null });
}

export function isCurrency(value: string): value is Currency {
  return CURRENCIES.some((currency) => currency === value);
}

export function toBudget(max: string, currency: Currency): Budget | null {
  const amount = Number(max);
  return max.trim() === "" || !Number.isFinite(amount) ? null : { max: amount, currency };
}
