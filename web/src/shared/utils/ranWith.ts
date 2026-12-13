export interface RanWith<T> {
  inputs: string | null;
  result: T;
}

export interface Fallbacks<T> {
  empty: T;
  stale: T;
}

export function resultFor<T>(ran: RanWith<T>, current: string, fallbacks: Fallbacks<T>): T {
  if (ran.inputs === null) {
    return fallbacks.empty;
  }
  return ran.inputs === current ? ran.result : fallbacks.stale;
}
