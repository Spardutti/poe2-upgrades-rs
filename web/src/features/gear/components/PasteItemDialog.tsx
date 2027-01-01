import { useState, useTransition } from "react";
import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { putOn } from "../utils/putOn";

interface PasteItemDialogProps {
  slot: string;
  onWear: (itemText: string) => Promise<void>;
  onClose: () => void;
}

export function PasteItemDialog({ slot, onWear, onClose }: PasteItemDialogProps): React.ReactNode {
  const [problem, setProblem] = useState<string | null>(null);
  const [isPending, startTransition] = useTransition();
  const submit = (text: string): void =>
    startTransition(async () => {
      const result = await putOn(() => onWear(text));
      if (result.kind === "failed") {
        setProblem(result.message);
      } else {
        onClose();
      }
    });
  return (
    <Dialog open onOpenChange={(open) => !open && !isPending && onClose()}>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>Change your {slot.toLowerCase()}</DialogTitle>
          <DialogDescription>In the game, point at the item and press Ctrl+C. Then paste it here.</DialogDescription>
        </DialogHeader>
        <PasteItemForm problem={problem} isPending={isPending} onSubmit={submit} />
      </DialogContent>
    </Dialog>
  );
}

interface PasteItemFormProps {
  problem: string | null;
  isPending: boolean;
  onSubmit: (text: string) => void;
}

export function PasteItemForm({ problem, isPending, onSubmit }: PasteItemFormProps): React.ReactNode {
  const [text, setText] = useState("");
  const submit = (event: React.FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    onSubmit(text);
  };
  return (
    <form className="grid gap-4" onSubmit={submit}>
      <div className="grid gap-2">
        <Label htmlFor="worn-item">Item text</Label>
        <Textarea id="worn-item" className="max-h-72 min-h-40 font-mono text-xs" value={text} onChange={(e) => setText(e.target.value)} autoFocus />
      </div>
      {problem && <p role="alert" className="text-sm text-loss">{problem}</p>}
      <Button type="submit" className="justify-self-start" disabled={isPending || text.trim() === ""}>
        {isPending ? "Putting it on…" : "I'm wearing this"}
      </Button>
    </form>
  );
}
