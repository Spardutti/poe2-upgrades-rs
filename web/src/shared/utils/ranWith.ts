export interface RanWith<T> {
  inputs: string | null;
  result: T;
}

export function resultFor<T>(ran: RanWith<T>, current: string, empty: T): T {
  return ran.inputs === current ? ran.result : empty;
}
