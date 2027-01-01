import type { Character } from "../../characters/types/character";
import type { Currency, League, Sellers } from "../../trade/types/trade";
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

export function useGoalForm(_leagues: League[], _character: Character): GoalSearch {
  throw new Error("stub");
}
