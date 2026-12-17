import type { ResistPenalty } from "../../../shared/types/resistPenalty";

export type CharacterId = string & { readonly __brand: "CharacterId" };

export interface ItemSetChoice {
  id: string;
  title: string;
}

export interface Character {
  id: CharacterId;
  name: string;
  myCode: string;
  targetCode: string;
  itemSet: ItemSetChoice | null;
  resistPenalty: ResistPenalty | null;
  /** Mods every search result must carry, by your slot; missing on characters saved before it existed. */
  mustHave?: Record<string, string[]>;
  /** Mods no search result may carry, by your slot. */
  avoid?: Record<string, string[]>;
  spiritPick?: SpiritPick | null;
}

/** A listing picked for spirit in one slot, made on the build code myCode; a new code means it was bought. */
export interface SpiritPick {
  slot: string;
  added: number;
  myCode: string;
}

export interface CharacterBook {
  characters: Character[];
  lastId: CharacterId | null;
}

export type CharacterDraft = Omit<Character, "id">;
