import { invoke } from "@tauri-apps/api/core";

let icons: Promise<Record<string, string>> | null = null;

export function loadCurrencyIcons(): Promise<Record<string, string>> {
  icons ??= invoke<Record<string, string>>("currency_icons").catch(() => {
    icons = null;
    return {};
  });
  return icons;
}
