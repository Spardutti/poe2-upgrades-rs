import type { GoalForm, GoalProgress, GoalReply } from "../types/goal";

export function loadGoalMods(_code: string, _slots: string[]): Promise<string[]> {
  throw new Error("stub");
}

export function searchGoal(_form: GoalForm, _onProgress: (progress: GoalProgress) => void): Promise<GoalReply> {
  throw new Error("stub");
}
