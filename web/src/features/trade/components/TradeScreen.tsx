import { Suspense } from "react";
import { LoginBar } from "./LoginBar";
import { TradeSearch } from "./TradeSearch";

export function TradeScreen(): React.ReactNode {
  return (
    <main>
      <LoginBar />
      <Suspense fallback={<p className="same">Loading the trade leagues…</p>}>
        <TradeSearch />
      </Suspense>
    </main>
  );
}
