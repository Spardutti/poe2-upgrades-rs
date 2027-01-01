import { Channel, invoke } from "@tauri-apps/api/core";
import type { GoalForm, GoalMods, GoalProgress, GoalReply } from "../types/goal";

const goalMods = new Map<string, Promise<GoalMods>>();

/** One request per build and slots per app run; never rejects, and a failure is kept until forgotten, so Suspense can settle. */
export function loadGoalMods(code: string, slots: string[]): Promise<GoalMods> {
  const key = JSON.stringify([code, slots]);
  const cached = goalMods.get(key);
  if (cached) {
    return cached;
  }
  const loading = invoke<string[]>("goal_mods", { code, slots }).then(
    (mods): GoalMods => ({ kind: "ready", mods }),
    (error: unknown): GoalMods => ({ kind: "failed", message: String(error) }),
  );
  goalMods.set(key, loading);
  return loading;
}

export function forgetGoalMods(code: string, slots: string[]): void {
  goalMods.delete(JSON.stringify([code, slots]));
}

export function searchGoal(form: GoalForm, onProgress: (progress: GoalProgress) => void): Promise<GoalReply> {
  const channel = new Channel<GoalProgress>();
  channel.onmessage = onProgress;
  return invoke<GoalReply>("goal_search", { form, onProgress: channel });
}
