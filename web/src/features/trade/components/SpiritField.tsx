import { Suspense, use } from "react";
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
    <div className="fld spirit">
      <label htmlFor="spirit">Spirit to add</label>
      {showNeed && (
        <Suspense fallback={<p className="same">Working out your spirit…</p>}>
          <SpiritNeed form={form} pick={pick} />
        </Suspense>
      )}
      <input id="spirit" type="number" min="0" step="1" placeholder="none" value={value} onChange={(e) => onChange(e.target.value)} />
    </div>
  );
}

function SpiritNeed({ form, pick }: { form: TradeForm; pick: SpiritPick | null }): React.ReactNode {
  const result = use(loadSpiritGap(form));
  if (result.kind === "failed") {
    return <p className="bad">Could not work out your spirit: {result.message}</p>;
  }
  return <p className="same">{spiritNeedText(result.gap, pick)}</p>;
}
