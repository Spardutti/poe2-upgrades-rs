import { convertFileSrc, invoke } from "@tauri-apps/api/core";

export type IconRequest =
  | { kind: "url"; url: string }
  | { kind: "item"; name: string; base: string; unique: boolean };

const icons = new Map<string, Promise<string | null>>();
const RETRY_AFTER_MS = 60_000;

/** The picture as a URL the window may load; null when there is none. A failed download is tried again after a minute. */
export function itemIcon(request: IconRequest): Promise<string | null> {
  const key = JSON.stringify(request);
  let icon = icons.get(key);
  if (icon === undefined) {
    icon = invoke<string | null>("item_icon", { request }).then(
      (path) => (path === null ? null : convertFileSrc(path)),
      () => {
        setTimeout(() => icons.delete(key), RETRY_AFTER_MS);
        return null;
      },
    );
    icons.set(key, icon);
  }
  return icon;
}
