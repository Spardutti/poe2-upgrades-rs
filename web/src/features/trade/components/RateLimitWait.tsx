import { useEffect, useState } from "react";
import { Button } from "@/shared/components/ui/button";
import { Notice } from "./Notice";

interface RateLimitWaitProps {
  seconds: number;
  onRetry: () => void;
}

export function RateLimitWait({ seconds, onRetry }: RateLimitWaitProps): React.ReactNode {
  const [left, setLeft] = useState(seconds);
  useEffect(() => {
    if (left <= 0) {
      return undefined;
    }
    const tick = setTimeout(() => setLeft(left - 1), 1000);
    return () => clearTimeout(tick);
  }, [left]);
  const action = (
    <Button disabled={left > 0} onClick={onRetry}>
      Search again
    </Button>
  );
  return (
    <Notice title="The trade site asked us to slow down" role="status" action={action}>
      {left > 0 ? `You can search again in ${left} s.` : "You can search again now."}
    </Notice>
  );
}
