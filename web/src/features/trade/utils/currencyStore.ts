import { CURRENCIES, type Currency } from "../types/trade";

export interface CurrencyStore {
  read: () => Currency;
  save: (currency: Currency) => void;
  subscribe: (listener: () => void) => () => void;
}

const STORE_KEY = "max-spend-currency";

export function createCurrencyStore(storage: Pick<Storage, "getItem" | "setItem">): CurrencyStore {
  const listeners = new Set<() => void>();
  return {
    read: () => {
      const saved = storage.getItem(STORE_KEY);
      return CURRENCIES.find((currency) => currency === saved) ?? "exalted";
    },
    save: (currency) => {
      storage.setItem(STORE_KEY, currency);
      listeners.forEach((listener) => listener());
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}
