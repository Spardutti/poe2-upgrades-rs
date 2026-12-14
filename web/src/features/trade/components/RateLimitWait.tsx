import { useEffect, useState } from "react";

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
  return (
    <div className="empty" role="status">
      <b>The trade site asked us to slow down</b>
      {left > 0 ? `You can search again in ${left} s.` : "You can search again now."}
      <button type="button" className="btn" disabled={left > 0} onClick={onRetry}>
        Search again
      </button>
    </div>
  );
}
