import { useState } from "react";
import { ResistPenaltySelect } from "../../../shared/components/ResistPenaltySelect";
import type { Character, CharacterDraft } from "../types/character";
import { draftProblems, type Problem } from "../utils/draftProblems";
import { CodeReadout } from "./CodeReadout";
import { VariantPicker } from "./VariantPicker";

type CharacterFormProps =
  | { mode: "new"; onSave: (draft: CharacterDraft) => void }
  | { mode: "settings"; character: Character; onSave: (character: Character) => void };

const BLANK: CharacterDraft = { name: "", myCode: "", targetCode: "", itemSet: null, resistPenalty: null };

export function CharacterForm(props: CharacterFormProps): React.ReactNode {
  const [draft, setDraft] = useState<CharacterDraft>(props.mode === "settings" ? props.character : BLANK);
  const [problems, setProblems] = useState<Problem[]>([]);
  const edit = (change: Partial<CharacterDraft>): void => setDraft({ ...draft, ...change });
  const submit = (event: React.FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    const found = draftProblems(draft);
    setProblems(found);
    if (found.length > 0) {
      return;
    }
    if (props.mode === "settings") {
      props.onSave({ ...draft, id: props.character.id });
    } else {
      props.onSave(draft);
    }
  };
  return (
    <form className="form" noValidate onSubmit={submit}>
      <Problems problems={problems} />
      <label htmlFor="fPob">Your Path of Building code</label>
      <textarea id="fPob" rows={2} value={draft.myCode} onChange={(e) => edit({ myCode: e.target.value })} />
      <CodeReadout code={draft.myCode} />
      <label htmlFor="fName">Character name</label>
      <input id="fName" value={draft.name} onChange={(e) => edit({ name: e.target.value })} />
      <label htmlFor="fTgt">Target build's Path of Building code</label>
      <textarea id="fTgt" rows={2} value={draft.targetCode} onChange={(e) => edit({ targetCode: e.target.value, itemSet: null })} />
      <CodeReadout code={draft.targetCode} />
      <VariantPicker targetCode={draft.targetCode} value={draft.itemSet} onChange={(itemSet) => edit({ itemSet })} />
      {props.mode === "settings" && (
        <>
          <label htmlFor="penalty">Resistance penalty</label>
          <ResistPenaltySelect value={draft.resistPenalty} onChange={(resistPenalty) => edit({ resistPenalty })} />
        </>
      )}
      <button className="go" type="submit">
        {props.mode === "new" ? "Add character" : `Save ${props.character.name}'s settings`}
      </button>
    </form>
  );
}

function Problems({ problems }: { problems: Problem[] }): React.ReactNode {
  if (problems.length === 0) {
    return null;
  }
  return (
    <div className="errs" role="alert">
      <b>Fix {problems.length === 1 ? "1 thing" : `${problems.length} things`} to save</b>
      <ul>
        {problems.map((problem) => (
          <li key={problem.field}>
            <a href={`#${problem.field}`}>{problem.text}</a>
          </li>
        ))}
      </ul>
    </div>
  );
}
