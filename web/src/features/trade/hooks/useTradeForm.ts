import { useState } from "react";
import { useResistPenalty } from "../../../shared/hooks/useResistPenalty";
import { useSavedCode } from "../../../shared/hooks/useSavedCode";
import type { BaseMode, Currency, League, Sellers, Slot, TradeForm } from "../types/trade";
import { toBudget } from "../utils/tradeForm";

export interface TradeFields {
  current: string;
  target: string;
  slot: Slot;
  league: string;
  max: string;
  currency: Currency;
  sellers: Sellers;
  keepMoveSpeed: boolean;
  base: BaseMode;
}

export interface TradeFieldSetters {
  current: (code: string) => void;
  target: (code: string) => void;
  slot: (slot: Slot) => void;
  league: (league: string) => void;
  max: (max: string) => void;
  currency: (currency: Currency) => void;
  sellers: (sellers: Sellers) => void;
  keepMoveSpeed: (keep: boolean) => void;
  base: (mode: BaseMode) => void;
}

/** The Trade form's fields, both codes saved; league falls back to the first one listed. */
export function useTradeForm(leagues: League[]): { fields: TradeFields; set: TradeFieldSetters; form: TradeForm } {
  const [current, setCurrent] = useSavedCode("my-build");
  const [target, setTarget] = useSavedCode("target-build");
  const [slot, setSlot] = useState<Slot>("Weapon 1");
  const [chosenLeague, setLeague] = useState("");
  const [max, setMax] = useState("");
  const [currency, setCurrency] = useState<Currency>("exalted");
  const [sellers, setSellers] = useState<Sellers>("instant_buyout");
  const [keepMoveSpeed, setKeepMoveSpeed] = useState(true);
  const [base, setBase] = useState<BaseMode>("similar");
  const [resistPenalty] = useResistPenalty();
  const league = chosenLeague || (leagues[0]?.id ?? "");
  const fields = { current, target, slot, league, max, currency, sellers, keepMoveSpeed, base };
  const set = { current: setCurrent, target: setTarget, slot: setSlot, league: setLeague, max: setMax, currency: setCurrency, sellers: setSellers, keepMoveSpeed: setKeepMoveSpeed, base: setBase };
  const form: TradeForm = {
    current_code: current,
    target_code: target,
    slot,
    league,
    budget: toBudget(max, currency),
    currency,
    sellers,
    keep_move_speed: keepMoveSpeed,
    base,
    base_override: null,
    resist_penalty: resistPenalty,
  };
  return { fields, set, form };
}
