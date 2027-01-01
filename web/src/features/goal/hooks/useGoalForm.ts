import { useState, useSyncExternalStore } from "react";
import type { Character } from "../../characters/types/character";
import { currencyStore } from "../../trade/hooks/useSlotSearch";
import type { Currency, League, Sellers } from "../../trade/types/trade";
import { toBudget } from "../../trade/utils/tradeForm";
import type { GoalForm } from "../types/goal";

export interface GoalFields {
  template: string | null;
  total: string;
  slots: string[];
  league: string;
  max: string;
  currency: Currency;
  sellers: Sellers;
}

export type GoalSetters = { [Field in keyof GoalFields]: (value: GoalFields[Field]) => void };

export interface GoalSearch {
  fields: GoalFields;
  set: GoalSetters;
  form: GoalForm | null;
}

export function useGoalForm(leagues: League[], character: Character): GoalSearch {
  const [template, setTemplate] = useState<string | null>(null);
  const [total, setTotal] = useState("");
  const [slots, setSlots] = useState<string[]>([]);
  const [chosenLeague, setLeague] = useState("");
  const [max, setMax] = useState("");
  const currency = useSyncExternalStore(currencyStore.subscribe, currencyStore.read);
  const [sellers, setSellers] = useState<Sellers>("instant_buyout");
  const fields = { template, total, slots, league: chosenLeague || (leagues[0]?.id ?? ""), max, currency, sellers };
  const set = { template: setTemplate, total: setTotal, slots: setSlots, league: setLeague, max: setMax, currency: currencyStore.save, sellers: setSellers };
  return { fields, set, form: goalForm(character, fields) };
}

function goalForm(character: Character, fields: GoalFields): GoalForm | null {
  if (fields.template === null) {
    return null;
  }
  return {
    current_code: character.myCode,
    resist_penalty: character.resistPenalty,
    template: fields.template,
    total: Number(fields.total),
    slots: fields.slots,
    league: fields.league,
    budget: toBudget(fields.max, fields.currency),
    currency: fields.currency,
    sellers: fields.sellers,
  };
}
