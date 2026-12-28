import { ResistPenaltySelect } from "@/shared/components/ResistPenaltySelect";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import type { CharacterDraft } from "../types/character";
import { CodeReadout } from "./CodeReadout";
import { VariantPicker } from "./VariantPicker";

interface CharacterFieldsProps {
  draft: CharacterDraft;
  withPenalty: boolean;
  onEdit: (change: Partial<CharacterDraft>) => void;
}

export function CharacterFields({ draft, withPenalty, onEdit }: CharacterFieldsProps): React.ReactNode {
  return (
    <>
      <Field id="fPob" label="Your Path of Building code">
        <Textarea id="fPob" rows={2} className="max-h-16 font-mono text-xs" value={draft.myCode} onChange={(e) => onEdit({ myCode: e.target.value })} />
        <CodeReadout code={draft.myCode} />
      </Field>
      <Field id="fName" label="Character name">
        <Input id="fName" value={draft.name} onChange={(e) => onEdit({ name: e.target.value })} />
      </Field>
      <Field id="fTgt" label="Target build's Path of Building code (optional)">
        <Textarea id="fTgt" rows={2} className="max-h-16 font-mono text-xs" value={draft.targetCode} onChange={(e) => onEdit({ targetCode: e.target.value, itemSet: null })} />
        <CodeReadout code={draft.targetCode} />
      </Field>
      {draft.targetCode.trim() !== "" && <VariantPicker targetCode={draft.targetCode} value={draft.itemSet} onChange={(itemSet) => onEdit({ itemSet })} />}
      {withPenalty && (
        <Field id="penalty" label="Resistance penalty">
          <ResistPenaltySelect value={draft.resistPenalty} onChange={(resistPenalty) => onEdit({ resistPenalty })} />
        </Field>
      )}
    </>
  );
}

function Field({ id, label, children }: { id: string; label: string; children: React.ReactNode }): React.ReactNode {
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
    </div>
  );
}
