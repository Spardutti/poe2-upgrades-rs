import { GemIcon } from "lucide-react";

export function YourRunesNote({ runes }: { runes: string[] }): React.ReactNode {
  return (
    <div className="flex items-start gap-2 rounded-lg bg-brand-soft px-3 py-2 text-sm">
      <GemIcon className="mt-0.5 size-4 shrink-0 text-primary" />
      <div className="grid gap-1">
        <p className="font-semibold text-primary">Needs your runes to reach these numbers</p>
        <ul>
          {runes.map((line, at) => (
            <li key={`${at}-${line}`}>{line}</li>
          ))}
        </ul>
        <p className="text-xs text-muted-foreground">Runes do not move between items, so you need new ones. They replace any runes already on it.</p>
      </div>
    </div>
  );
}
