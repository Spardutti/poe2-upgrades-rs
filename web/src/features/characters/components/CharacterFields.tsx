import { ResistPenaltySelect } from "../../../shared/components/ResistPenaltySelect";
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
      <label htmlFor="fPob">Your Path of Building code</label>
      <textarea id="fPob" rows={2} value={draft.myCode} onChange={(e) => onEdit({ myCode: e.target.value })} />
      <CodeReadout code={draft.myCode} />
      <label htmlFor="fName">Character name</label>
      <input id="fName" value={draft.name} onChange={(e) => onEdit({ name: e.target.value })} />
      <label htmlFor="fTgt">Target build's Path of Building code</label>
      <textarea id="fTgt" rows={2} value={draft.targetCode} onChange={(e) => onEdit({ targetCode: e.target.value, itemSet: null })} />
      <CodeReadout code={draft.targetCode} />
      <VariantPicker targetCode={draft.targetCode} value={draft.itemSet} onChange={(itemSet) => onEdit({ itemSet })} />
      {withPenalty && (
        <>
          <label htmlFor="penalty">Resistance penalty</label>
          <ResistPenaltySelect value={draft.resistPenalty} onChange={(resistPenalty) => onEdit({ resistPenalty })} />
        </>
      )}
    </>
  );
}
