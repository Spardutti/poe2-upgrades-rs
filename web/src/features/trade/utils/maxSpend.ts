export function maxSpendProblem(max: string): string | null {
  if (max.trim() === "") {
    return null;
  }
  const amount = Number(max);
  return Number.isFinite(amount) && amount > 0 ? null : "Max spend needs a number above 0, like 10";
}
