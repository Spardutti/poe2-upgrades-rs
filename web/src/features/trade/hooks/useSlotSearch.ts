import { useState, useSyncExternalStore } from "react";
import type { Character } from "../../characters/types/character";
import type { SlotPair } from "../../gear/types/gear";
import type { BaseMode, Currency, League, Sellers, TradeForm, UniqueMode } from "../types/trade";
import { createCurrencyStore } from "../utils/currencyStore";
import { toBudget } from "../utils/tradeForm";
import { type Avoid, useAvoid } from "./useAvoid";
import { type MustHave, useMustHave } from "./useMustHave";
import { type SpiritPicker, useSpiritPick } from "./useSpiritPick";

export interface SlotSearchFields {
  league: string;
  max: string;
  currency: Currency;
  sellers: Sellers;
  keepMoveSpeed: boolean;
  keepSkills: boolean;
  keepResists: boolean;
  base: BaseMode;
  uniqueMode: UniqueMode;
  spiritNeeded: string;
  ignoreEquipped: boolean;
}

export type SlotSearchSetters = { [Field in keyof SlotSearchFields]: (value: SlotSearchFields[Field]) => void };

export interface SlotSearch extends MustHave, Avoid {
  fields: SlotSearchFields;
  set: SlotSearchSetters;
  form: TradeForm;
  spirit: SpiritPicker;
}

export const currencyStore = createCurrencyStore(localStorage);

/** The drawer's search options; codes, item set and penalty come from the character, slots from the pair. */
export function useSlotSearch(leagues: League[], character: Character, pair: SlotPair): SlotSearch {
  const [chosenLeague, setLeague] = useState("");
  const [max, setMax] = useState("");
  const currency = useSyncExternalStore(currencyStore.subscribe, currencyStore.read);
  const [sellers, setSellers] = useState<Sellers>("instant_buyout");
  const [keepMoveSpeed, setKeepMoveSpeed] = useState(true);
  const [keepSkills, setKeepSkills] = useState(true);
  const [keepResists, setKeepResists] = useState(true);
  const [base, setBase] = useState<BaseMode>("similar");
  const [uniqueMode, setUniqueMode] = useState<UniqueMode>("copies");
  const { mustHave, setMustHave } = useMustHave(character, pair.slot);
  const { avoid, setAvoid } = useAvoid(character, pair.slot);
  const spirit = useSpiritPick(character, pair.slot);
  const [spiritNeeded, setSpiritNeeded] = useState("");
  const [ignoreEquipped, setIgnoreEquipped] = useState(false);
  const league = chosenLeague || (leagues[0]?.id ?? "");
  const fields = { league, max, currency, sellers, keepMoveSpeed, keepSkills, keepResists, base, uniqueMode, spiritNeeded, ignoreEquipped };
  const set = { league: setLeague, max: setMax, currency: currencyStore.save, sellers: setSellers, keepMoveSpeed: setKeepMoveSpeed, keepSkills: setKeepSkills, keepResists: setKeepResists, base: setBase, uniqueMode: setUniqueMode, spiritNeeded: setSpiritNeeded, ignoreEquipped: setIgnoreEquipped };
  const form = tradeForm({ character, pair, fields, mustHave, avoid });
  return { fields, set, form, mustHave, setMustHave, avoid, setAvoid, spirit };
}

interface FormParts {
  character: Character;
  pair: SlotPair;
  fields: SlotSearchFields;
  mustHave: string[];
  avoid: string[];
}

function tradeForm({ character, pair, fields, mustHave, avoid }: FormParts): TradeForm {
  return {
    current_code: character.myCode,
    target_code: character.targetCode,
    slot: pair.slot,
    target_slot: pair.target === null ? null : pair.target_slot,
    target_item_set: character.itemSet?.id ?? null,
    league: fields.league,
    budget: toBudget(fields.max, fields.currency),
    currency: fields.currency,
    sellers: fields.sellers,
    keep_move_speed: fields.keepMoveSpeed,
    keep_skills: fields.keepSkills,
    keep_resists: fields.keepResists,
    base: fields.base,
    unique_mode: fields.uniqueMode,
    base_override: null,
    resist_penalty: character.resistPenalty,
    must_have: mustHave,
    avoid,
    spirit_needed: fields.spiritNeeded.trim() === "" ? null : Number(fields.spiritNeeded),
    ignore_equipped: fields.ignoreEquipped,
  };
}
