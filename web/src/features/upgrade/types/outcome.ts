export type Stat = "CombinedDps" | "Life" | "EnergyShield" | "FireRes" | "ColdRes" | "LightningRes" | "ChaosRes" | "Spirit";

export interface StatChange {
  stat: Stat;
  before: number;
  after: number;
  change: number;
}
