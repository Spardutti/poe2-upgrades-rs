import { Channel, invoke } from "@tauri-apps/api/core";
import type { GearEvent, GearForm, SlotGap } from "../types/gear";

export function compareGear(form: GearForm, onEvent: (event: GearEvent) => void): Promise<SlotGap[]> {
  const channel = new Channel<GearEvent>();
  channel.onmessage = onEvent;
  return invoke<SlotGap[]>("compare_gear", { form, onEvent: channel });
}
