import type { CharacterDraft } from "../types/character";

export interface Problem {
  field: "fPob" | "fName" | "fVar";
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
  if (draft.targetCode.trim() !== "" && draft.itemSet === null) {
    problems.push({ field: "fVar", text: "Pick a target variant" });
  }
  return problems;
}
