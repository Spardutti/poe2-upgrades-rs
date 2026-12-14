const RATE_LIMITED_TEXT = /asks us to wait (\d+) s/;

export function waitSeconds(message: string): number | null {
  const found = RATE_LIMITED_TEXT.exec(message)?.[1];
  return found === undefined ? null : Number(found);
}
