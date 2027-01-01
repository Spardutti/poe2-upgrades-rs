import type { GoalProgress } from "../types/goal";

export function withAmount(template: string, amount: number): string {
  return template.replace("#", String(Math.round(amount * 10) / 10));
}

export function progressText(progress: GoalProgress | null): string {
  if (progress === null) {
    return "Reading your build…";
  }
  const { scored, total } = progress.progress;
  if (progress.step === "sets") {
    return `Testing full sets: ${scored} of ${total}`;
  }
  return total === 0 ? `Searching for ${progress.slot}…` : `Scoring ${progress.slot}: ${scored} of ${total}`;
}
