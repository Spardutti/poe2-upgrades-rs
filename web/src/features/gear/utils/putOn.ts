export type PutOn = { kind: "idle" } | { kind: "worn" } | { kind: "failed"; message: string };

export async function putOn(wear: () => Promise<void>): Promise<PutOn> {
  try {
    await wear();
    return { kind: "worn" };
  } catch (error: unknown) {
    return { kind: "failed", message: error instanceof Error ? error.message : String(error) };
  }
}

export function isWearable(slot: string): boolean {
  return !slot.startsWith("Jewel ");
}
