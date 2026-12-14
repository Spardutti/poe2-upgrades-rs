import type { BuildSummary } from "../types/buildSummary";

export function buildSummaryText({ class: className, ascendancy, level }: BuildSummary): string {
  const name = ascendancy === null ? className : `${ascendancy} ${className}`;
  return level === null ? name : `${name}, level ${level}`;
}
