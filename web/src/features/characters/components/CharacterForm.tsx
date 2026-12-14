import { useState } from "react";
import type { Character, CharacterDraft } from "../types/character";
import { draftProblems, type Problem } from "../utils/draftProblems";
import { CharacterFields } from "./CharacterFields";

type CharacterFormProps =
  | { mode: "new"; onSave: (draft: CharacterDraft) => void }
  | { mode: "settings"; character: Character; onSave: (character: Character) => void };

const BLANK: CharacterDraft = { name: "", myCode: "", targetCode: "", itemSet: null, resistPenalty: null };

export function CharacterForm(props: CharacterFormProps): React.ReactNode {
  const [draft, setDraft] = useState<CharacterDraft>(props.mode === "settings" ? props.character : BLANK);
  const [problems, setProblems] = useState<Problem[]>([]);
  const submit = (event: React.FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    const found = draftProblems(draft);
    setProblems(found);
    if (found.length === 0) {
      save(props, draft);
    }
  };
  return (
    <form className="form" noValidate onSubmit={submit}>
      <Problems problems={problems} />
      <CharacterFields draft={draft} withPenalty={props.mode === "settings"} onEdit={(change) => setDraft({ ...draft, ...change })} />
      <button className="go" type="submit">
        {props.mode === "new" ? "Add character" : `Save ${props.character.name}'s settings`}
      </button>
    </form>
  );
}

function save(props: CharacterFormProps, draft: CharacterDraft): void {
  if (props.mode === "settings") {
    props.onSave({ ...draft, id: props.character.id });
  } else {
    props.onSave(draft);
  }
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
