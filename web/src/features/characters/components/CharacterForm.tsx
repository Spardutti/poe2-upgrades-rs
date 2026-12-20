import { useState } from "react";
import { Button } from "@/shared/components/ui/button";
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
    <form className="grid gap-5" noValidate onSubmit={submit}>
      <Problems problems={problems} />
      <CharacterFields draft={draft} withPenalty={props.mode === "settings"} onEdit={(change) => setDraft({ ...draft, ...change })} />
      <Button type="submit" size="lg" className="justify-self-start">
        {props.mode === "new" ? "Add character" : `Save ${props.character.name}'s settings`}
      </Button>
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
    <div className="rounded-lg border border-loss bg-loss-soft px-4 py-3 text-sm" role="alert">
      <b className="font-semibold">Fix {problems.length === 1 ? "1 thing" : `${problems.length} things`} to save</b>
      <ul className="mt-1 list-disc pl-5">
        {problems.map((problem) => (
          <li key={problem.field}>
            <a className="text-loss underline" href={`#${problem.field}`}>{problem.text}</a>
          </li>
        ))}
      </ul>
    </div>
  );
}
