import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { openLogin } from "../api/trade";
import { useLoginStatus } from "../hooks/useLoginStatus";

export function LoginBar(): React.ReactNode {
  const status = useLoginStatus();
  if (status === "checking") {
    return <Badge variant="flat">Checking your trade login…</Badge>;
  }
  if (status === "logged-in") {
    return (
      <Badge variant="gain">
        <span className="size-1.5 rounded-full bg-gain" aria-hidden="true" />
        Logged in to the trade site
      </Badge>
    );
  }
  return (
    <span className="flex items-center gap-2 text-sm text-muted-foreground">
      <Badge variant="warn">Not logged in: smaller searches</Badge>
      <Button size="sm" variant="outline" onClick={() => void openLogin()}>
        Log in
      </Button>
    </span>
  );
}
