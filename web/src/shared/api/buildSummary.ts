import { invoke } from "@tauri-apps/api/core";
import type { BuildSummary } from "../types/buildSummary";

const summaries = new Map<string, Promise<BuildSummary | null>>();

export function summarizeBuild(code: string): Promise<BuildSummary | null> {
  let summary = summaries.get(code);
  if (summary === undefined) {
    summary = invoke<BuildSummary | null>("summarize_build", { code }).catch(() => null);
    summaries.set(code, summary);
  }
  return summary;
}
