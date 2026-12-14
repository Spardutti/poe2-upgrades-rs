import { useState } from "react";
import type { Characters } from "../hooks/useCharacters";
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
  return (
    <div className="who-menu">
      <button type="button" className="char" aria-expanded={open} onClick={() => setOpen(!open)}>
        <span className="av" aria-hidden="true">
          {current.name.slice(0, 1).toUpperCase()}
        </span>
        <span>
          <b title={current.name}>{current.name}</b>
          <small>
            <ClassLine code={current.myCode} />
          </small>
        </span>
        <span className="mut" aria-hidden="true">
          ▾
        </span>
      </button>
      {open && (
        <ul className="menu">
          {book.characters.map((character) => (
            <li key={character.id}>
              <button
                type="button"
                aria-current={character.id === current.id ? "true" : undefined}
                onClick={() => {
                  select(character.id);
                  setOpen(false);
                }}
              >
                {character.name}{" "}
                <span className="mut small">
                  <ClassLine code={character.myCode} />
                </span>
              </button>
            </li>
          ))}
          <li>
            <button
              type="button"
              onClick={() => {
                setOpen(false);
                onAdd();
              }}
            >
              + Add a character
            </button>
          </li>
        </ul>
      )}
    </div>
  );
}
