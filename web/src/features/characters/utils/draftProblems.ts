import type { CharacterDraft } from "../types/character";

export interface Problem {
  field: "fPob" | "fName" | "fTgt" | "fVar";
  text: string;
}

export function draftProblems(draft: CharacterDraft): Problem[] {
  const problems: Problem[] = [];
  if (draft.myCode.trim() === "") {
    problems.push({ field: "fPob", text: "Paste your Path of Building code" });
  }
  if (draft.name.trim() === "") {
    problems.push({ field: "fName", text: "Give the character a name" });
  }
  if (draft.targetCode.trim() === "") {
    problems.push({ field: "fTgt", text: "Paste the target build's Path of Building code" });
  }
  if (draft.itemSet === null) {
    problems.push({ field: "fVar", text: "Pick a target variant" });
  }
  return problems;
}
