import type { Characters } from "../hooks/useCharacters";
import type { Character, CharacterDraft } from "../types/character";
import { CharacterDialog } from "./CharacterDialog";
import { CharacterForm } from "./CharacterForm";

export type DialogKind = "add" | "settings";

interface CharacterDialogsProps {
  kind: DialogKind;
  characters: Characters;
  character: Character;
  onClose: () => void;
}

export function CharacterDialogs({ kind, characters, character, onClose }: CharacterDialogsProps): React.ReactNode {
  if (kind === "add") {
    const add = (draft: CharacterDraft): void => {
      characters.add(draft);
      onClose();
    };
    return (
      <CharacterDialog title="New character" description="Paste your build and the build you follow." onClose={onClose}>
        <CharacterForm mode="new" onSave={add} />
      </CharacterDialog>
    );
  }
  const save = (saved: Character): void => {
    characters.update(saved);
    onClose();
  };
  return (
    <CharacterDialog title={`Settings for ${character.name}`} description="Change the codes, the target variant or the resistance penalty." onClose={onClose}>
      <CharacterForm mode="settings" character={character} onSave={save} />
    </CharacterDialog>
  );
}
