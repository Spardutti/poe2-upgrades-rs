import { CheckIcon, ChevronDownIcon, PlusIcon, SettingsIcon } from "lucide-react";
import { Button } from "@/shared/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import type { Characters } from "../hooks/useCharacters";
import type { Character } from "../types/character";
import { ClassLine } from "./ClassLine";

interface CharacterMenuProps {
  characters: Characters;
  current: Character;
  onAdd: () => void;
  onSettings: () => void;
}

export function CharacterMenu({ characters, current, onAdd, onSettings }: CharacterMenuProps): React.ReactNode {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger render={<Button variant="outline" className="h-11 gap-2.5 px-2.5" />}>
        <Avatar name={current.name} />
        <span className="min-w-0 text-left leading-tight">
          <b className="block max-w-56 truncate font-semibold">{current.name}</b>
          <span className="text-xs text-muted-foreground">
            <ClassLine code={current.myCode} />
          </span>
        </span>
        <ChevronDownIcon className="text-muted-foreground" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="w-72">
        {characters.book.characters.map((character) => (
          <DropdownMenuItem key={character.id} onClick={() => characters.select(character.id)}>
            <span className="min-w-0 flex-1">
              <b className="block truncate font-medium">{character.name}</b>
              <span className="text-xs text-muted-foreground">
                <ClassLine code={character.myCode} />
              </span>
            </span>
            {character.id === current.id && <CheckIcon className="text-primary" />}
          </DropdownMenuItem>
        ))}
        <DropdownMenuSeparator />
        <DropdownMenuItem onClick={onAdd}>
          <PlusIcon /> New character
        </DropdownMenuItem>
        <DropdownMenuItem onClick={onSettings}>
          <SettingsIcon /> Settings for {current.name}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function Avatar({ name }: { name: string }): React.ReactNode {
  return (
    <span className="grid size-7 shrink-0 place-items-center rounded-full bg-brand-soft text-sm font-bold text-primary" aria-hidden="true">
      {name.slice(0, 1).toUpperCase()}
    </span>
  );
}
