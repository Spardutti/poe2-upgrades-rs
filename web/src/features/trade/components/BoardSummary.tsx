import type { TradeReport } from "../types/trade";
import { hiddenText, hiddenTotal } from "../utils/hiddenText";

const SORT_TEXT = {
  likeness: "best mods for your build first",
  price: "cheapest first (the site would not sort by mods)",
} as const;

export function BoardSummary({ report }: { report: TradeReport }): React.ReactNode {
  const { board } = report;
  const checked = board.upgrades.length + board.loses_res.length + hiddenTotal(board.hidden) + board.cant_score.length;
  return (
    <>
      {report.unique === null ? (
        <p className="text-sm text-muted-foreground">
          Checked {checked} of {report.total} listings, {SORT_TEXT[report.sort]}. {board.upgrades.length} beat{" "}
          {report.empty_slot ? "an empty slot" : "your build"}, {board.loses_res.length} lose resistance, {hiddenText(board.hidden)}.
        </p>
      ) : (
        <p className="text-sm text-muted-foreground">
          Checked {checked} of {report.total} copies of {report.unique}. Each shows what you would lose.
        </p>
      )}
      {report.empty_slot && <p className="text-sm text-warn">Compared with an empty slot. &quot;Your totals&quot; still count from the item you wear.</p>}
      {report.spirit_gap !== null && (
        <p className="text-sm text-loss">You need {report.spirit_gap} more spirit, so items with spirit rank higher.</p>
      )}
      {report.skipped_mods.length > 0 && <p className="text-sm text-muted-foreground">Not searched: {report.skipped_mods.join(", ")}</p>}
      {report.wait_secs !== null && (
        <p className="text-sm text-loss">The trade site asked to wait {report.wait_secs} s, so the list stops early.</p>
      )}
    </>
  );
}
