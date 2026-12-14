import { useState } from "react";
import type { Characters } from "../hooks/useCharacters";
import type { Character } from "../types/character";
import { ClassLine } from "./ClassLine";

interface CharacterMenuProps {
  characters: Characters;
  onAdd: () => void;
}

export function CharacterMenu({ characters, onAdd }: CharacterMenuProps): React.ReactNode {
  const [open, setOpen] = useState(false);
  const { current, book, select } = characters;
  if (current === null) {
    return null;
  }
  const close = (then: () => void) => () => {
    setOpen(false);
    then();
  };
  return (
    <div className="who-menu">
      <Trigger character={current} open={open} onToggle={() => setOpen(!open)} />
      {open && (
        <ul className="menu">
          {book.characters.map((character) => (
            <li key={character.id}>
              <button type="button" aria-current={character.id === current.id ? "true" : undefined} onClick={close(() => select(character.id))}>
                {character.name}{" "}
                <span className="mut small">
                  <ClassLine code={character.myCode} />
                </span>
              </button>
            </li>
          ))}
          <li>
            <button type="button" onClick={close(onAdd)}>
              + Add a character
            </button>
          </li>
        </ul>
      )}
    </div>
  );
}

function Trigger({ character, open, onToggle }: { character: Character; open: boolean; onToggle: () => void }): React.ReactNode {
  return (
    <button type="button" className="char" aria-expanded={open} onClick={onToggle}>
      <span className="av" aria-hidden="true">
        {character.name.slice(0, 1).toUpperCase()}
      </span>
      <span>
        <b title={character.name}>{character.name}</b>
        <small>
          <ClassLine code={character.myCode} />
        </small>
      </span>
      <span className="mut" aria-hidden="true">
        ▾
      </span>
    </button>
  );
}
