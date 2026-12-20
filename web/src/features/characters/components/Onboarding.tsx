import { ArrowUpIcon } from "lucide-react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import type { CharacterDraft } from "../types/character";
import { CharacterForm } from "./CharacterForm";

export function Onboarding({ onAdd }: { onAdd: (draft: CharacterDraft) => void }): React.ReactNode {
  return (
    <div className="min-h-screen overflow-auto bg-sunken px-6 py-12">
      <div className="mx-auto grid max-w-xl gap-6">
        <div className="flex items-center gap-2 text-lg font-bold">
          <ArrowUpIcon className="size-6 text-primary" strokeWidth={2.6} />
          PoE2 Upgrades
        </div>
        <Card>
          <CardHeader>
            <CardTitle className="text-2xl">Find your next upgrade</CardTitle>
            <CardDescription>
              Paste your Path of Building code and the build you follow. Each gear slot is scored against it, then you can
              shop the trade site for the slot that is furthest behind.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <CharacterForm mode="new" onSave={onAdd} />
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
