/** Matches the Rust ResistPenalty; null means keep the penalty saved in the build. */
export type ResistPenalty = "Act1" | "Act2" | "Act3" | "Act4" | "Act5" | "Act6" | "Endgame";

export const RESIST_PENALTIES = [
  { value: "Act1", label: "Act 1 (0%)" },
  { value: "Act2", label: "Act 2 (-10%)" },
  { value: "Act3", label: "Act 3 (-20%)" },
  { value: "Act4", label: "Act 4 (-30%)" },
  { value: "Act5", label: "Act 5 (-40%)" },
  { value: "Act6", label: "Act 6 (-50%)" },
  { value: "Endgame", label: "Endgame (-60%)" },
] as const satisfies readonly { value: ResistPenalty; label: string }[];
