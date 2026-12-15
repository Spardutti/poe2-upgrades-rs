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
}

export interface CharacterBook {
  characters: Character[];
  lastId: CharacterId | null;
}

export type CharacterDraft = Omit<Character, "id">;
