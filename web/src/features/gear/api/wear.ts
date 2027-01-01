import { invoke } from "@tauri-apps/api/core";

export interface WearForm {
  code: string;
  slot: string;
  item_text: string;
}

export function wearItem(form: WearForm): Promise<string> {
  return invoke<string>("wear_item", { form });
}
