import { useActionState } from "react";
import { Button } from "@/shared/components/ui/button";
import { visitHideout } from "../api/trade";

type Travel = { kind: "idle" } | { kind: "sent" } | { kind: "failed"; message: string };

/** "Visit hideout", then "Travelling…", then "Sent — check the game" or the site's error. */
export function HideoutButton({ listingId, queryId }: { listingId: string; queryId: string }): React.ReactNode {
  const [travel, go, isPending] = useActionState(async (): Promise<Travel> => {
    try {
      await visitHideout(listingId, queryId);
      return { kind: "sent" };
    } catch (error: unknown) {
      return { kind: "failed", message: String(error) };
    }
  }, { kind: "idle" });
  return (
    <form action={go} className="flex items-center gap-3">
      {travel.kind === "sent" && <span className="text-sm text-gain">Sent — check the game</span>}
      {travel.kind === "failed" && <span className="text-sm text-loss">{travel.message}</span>}
      <Button type="submit" disabled={isPending || travel.kind === "sent"}>
        {isPending ? "Travelling…" : "Visit hideout"}
      </Button>
    </form>
  );
}
