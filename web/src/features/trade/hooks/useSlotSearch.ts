import { useState } from "react";
import type { Character } from "../../characters/types/character";
import type { SlotPair } from "../../gear/types/gear";
import type { BaseMode, Currency, League, Sellers, TradeForm, UniqueMode } from "../types/trade";
import { toBudget } from "../utils/tradeForm";
import { type MustHave, useMustHave } from "./useMustHave";
import { type SpiritPicker, useSpiritPick } from "./useSpiritPick";

export interface SlotSearchFields {
  league: string;
  max: string;
  currency: Currency;
  sellers: Sellers;
  keepMoveSpeed: boolean;
  base: BaseMode;
  uniqueMode: UniqueMode;
  spiritNeeded: string;
}

export type SlotSearchSetters = { [Field in keyof SlotSearchFields]: (value: SlotSearchFields[Field]) => void };

export interface SlotSearch extends MustHave {
  fields: SlotSearchFields;
  set: SlotSearchSetters;
  form: TradeForm;
  spirit: SpiritPicker;
}

/** The drawer's search options; codes, item set and penalty come from the character, slots from the pair. */
export function useSlotSearch(leagues: League[], character: Character, pair: SlotPair): SlotSearch {
  const [chosenLeague, setLeague] = useState("");
  const [max, setMax] = useState("");
  const [currency, setCurrency] = useState<Currency>("exalted");
  const [sellers, setSellers] = useState<Sellers>("instant_buyout");
  const [keepMoveSpeed, setKeepMoveSpeed] = useState(true);
  const [base, setBase] = useState<BaseMode>("similar");
  const [uniqueMode, setUniqueMode] = useState<UniqueMode>("copies");
  const { mustHave, setMustHave } = useMustHave(character, pair.slot);
  const spirit = useSpiritPick(character, pair.slot);
  const [spiritNeeded, setSpiritNeeded] = useState("");
  const league = chosenLeague || (leagues[0]?.id ?? "");
  const fields = { league, max, currency, sellers, keepMoveSpeed, base, uniqueMode, spiritNeeded };
  const set = { league: setLeague, max: setMax, currency: setCurrency, sellers: setSellers, keepMoveSpeed: setKeepMoveSpeed, base: setBase, uniqueMode: setUniqueMode, spiritNeeded: setSpiritNeeded };
  const form: TradeForm = {
    current_code: character.myCode,
    target_code: character.targetCode,
    slot: pair.slot,
    target_slot: pair.target_slot,
    target_item_set: character.itemSet?.id ?? null,
    league,
    budget: toBudget(max, currency),
    currency,
    sellers,
    keep_move_speed: keepMoveSpeed,
    base,
    unique_mode: uniqueMode,
    base_override: null,
    resist_penalty: character.resistPenalty,
    must_have: mustHave,
    spirit_needed: spiritNeeded.trim() === "" ? null : Number(spiritNeeded),
  };
  return { fields, set, form, mustHave, setMustHave, spirit };
}
