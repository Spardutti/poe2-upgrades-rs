import type { CharacterDraft } from "../types/character";
import { CharacterForm } from "./CharacterForm";

interface OnboardingProps {
  onAdd: (draft: CharacterDraft) => void;
  onCancel: (() => void) | null;
}

export function Onboarding({ onAdd, onCancel }: OnboardingProps): React.ReactNode {
  return (
    <div className="onb">
      <section className="onb-card" aria-label="Add a character">
        <h1 className="cond">Add a character</h1>
        <p className="mut">Paste your build and the build guide you follow. The app compares your gear to it, slot by slot.</p>
        <CharacterForm mode="new" onSave={onAdd} />
        {onCancel && (
          <button type="button" className="link" onClick={onCancel}>
            Cancel
          </button>
        )}
      </section>
    </div>
  );
}
