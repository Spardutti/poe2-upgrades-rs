import type { Character } from "../types/character";
import { CharacterForm } from "./CharacterForm";

interface SettingsDrawerProps {
  character: Character;
  onSave: (character: Character) => void;
  onClose: () => void;
}

export function SettingsDrawer({ character, onSave, onClose }: SettingsDrawerProps): React.ReactNode {
  return (
    <aside className="drawer" aria-label={`${character.name}'s settings`}>
      <div className="dh">
        <h2 className="cond">{character.name}'s settings</h2>
        <button type="button" className="x" aria-label="Close settings" onClick={onClose}>
          ×
        </button>
      </div>
      <div className="body">
        <CharacterForm key={character.id} mode="settings" character={character} onSave={onSave} />
      </div>
    </aside>
  );
}
