import { ArrowUpIcon } from "lucide-react";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { LoginBar } from "../../trade/components/LoginBar";
import type { Characters } from "../hooks/useCharacters";
import type { Character } from "../types/character";
import { CharacterMenu } from "./CharacterMenu";
import { ClassLine } from "./ClassLine";

interface TopBarProps {
  characters: Characters;
  character: Character;
  onAdd: () => void;
  onSettings: () => void;
}

export function TopBar({ characters, character, onAdd, onSettings }: TopBarProps): React.ReactNode {
  return (
    <header className="flex h-16 shrink-0 items-center gap-4 border-b px-5">
      <div className="flex items-center gap-2 text-[15px] font-bold">
        <ArrowUpIcon className="size-5 text-primary" strokeWidth={2.6} />
        PoE2 Upgrades
      </div>
      <CharacterMenu characters={characters} current={character} onAdd={onAdd} onSettings={onSettings} />
      {character.targetCode.trim() !== "" && (
        <div className="flex min-w-0 items-center gap-2 text-sm text-muted-foreground">
          Target build
          <span className="truncate font-semibold text-foreground">
            <ClassLine code={character.targetCode} />
          </span>
          {character.itemSet && <Badge variant="secondary">Item set: {character.itemSet.title}</Badge>}
        </div>
      )}
      <div className="ml-auto flex items-center gap-3">
        <LoginBar />
        <Button variant="outline" onClick={onSettings}>
          Settings
        </Button>
      </div>
    </header>
  );
}
