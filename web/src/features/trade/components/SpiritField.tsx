import { Suspense, use } from "react";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import type { SpiritPick } from "../../characters/types/character";
import { loadSpiritGap } from "../api/trade";
import type { TradeForm } from "../types/trade";
import { spiritNeedText } from "../utils/spiritNeed";

interface SpiritFieldProps {
  value: string;
  onChange: (value: string) => void;
  form: TradeForm;
  pick: SpiritPick | null;
  showNeed: boolean;
}

export function SpiritField({ value, onChange, form, pick, showNeed }: SpiritFieldProps): React.ReactNode {
  return (
    <div className="grid content-start gap-1.5">
      <Label htmlFor="spirit">Spirit to add</Label>
      <Input id="spirit" type="number" min="0" step="1" placeholder="none" value={value} onChange={(e) => onChange(e.target.value)} />
      {showNeed && (
        <Suspense fallback={<p className="text-xs text-muted-foreground">Working out your spirit…</p>}>
          <SpiritNeed form={form} pick={pick} />
        </Suspense>
      )}
    </div>
  );
}

function SpiritNeed({ form, pick }: { form: TradeForm; pick: SpiritPick | null }): React.ReactNode {
  const result = use(loadSpiritGap(form));
  if (result.kind === "failed") {
    return <p className="text-xs text-loss">Could not work out your spirit: {result.message}</p>;
  }
  return <p className="text-xs text-muted-foreground">{spiritNeedText(result.gap, pick)}</p>;
}
