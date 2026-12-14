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
}

export interface CharacterBook {
  characters: Character[];
  lastId: CharacterId | null;
}

export type CharacterDraft = Omit<Character, "id">;
