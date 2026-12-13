import { useState } from "react";
import { useSavedCode } from "../../../shared/hooks/useSavedCode";
import type { Currency, League, Slot, TradeForm } from "../types/trade";
import { toBudget } from "../utils/tradeForm";

export interface TradeFields {
  current: string;
  target: string;
  slot: Slot;
  league: string;
  max: string;
  currency: Currency;
}

export interface TradeFieldSetters {
  current: (code: string) => void;
  target: (code: string) => void;
  slot: (slot: Slot) => void;
  league: (league: string) => void;
  max: (max: string) => void;
  currency: (currency: Currency) => void;
}

/** The Trade form's fields, both codes saved; league falls back to the first one listed. */
export function useTradeForm(leagues: League[]): { fields: TradeFields; set: TradeFieldSetters; form: TradeForm } {
  const [current, setCurrent] = useSavedCode("my-build");
  const [target, setTarget] = useSavedCode("target-build");
  const [slot, setSlot] = useState<Slot>("Ring 1");
  const [chosenLeague, setLeague] = useState("");
  const [max, setMax] = useState("");
  const [currency, setCurrency] = useState<Currency>("exalted");
  const league = chosenLeague || (leagues[0]?.id ?? "");
  const fields = { current, target, slot, league, max, currency };
  const set = { current: setCurrent, target: setTarget, slot: setSlot, league: setLeague, max: setMax, currency: setCurrency };
  const form: TradeForm = {
    current_code: current,
    target_code: target,
    slot,
    league,
    budget: toBudget(max, currency),
    currency,
  };
  return { fields, set, form };
}
