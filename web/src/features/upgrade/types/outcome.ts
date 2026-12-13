export type Stat = "CombinedDps" | "Life" | "FireRes" | "ColdRes" | "LightningRes" | "ChaosRes";

export interface BuildStats {
  combined_dps: number;
  life: number;
  fire_res: number;
  cold_res: number;
  lightning_res: number;
  chaos_res: number;
}

export interface StatChange {
  stat: Stat;
  before: number;
  after: number;
  change: number;
}

export interface SlotChanges {
  slot: string;
  replacing: string | null;
  rows: StatChange[];
}

/** Mirrors the Rust `upgrade::Outcome`. */
export type Outcome =
  | { kind: "stats"; stats: BuildStats }
  | { kind: "trial"; slots: SlotChanges[] };

export type ScreenResult =
  | { kind: "empty" }
  | { kind: "stale" }
  | { kind: "done"; outcome: Outcome }
  | { kind: "failed"; message: string };
