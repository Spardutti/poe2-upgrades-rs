import { Button } from "@/shared/components/ui/button";

export function WornNote({ onUndo }: { onUndo: () => void }): React.ReactNode {
  return (
    <p role="status" className="flex items-center gap-2 text-sm text-gain">
      Your build is updated.
      <Button variant="link" size="sm" onClick={onUndo}>
        Undo
      </Button>
    </p>
  );
}
