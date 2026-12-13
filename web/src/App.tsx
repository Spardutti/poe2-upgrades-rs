import { useState } from "react";
import { TradeScreen } from "./features/trade/components/TradeScreen";
import { UpgradeScreen } from "./features/upgrade/components/UpgradeScreen";
import { ResistPenaltySelect } from "./shared/components/ResistPenaltySelect";

type Tab = "upgrade" | "trade";

/** "Upgrade" and "Trade" tabs; both stay mounted so pasted codes survive a tab switch. */
export function App(): React.ReactNode {
  const [tab, setTab] = useState<Tab>("upgrade");
  return (
    <>
      <nav className="tabs">
        <button type="button" aria-pressed={tab === "upgrade"} onClick={() => setTab("upgrade")}>
          Upgrade
        </button>
        <button type="button" aria-pressed={tab === "trade"} onClick={() => setTab("trade")}>
          Trade
        </button>
        <ResistPenaltySelect />
      </nav>
      <div hidden={tab !== "upgrade"}>
        <UpgradeScreen />
      </div>
      <div hidden={tab !== "trade"}>
        <TradeScreen />
      </div>
    </>
  );
}
