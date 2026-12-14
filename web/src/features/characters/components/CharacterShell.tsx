import { useState } from "react";
import { FarthestHint } from "../../gear/components/FarthestHint";
import { PaperDoll } from "../../gear/components/PaperDoll";
import { useGearCompare } from "../../gear/hooks/useGearCompare";
import type { SlotView } from "../../gear/types/gear";
import { SlotDrawer } from "../../trade/components/SlotDrawer";
import { type Characters, useCharacters } from "../hooks/useCharacters";
import type { Character } from "../types/character";
import { CharacterMenu } from "./CharacterMenu";
import { ClassLine } from "./ClassLine";
import { Onboarding } from "./Onboarding";
import { SettingsDrawer } from "./SettingsDrawer";

type Panel = { kind: "hint" } | { kind: "slot"; slot: string } | { kind: "settings" } | { kind: "new" };

export function CharacterShell(): React.ReactNode {
  const characters = useCharacters();
  const [panel, setPanel] = useState<Panel>({ kind: "hint" });
  const { current } = characters;
  if (current === null || panel.kind === "new") {
    const cancel = current === null ? null : () => setPanel({ kind: "hint" });
    const add = (draft: Parameters<Characters["add"]>[0]): void => {
      characters.add(draft);
      setPanel({ kind: "hint" });
    };
    return <Onboarding onAdd={add} onCancel={cancel} />;
  }
  return <CharacterView key={current.id} characters={characters} character={current} panel={panel} setPanel={setPanel} />;
}

interface CharacterViewProps {
  characters: Characters;
  character: Character;
  panel: Panel;
  setPanel: (panel: Panel) => void;
}

function CharacterView({ characters, character, panel, setPanel }: CharacterViewProps): React.ReactNode {
  const compare = useGearCompare(character);
  const slots = compare.state.kind === "failed" ? [] : compare.state.slots;
  const selected = panel.kind === "slot" ? panel.slot : null;
  const open = slots.find((view) => view.pair.slot === selected);
  const pick = (view: SlotView): void => setPanel({ kind: "slot", slot: view.pair.slot });
  const close = (): void => setPanel({ kind: "hint" });
  const save = (saved: Character): void => {
    characters.update(saved);
    close();
  };
  return (
    <div className="app">
      <section className="left" aria-label="Your gear">
        <Header characters={characters} character={character} panel={panel} setPanel={setPanel} />
        <PaperDoll gaps={slots} selected={selected} onPick={pick} />
      </section>
      {panel.kind === "settings" && <SettingsDrawer character={character} onSave={save} onClose={close} />}
      {panel.kind !== "settings" && open && <SlotDrawer key={open.pair.slot} character={character} gap={open} onClose={close} />}
      {panel.kind !== "settings" && !open && (
        <section className="right">
          <FarthestHint compare={compare} onPick={pick} />
        </section>
      )}
    </div>
  );
}

function Header({ characters, character, panel, setPanel }: CharacterViewProps): React.ReactNode {
  return (
    <>
      <div className="who">
        <CharacterMenu characters={characters} onAdd={() => setPanel({ kind: "new" })} />
        <div className="tabs">
          <button type="button" onClick={() => setPanel({ kind: "new" })}>
            + New character
          </button>
          <button type="button" aria-pressed={panel.kind === "settings"} onClick={() => setPanel({ kind: "settings" })}>
            Settings
          </button>
        </div>
      </div>
      <h1 className="cond">Gear vs target build</h1>
      <p className="target">
        Target <b><ClassLine code={character.targetCode} /></b>
        {character.itemSet && ` · ${character.itemSet.title}`}
      </p>
    </>
  );
}
