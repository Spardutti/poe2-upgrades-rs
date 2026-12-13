import type { TradeReport } from "../types/trade";

const SORT_TEXT = {
  likeness: "most like the target first",
  price: "cheapest first (the site would not sort by likeness)",
} as const;

export function BoardSummary({ report }: { report: TradeReport }): React.ReactNode {
  const { board } = report;
  const checked = board.upgrades.length + board.loses_res.length + board.hidden + board.cant_score.length;
  return (
    <>
      <p>
        Checked {checked} of {report.total} listings, {SORT_TEXT[report.sort]}. {board.upgrades.length} beat your build,{" "}
        {board.loses_res.length} lose resistance, {board.hidden} hidden as not upgrades.
      </p>
      {report.skipped_mods.length > 0 && <p className="same">Not searched: {report.skipped_mods.join(", ")}</p>}
      {report.wait_secs !== null && (
        <p className="down">The trade site asked to wait {report.wait_secs} s, so the list stops early.</p>
      )}
    </>
  );
}
